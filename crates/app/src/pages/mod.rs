//! Las páginas de la barra lateral, una por archivo.
//!
//! Cada una tiene lo mismo: `sections` arma sus fichas (que también usa el informe) y `view` las
//! dibuja, junto con lo que solo tiene sentido en pantalla (gráficos, barras, pestañas). «Sensores» es
//! la excepción: es una tabla y no tiene fichas.
//!
//! Para agregar una página: su archivo, y su variante en [`Page`] y en [`Page::ALL`]. El compilador
//! pide lo demás.

pub mod board;
pub mod cpu;
pub mod graphics;
pub mod memory;
pub mod sensors;
pub mod summary;

use crate::app::{App, Message};
use crate::format::{self, Units};
use crate::machine::Machine;
use crate::sheet::Section;
use crate::{fl, ui};
use cosmic::iced::Length;
use cosmic::widget::icon::Icon;
use cosmic::widget::{self, column, container, text};
use cosmic::{Element, theme};
use cpuw_sensors::SensorId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Page {
    #[default]
    Summary,
    Cpu,
    Board,
    Memory,
    Graphics,
    Sensors,
}

/// Más ancho que esto, el nombre y el valor de una fila quedan demasiado lejos.
const MAX_WIDTH: f32 = 1000.0;
/// Con menos ancho que esto, las cosas van una abajo de la otra.
pub const NARROW: f32 = 600.0;

impl Page {
    pub const ALL: [Self; 6] = [
        Self::Summary,
        Self::Cpu,
        Self::Board,
        Self::Memory,
        Self::Graphics,
        Self::Sensors,
    ];

    /// Cómo se pide en la terminal: `cpu-w --page <nombre>`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Summary => "summary",
            Self::Cpu => "cpu",
            Self::Board => "board",
            Self::Memory => "memory",
            Self::Graphics => "graphics",
            Self::Sensors => "sensors",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|page| page.name() == name)
    }

    /// Sus fichas, para el informe.
    pub fn sections(self, machine: &Machine, units: Units) -> Vec<Section> {
        match self {
            Self::Summary => summary::sections(machine),
            Self::Cpu => cpu::sections(machine, units),
            Self::Board => board::sections(machine),
            Self::Memory => memory::sections(machine),
            Self::Graphics => graphics::sections(machine, units),
            // Es una tabla: el informe la escribe aparte.
            Self::Sensors => Vec::new(),
        }
    }

    pub fn title(self) -> String {
        match self {
            Self::Summary => fl!("page-summary"),
            Self::Cpu => fl!("page-cpu"),
            Self::Board => fl!("page-board"),
            Self::Memory => fl!("page-memory"),
            Self::Graphics => fl!("page-graphics"),
            Self::Sensors => fl!("page-sensors"),
        }
    }

    /// Los temas de íconos no traen un procesador ni una placa de video: esos van en el programa.
    pub fn icon(self) -> Icon {
        let own = |svg: &'static [u8]| widget::icon::from_svg_bytes(svg).symbolic(true).icon();
        match self {
            Self::Summary => widget::icon::from_name("computer-symbolic").icon(),
            Self::Cpu => own(include_bytes!("../../res/icons/cpu-symbolic.svg")),
            Self::Board => own(include_bytes!("../../res/icons/board-symbolic.svg")),
            Self::Memory => own(include_bytes!("../../res/icons/memory-symbolic.svg")),
            Self::Graphics => own(include_bytes!("../../res/icons/gpu-symbolic.svg")),
            Self::Sensors => own(include_bytes!("../../res/icons/sensors-symbolic.svg")),
        }
        .size(16)
    }
}

/// Dos tarjetas con gráfico, una al lado de la otra: cuánto trabaja una parte y qué tan caliente está.
fn activity<'a>(
    machine: &'a Machine,
    usage: &SensorId,
    temperature: &SensorId,
    units: Units,
    width: f32,
) -> Element<'a, Message> {
    let celsius = move |value| units.temperature(value);
    let cards = vec![
        ui::detailed_card(fl!("usage"), machine.track(usage), format::percent),
        ui::detailed_card(fl!("temperature"), machine.track(temperature), celsius),
    ];
    ui::grid(cards, if width < NARROW { 1 } else { 2 })
}

impl App {
    /// La página elegida, con su título, centrada y con su propia barra de desplazamiento.
    pub fn view_page(&self) -> Element<'_, Message> {
        let page = self.page();
        let Some(machine) = &self.machine else {
            return container(text::body(fl!("reading")))
                .center(Length::Fill)
                .into();
        };
        let content = widget::responsive(move |area| {
            let units = self.config.units();
            let body = match page {
                Page::Summary => summary::view(machine, units, area.width),
                Page::Cpu => cpu::view(machine, units, &self.cpu_tabs, area.width),
                Page::Board => board::view(machine),
                Page::Memory => memory::view(machine, &self.slots),
                Page::Graphics => graphics::view(machine, units, &self.gpus, area.width),
                Page::Sensors => sensors::view(self, machine, area.width),
            };
            let spacing = theme::spacing();
            let side = if area.width < NARROW {
                spacing.space_s
            } else {
                spacing.space_l
            };
            let content = column![text::title3(page.title()), body]
                .spacing(spacing.space_m)
                .padding([0, side, spacing.space_l, side])
                .max_width(MAX_WIDTH);
            widget::scrollable(container(content).center_x(Length::Fill)).into()
        });
        // Con un identificador por página, cada una empieza desde arriba. Sin él, heredaría hasta
        // dónde se bajó en la anterior.
        widget::id_container(content, widget::Id::new(format!("{page:?}"))).into()
    }
}
