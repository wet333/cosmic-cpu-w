//! La barra de pestañas de libcosmic, con la elegida del color del texto.
//!
//! libcosmic la escribe con el color de acento, que en una ventana de vidrio puede no leerse. Acá se nota
//! cuál es por la raya de abajo, por el fondo y por la negrita.

use super::Paint;
use crate::app::Message;
use cosmic::Theme;
use cosmic::theme::SegmentedButton;
use cosmic::widget::segmented_button::{
    Appearance, HorizontalSegmentedButton, SingleSelect, SingleSelectModel, StyleSheet,
};

pub fn tab_bar(model: &SingleSelectModel) -> HorizontalSegmentedButton<'_, SingleSelect, Message> {
    let style = SegmentedButton::Custom(Box::new(style));
    cosmic::widget::tab_bar::horizontal(model).style(style)
}

fn style(theme: &Theme) -> Appearance {
    let mut style = theme.horizontal(&SegmentedButton::TabBar);
    // También con el puntero encima, que es donde queda justo después de tocar una.
    for state in [&mut style.active, &mut style.hover, &mut style.pressed] {
        state.text_color = Paint::of(theme).ink;
    }
    style
}
