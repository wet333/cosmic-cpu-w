//! Los textos: los que acompañan a otro, los que van en una línea y los valores.

use super::paint::{Paint, number_font};
use crate::app::Message;
use cosmic::iced::core::text::{Ellipsize, EllipsizeHeightLimit, Wrapping};
use cosmic::iced::widget::{rich_text, span};
use cosmic::{Element, Theme, font, theme, widget};

/// Un texto que acompaña a otro más importante.
pub fn muted(text: widget::Text<'_, Theme>) -> widget::Text<'_, Theme> {
    fn style(theme: &Theme) -> cosmic::iced::widget::text::Style {
        cosmic::iced::widget::text::Style {
            color: Some(Paint::of(theme).muted()),
            ..Default::default()
        }
    }
    text.class(theme::Text::Custom(style))
}

/// Lo que no entra en una línea se corta con «…».
pub fn one_line(text: widget::Text<'_, Theme>) -> widget::Text<'_, Theme> {
    text.wrapping(Wrapping::None)
        .ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(1)))
}

/// Un valor, con el número destacado y lo demás más chico: `4442` y ` MHz (límite 4466 MHz)`.
pub fn figure<'a>(value: &str, size: f32) -> Element<'a, Message> {
    let (number, rest) = split_number(value);
    let small = (size * 0.55).max(12.0);
    let rest = span::<(), _>(rest.to_string())
        .font(font::mono())
        .size(small)
        .color(Paint::now().muted());
    let number = span(number.to_string()).font(number_font()).size(size);
    rich_text([number, rest]).into()
}

/// El número de un valor y lo que le sigue. Lo que no empieza con un número queda entero.
fn split_number(value: &str) -> (&str, &str) {
    let is_number = value.starts_with(|c: char| c.is_ascii_digit() || c == '-');
    match value.find(' ') {
        Some(end) if is_number => value.split_at(end),
        _ => (value, ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_number_is_what_stands_out() {
        assert_eq!(split_number("55 °C"), ("55", " °C"));
        assert_eq!(split_number("14,1 GB de 24 GB"), ("14,1", " GB de 24 GB"));
        assert_eq!(split_number("—"), ("—", ""));
        assert_eq!(split_number("Sin datos"), ("Sin datos", ""));
    }
}
