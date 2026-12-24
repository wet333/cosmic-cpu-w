//! Las filas: «nombre · valor», con barras y de la tabla de sensores.

use crate::app::Message;
use crate::sheet::{Row, Section};
use cosmic::iced::core::text::{Ellipsize, EllipsizeHeightLimit, Wrapping};
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, column, list, row, settings, text};
use cosmic::{Element, Theme, theme};

/// Una ficha entera, con su aclaración abajo. Tocar una fila copia su valor.
pub fn section<'a>(section: Section) -> Element<'a, Message> {
    let rows = section.rows.into_iter().map(section_row);
    let list = settings::section().title(section.title).extend(rows);
    match section.note {
        Some(note) => column![list, text::caption(note)]
            .spacing(theme::spacing().space_xxs)
            .into(),
        None => list.into(),
    }
}

/// `flex_item`: si el valor es largo, baja a otra línea en vez de aplastar al nombre.
fn section_row<'a>(row: Row) -> list::ListButton<'a, Message> {
    let value = text::body(row.value.clone()).wrapping(Wrapping::Word);
    list::button(settings::flex_item(row.label, value)).on_press(Message::Copy(row.value))
}

/// Una fila con una o más barras del mismo ancho. Cada nivel va de 0 a 100; `None` es una barra vacía.
pub fn bars<'a>(
    name: String,
    levels: impl Iterator<Item = Option<f64>>,
    value: String,
) -> Element<'a, Message> {
    let bar = |level: Option<f64>| {
        let level = level.unwrap_or(0.0).clamp(0.0, 100.0) / 100.0;
        widget::determinate_linear(level as f32)
            .girth(8.0)
            .width(Length::Fill)
            .into()
    };
    let spacing = theme::spacing();
    let bars = widget::Row::with_children(levels.map(bar)).spacing(spacing.space_xxs);
    row![
        one_line(text::body(name)).width(96.0),
        bars.width(Length::Fill),
        one_line(text::body(value))
            .align_x(Alignment::End)
            .width(132.0),
    ]
    .spacing(spacing.space_xs)
    .align_y(Alignment::Center)
    .into()
}

/// Una fila de la tabla de sensores: el nombre ocupa lo que dejan libre los valores.
///
/// Las columnas tienen un ancho fijo para que no se muevan cuando cambian los números.
pub fn table_row<'a>(
    label: widget::Text<'a, Theme>,
    values: impl Iterator<Item = widget::Text<'a, Theme>>,
) -> widget::Row<'a, Message, Theme> {
    let label = one_line(label).width(Length::Fill);
    let values = values.map(|value| {
        let value = one_line(value).align_x(Alignment::End).width(92.0);
        value.into()
    });
    row![label].extend(values).align_y(Alignment::Center)
}

/// Lo que no entra en una línea se corta con «…».
fn one_line(text: widget::Text<'_, Theme>) -> widget::Text<'_, Theme> {
    text.wrapping(Wrapping::None)
        .ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(1)))
}
