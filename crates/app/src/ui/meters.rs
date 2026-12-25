//! Cuánto de algo se está usando, en una barra con marcas cada cuarto. Siempre con la tinta del tema: los
//! colores fuertes son solo para las temperaturas.
//!
//! No se usan las barras de progreso de libcosmic porque se mueven de a poco hasta el valor nuevo, y con
//! uno nuevo por segundo la ventana no pararía de redibujarse.

use super::chart::Chart;
use super::fields::{field, heading};
use super::paint::{self, Paint, crisp, line, solid};
use super::words::{figure, one_line};
use crate::app::Message;
use crate::format::{NOTHING, or_nothing, percent};
use cosmic::iced::mouse::Cursor;
use cosmic::iced::{Alignment, Length, Point, Rectangle, Size};
use cosmic::widget::canvas::{self, Frame, Geometry};
use cosmic::widget::{column, container, row, text};
use cosmic::{Element, Renderer, Theme, theme};
use cpuw_sensors::Track;

const HEIGHT: f32 = 10.0;

/// Un nivel de 0 a 100. `None` es una barra vacía.
struct Bar {
    level: Option<f64>,
    /// Una marca sobre la barra, también de 0 a 100.
    mark: Option<f64>,
}

/// Un campo con un nombre, su valor y una barra de 0 a 100. Si falta lugar, el que se parte es el valor.
pub fn meter<'a>(name: String, value: &str, level: Option<f64>) -> Element<'a, Message> {
    let words = row![
        one_line(text::body(name)),
        container(figure(value, 16.0)).align_right(Length::Fill)
    ]
    .spacing(theme::spacing().space_xs)
    .align_y(Alignment::Center);
    let content = column![words, marked_bar(level, None)];
    field(content.spacing(theme::spacing().space_xxs))
}

pub fn marked_bar<'a>(level: Option<f64>, mark: Option<f64>) -> Element<'a, Message> {
    cosmic::widget::canvas(Bar { level, mark })
        .width(Length::Fill)
        .height(HEIGHT)
        .into()
}

/// Un campo con el uso de una parte: el porcentaje en grande, el último rato y lo que la acompaña.
pub fn usage<'a>(
    title: String,
    track: Option<&Track>,
    detail: Option<String>,
) -> Element<'a, Message> {
    let spacing = theme::spacing();
    let level = track.and_then(|track| track.now);
    let detail = detail.unwrap_or_else(|| NOTHING.into());
    let now = row![
        figure(&or_nothing(level, percent), 28.0),
        Chart::thumbnail(track, 100.0).view(32.0),
    ]
    .spacing(spacing.space_s)
    .align_y(Alignment::Center);
    field(column![heading(title, Some(detail)), now].spacing(spacing.space_xxs))
}

/// Dibuja una barra en cualquier lugar de un dibujo.
pub fn draw_bar(frame: &mut Frame, area: Rectangle, level: Option<f64>, paint: Paint) {
    // Un cero no lleva ni una raya: parecería que hay algo de uso.
    if let Some(level) = level.filter(|level| *level >= 0.5) {
        let width = area.width * level.min(100.0) as f32 / 100.0;
        let filled = Size::new(width.max(1.0), area.height);
        frame.fill_rectangle(area.position(), filled, paint.gray(0.92));
    }
    let y = crisp(area.y + area.height - 1.0);
    let base = line((area.x, y), (area.x + area.width, y));
    frame.stroke(&base, solid(paint.trace(0.55), 1.0));
}

impl<Message> canvas::Program<Message, Theme, Renderer> for Bar {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let paint = Paint::of(theme);
        let mut frame = paint::frame(renderer, bounds);
        let (width, height) = (bounds.width, bounds.height);
        for quarter in 1..=4 {
            let x = crisp((width * quarter as f32 / 4.0).min(width - 1.0));
            let tick = line((x, height - 6.0), (x, height));
            frame.stroke(&tick, solid(paint.trace(0.55), 1.0));
        }
        let area = Rectangle::new(Point::new(0.0, 2.0), Size::new(width, height - 2.0));
        draw_bar(&mut frame, area, self.level, paint);
        if let Some(mark) = self.mark {
            let x = width * (mark / 100.0).clamp(0.0, 1.0) as f32;
            let mark = line((x, 0.0), (x, height));
            frame.stroke(&mark, solid(paint.paper, 5.0));
            frame.stroke(&mark, solid(paint.ink, 2.0));
        }
        vec![frame.into_geometry()]
    }
}
