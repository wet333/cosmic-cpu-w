//! Mover la página con el teclado. Las listas de iced solo se mueven con la rueda del mouse.

use crate::app::Message;
use cosmic::app::Task;
use cosmic::iced::keyboard::Key;
use cosmic::iced::keyboard::key::Named;
use cosmic::iced::widget::operation;
use cosmic::iced::widget::scrollable::{AbsoluteOffset, RelativeOffset};
use cosmic::widget::Id;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scroll {
    PageUp,
    PageDown,
    Start,
    End,
}

/// El identificador de lo que se mueve. Hay una sola página a la vista.
pub fn page_id() -> Id {
    Id::new("page")
}

impl Scroll {
    pub fn from_key(key: &Key) -> Option<Self> {
        match key {
            Key::Named(Named::PageUp) => Some(Self::PageUp),
            Key::Named(Named::PageDown) => Some(Self::PageDown),
            Key::Named(Named::Home) => Some(Self::Start),
            Key::Named(Named::End) => Some(Self::End),
            _ => None,
        }
    }

    pub fn run(self, window_height: f32) -> Task<Message> {
        // Un poco menos de lo que se ve: así queda a la vista por dónde se iba.
        let page = window_height * 0.75;
        let by = |y| operation::scroll_by(page_id(), AbsoluteOffset { x: 0.0, y });
        match self {
            Self::PageUp => by(-page),
            Self::PageDown => by(page),
            Self::Start => operation::snap_to(page_id(), RelativeOffset::START),
            Self::End => operation::snap_to(page_id(), RelativeOffset::END),
        }
    }
}
