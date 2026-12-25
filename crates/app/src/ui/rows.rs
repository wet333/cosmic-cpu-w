//! Las filas de una lista que se puede tocar, y las temperaturas escritas sobre su color.

use super::balloon::Balloon;
use super::fields::background;
use super::paint::number_font;
use super::words::{figure, muted, one_line};
use crate::app::Message;
use crate::heat;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{button, column, container, mouse_area, row, text};
use cosmic::{Element, font, theme};

/// El ancho de [`temperature_plate`].
pub const TEMPERATURE_WIDTH: f32 = 66.0;

/// Una fila de una lista: un globo a la izquierda, un nombre con su detalle y un valor a la derecha.
pub struct Item {
    pub balloon: Balloon,
    pub name: String,
    pub detail: Option<String>,
    pub value: Option<String>,
    /// Qué hacer cuando el puntero entra, cuando sale y cuando se toca.
    pub messages: [Message; 3],
}

impl Item {
    pub fn view<'a>(self) -> Element<'a, Message> {
        let spacing = theme::spacing();
        let name = one_line(text::body(self.name).font(font::semibold()));
        let detail = self
            .detail
            .map(|detail| one_line(muted(text::caption(detail))));
        let words = column![name].push_maybe(detail).width(Length::Fill);
        let content = row![self.balloon.view(), words]
            .push_maybe(self.value.map(|value| figure(&value, 20.0)))
            .spacing(spacing.space_xs)
            .align_y(Alignment::Center);

        let [enter, leave, press] = self.messages;
        let button = button::custom(content)
            .padding([spacing.space_xxs, spacing.space_s])
            .width(Length::Fill)
            .class(theme::Button::ListItem([0.0; 4]))
            .on_press(press);
        // Señalada acá o en el dibujo, la fila entera queda marcada.
        let is_pointed = self.balloon.is_pointed;
        let ink = if is_pointed { 0.09 } else { 0.0 };
        let area = mouse_area(container(button).class(background(move |paint| paint.trace(ink))))
            .on_enter(enter.clone())
            .on_exit(leave);
        if is_pointed {
            area.into()
        } else {
            // Si el puntero salió por el borde de la página, la fila no se enteró: al volver no avisa que
            // entró, pero sí que se mueve.
            area.on_move(move |_| enter.clone()).into()
        }
    }
}

/// Una temperatura escrita sobre su color.
pub fn temperature_plate<'a>(shown: String, celsius: Option<f64>) -> Element<'a, Message> {
    let mut shown = text::body(shown).font(number_font());
    if celsius.is_some() {
        shown = shown.class(theme::Text::Color(heat::INK));
    }
    container(shown)
        .center_x(TEMPERATURE_WIDTH)
        .center_y(28.0)
        .class(background(move |paint| {
            celsius.map_or(paint.trace(0.09), heat::color)
        }))
        .into()
}
