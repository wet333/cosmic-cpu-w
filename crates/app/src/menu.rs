//! El menú de la barra de título y los atajos de teclado.

use crate::app::{App, Message, Panel};
use crate::fl;
use crate::pages::Page;
use cosmic::iced::keyboard::key::Named;
use cosmic::iced::keyboard::{self, Key};
use cosmic::widget::menu::key_bind::{KeyBind, Modifier};
use cosmic::widget::menu::{self, ItemWidth};
use cosmic::{Element, widget};
use std::collections::HashMap;
use std::sync::LazyLock;

/// Lo que se puede hacer desde el menú o con un atajo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    CopyReport,
    SaveReport,
    TogglePause,
    ResetSensors,
    Preferences,
    About,
    Page(Page),
}

impl menu::Action for Action {
    type Message = Message;

    fn message(&self) -> Message {
        match self {
            Self::CopyReport => Message::CopyReport,
            Self::SaveReport => Message::SaveReport,
            Self::TogglePause => Message::TogglePause,
            Self::ResetSensors => Message::ResetSensors,
            Self::Preferences => Message::OpenPanel(Panel::Preferences),
            Self::About => Message::OpenPanel(Panel::About),
            Self::Page(page) => Message::SelectPage(*page),
        }
    }
}

static SHORTCUTS: LazyLock<HashMap<KeyBind, Action>> = LazyLock::new(|| {
    let letter = |letter: &str| Key::Character(letter.into());
    let ctrl = |key: Key| KeyBind {
        modifiers: vec![Modifier::Ctrl],
        key,
    };
    let alone = |key: Key| KeyBind {
        modifiers: Vec::new(),
        key,
    };
    let mut shortcuts = HashMap::from([
        (ctrl(letter("c")), Action::CopyReport),
        (ctrl(letter("s")), Action::SaveReport),
        (ctrl(letter("p")), Action::TogglePause),
        (ctrl(letter("r")), Action::ResetSensors),
        (ctrl(letter(",")), Action::Preferences),
        (alone(Key::Named(Named::F1)), Action::About),
    ]);
    // Ctrl+1 a Ctrl+6 van a cada página.
    for (i, page) in Page::ALL.into_iter().enumerate() {
        shortcuts.insert(ctrl(letter(&(i + 1).to_string())), Action::Page(page));
    }
    shortcuts
});

/// Lo que hace una tecla, si es un atajo.
pub fn on_key(event: keyboard::Event) -> Option<Message> {
    let keyboard::Event::KeyPressed {
        key,
        modifiers,
        physical_key,
        repeat: false,
        ..
    } = event
    else {
        return None;
    };
    // Con la tecla física, los atajos andan también en un teclado que no es latino.
    SHORTCUTS
        .iter()
        .find(|(bind, _)| bind.matches(modifiers, &key, Some(&physical_key)))
        .map(|(_, action)| menu::Action::message(action))
}

impl App {
    pub fn view_menu(&self) -> Element<'_, Message> {
        let pause = if self.paused {
            fl!("menu-resume")
        } else {
            fl!("menu-pause")
        };
        let items = vec![
            menu::Item::Button(fl!("menu-copy-report"), None, Action::CopyReport),
            menu::Item::Button(fl!("menu-save-report"), None, Action::SaveReport),
            menu::Item::Divider,
            menu::Item::Button(pause, None, Action::TogglePause),
            menu::Item::Button(fl!("menu-reset"), None, Action::ResetSensors),
            menu::Item::Divider,
            menu::Item::Button(fl!("menu-preferences"), None, Action::Preferences),
            menu::Item::Button(fl!("menu-about"), None, Action::About),
        ];
        let root = Element::from(menu::root(fl!("menu-file")));
        let file = menu::Tree::with_children(
            widget::RcElementWrapper::new(root),
            menu::items(&SHORTCUTS, items),
        );
        menu::bar(vec![file])
            .item_width(ItemWidth::Uniform(320))
            .on_surface_action(Message::Surface)
            .window_id_maybe(self.core.main_window_id())
            .into()
    }
}
