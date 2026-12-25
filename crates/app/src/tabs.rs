//! Las pestañas: una por página.
//!
//! Van en la barra de título, donde no le sacan lugar a la página. Si la ventana es angosta bajan a su
//! propia fila, y si es más angosta todavía solo dice su nombre la que está elegida.

use crate::app::Message;
use crate::pages::Page;
use crate::ui;
use cosmic::Element;
use cosmic::iced::Length;
use cosmic::widget::segmented_button::{Entity, SingleSelectModel};
use cosmic::widget::{container, mouse_area};

/// Con menos ancho que esto no entran en la barra de título, al lado del menú y los botones. Está medido
/// en el peor caso: en español, en pausa (el botón dice «Reanudar») y con la densidad más amplia.
const FITS_IN_HEADER: f32 = 1040.0;
/// Con menos ancho que esto no entran todos los nombres.
const FITS_NAMES: f32 = 680.0;
/// El aire a cada lado de una pestaña, y entre su ícono y su nombre. No son los del tema: cambian con su
/// densidad, y las pestañas dejarían de entrar.
const PADDING: u16 = 10;
const ICON_GAP: u16 = 6;

pub struct Tabs {
    model: SingleSelectModel,
    /// El ancho de la ventana.
    width: f32,
}

impl Tabs {
    pub fn new(page: Page) -> Self {
        let mut model = SingleSelectModel::default();
        for page in Page::ALL {
            model.insert().icon(page.icon()).data(page);
        }
        let mut tabs = Self { model, width: 0.0 };
        tabs.select(page);
        tabs
    }

    /// La página elegida.
    pub fn page(&self) -> Page {
        self.model.active_data().copied().unwrap_or_default()
    }

    pub fn select(&mut self, page: Page) {
        let tab = self.model.iter().find(|tab| self.page_of(*tab) == page);
        if let Some(tab) = tab {
            self.model.activate(tab);
        }
        self.write_names();
    }

    /// La página de una pestaña.
    pub fn page_of(&self, tab: Entity) -> Page {
        self.model.data(tab).copied().unwrap_or_default()
    }

    pub fn resize(&mut self, width: f32) {
        self.width = width;
        self.write_names();
    }

    /// Escribe los nombres que entran, en el idioma elegido.
    pub fn write_names(&mut self) {
        for tab in self.model.iter().collect::<Vec<_>>() {
            if self.width >= FITS_NAMES || self.model.is_active(tab) {
                self.model.text_set(tab, self.page_of(tab).title());
            } else {
                self.model.text_remove(tab);
            }
        }
    }

    /// Las pestañas para la barra de título. `None` si no entran: van en [`Self::below_header`].
    pub fn in_header(&self) -> Option<Element<'_, Message>> {
        // `mouse_area` se queda con el clic. Si no, también le llega a la barra de título, que mueve la
        // ventana o la maximiza.
        (self.width >= FITS_IN_HEADER).then(|| mouse_area(self.view()).into())
    }

    /// Las pestañas en su propia fila. `None` si ya están en la barra de título.
    pub fn below_header(&self) -> Option<Element<'_, Message>> {
        let is_below = self.width < FITS_IN_HEADER;
        is_below.then(|| container(self.view()).center_x(Length::Fill).into())
    }

    fn view(&self) -> Element<'_, Message> {
        ui::tab_bar(&self.model)
            .button_height(32)
            .button_padding([PADDING, 0, PADDING, 0])
            .button_spacing(ICON_GAP)
            .width(Length::Shrink)
            .on_activate(Message::SelectTab)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Los nombres a la vista, en orden.
    fn names(tabs: &Tabs) -> Vec<&str> {
        let model = &tabs.model;
        model.iter().filter_map(|tab| model.text(tab)).collect()
    }

    #[test]
    fn it_opens_on_the_page_that_was_asked() {
        for page in Page::ALL {
            assert_eq!(Tabs::new(page).page(), page);
        }
    }

    #[test]
    fn a_wide_window_has_the_tabs_in_the_header() {
        let mut tabs = Tabs::new(Page::Cpu);
        tabs.resize(FITS_IN_HEADER);
        assert!(tabs.in_header().is_some() && tabs.below_header().is_none());
        tabs.resize(FITS_IN_HEADER - 1.0);
        assert!(tabs.in_header().is_none() && tabs.below_header().is_some());
    }

    #[test]
    fn in_a_very_narrow_window_only_the_chosen_tab_has_a_name() {
        let mut tabs = Tabs::new(Page::Cpu);
        tabs.resize(FITS_NAMES);
        assert_eq!(names(&tabs).len(), Page::ALL.len());
        tabs.resize(FITS_NAMES - 1.0);
        assert_eq!(names(&tabs), [Page::Cpu.title()]);
        tabs.select(Page::Memory);
        assert_eq!(names(&tabs), [Page::Memory.title()]);
    }
}
