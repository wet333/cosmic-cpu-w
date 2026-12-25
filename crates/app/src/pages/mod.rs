//! Las páginas, cada una con su pestaña.
//!
//! Cada una es un archivo con lo que dice y una carpeta con cómo se ve. En `cpu.rs`, por ejemplo,
//! `sections` arma las fichas de la CPU, que también usa el informe. En `cpu/view.rs`, `view` las dibuja
//! junto con lo que solo tiene sentido en pantalla: dibujos, gráficos y barras. «Sensores» es la
//! excepción: es una tabla, no tiene fichas y es un solo archivo.
//!
//! Para agregar una página: su archivo, su carpeta y su variante en [`Page`] y en [`Page::ALL`]. El
//! compilador pide lo demás, menos los anchos de `tabs.rs`: hay que ver si entra la pestaña nueva.

pub mod board;
pub mod cpu;
pub mod graphics;
mod layout;
pub mod memory;
mod scroll;
pub mod sensors;
pub mod summary;

pub use scroll::Scroll;

use crate::app::{App, Message};
use crate::format::{self, Units};
use crate::machine::Machine;
use crate::sheet::Section;
use crate::ui::{Chart, TitleBlock};
use crate::{fl, ui};
use cosmic::iced::{Length, Padding, Size};
use cosmic::widget::icon::Icon;
use cosmic::widget::{self, column, container, text};
use cosmic::{Element, theme};
use cpuw_sensors::Track;
use layout::Layout;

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

/// Con menos ancho que esto, las cosas van una abajo de la otra.
const NARROW: f32 = 600.0;
/// Con menos ancho que esto, los datos de un dibujo van abajo de él y no al lado, y los gráficos también.
const SIDE_BY_SIDE: f32 = 700.0;

/// Lo que mira una página para dibujarse.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    pub app: &'a App,
    pub machine: &'a Machine,
    pub units: Units,
    layout: Layout,
}

impl<'a> Context<'a> {
    /// El ancho que tiene cada campo de la página.
    fn width(&self) -> f32 {
        self.layout.column
    }

    fn is_narrow(&self) -> bool {
        self.width() < NARROW
    }

    /// Si dos cosas grandes entran una al lado de la otra.
    fn fits_side_by_side(&self) -> bool {
        self.width() >= SIDE_BY_SIDE
    }

    /// La hoja de la página. En una ventana ancha, lo que se mide (`live`) va a la izquierda y los datos a
    /// la derecha. En las demás, los datos van abajo.
    fn sheet(
        &self,
        title: TitleBlock<'a>,
        live: impl IntoIterator<Item = Element<'a, Message>>,
        data: impl IntoIterator<Item = Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let live = live.into_iter().collect();
        let data = data.into_iter().collect();
        let columns = self.layout.share(live, data);
        let width = self.layout.sheet(columns.len());
        container(ui::sheet(title, columns)).width(width).into()
    }

    /// Uno al lado del otro si entran, o si no uno abajo del otro.
    fn side_by_side(&self, fields: Vec<Element<'a, Message>>) -> Element<'a, Message> {
        let columns = if self.fits_side_by_side() {
            fields.len()
        } else {
            1
        };
        ui::grid(fields, columns)
    }

    /// El rótulo de la página. Dice también cuánto hace que se mide, si hay lugar.
    fn title_block(&self, title: String, detail: String) -> TitleBlock<'a> {
        let time = ui::figure(&self.app.measured_time(), 15.0);
        // En pausa no se mide, pero ese tiempo sigue pasando.
        let shows_time = !self.is_narrow() && !self.app.paused;
        TitleBlock {
            icon: None,
            title,
            detail,
            cell: shows_time.then(|| ui::cell(fl!("measuring-for"), time)),
            tabs: None,
        }
    }

    /// Un dibujo con sus datos al lado, o abajo si no entran. `portion` es cuánto del ancho lleva el
    /// dibujo, y `draw` lo hace del ancho que recibe.
    fn beside(
        &self,
        portion: f32,
        name: String,
        note: Option<String>,
        draw: impl FnOnce(f32) -> Element<'a, Message>,
        data: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let side = theme::spacing().space_s;
        // Sin la línea del medio: así la mitad es la misma que la de una grilla.
        let width = self
            .fits_side_by_side()
            .then_some((self.width() - 1.0) * portion);
        let room = width.unwrap_or(self.width()) - 2.0 * f32::from(side);
        let drawing = container(draw(room))
            .center_x(Length::Fill)
            .padding([0, side, side, side]);
        ui::beside(width, column![ui::band(name, note), drawing], data)
    }

    /// Un campo por cada ficha.
    fn facts(self, sections: Vec<Section>) -> impl Iterator<Item = Element<'a, Message>> {
        let sections = sections.into_iter();
        sections.map(move |section| ui::facts(section, self.width()))
    }

    /// Un campo con un gráfico, que dice de cuánto tiempo es.
    fn chart_field(&self, title: String, chart: Chart) -> Element<'a, Message> {
        ui::titled(
            title,
            Some(self.chart_time()),
            chart.view(self.layout.chart),
        )
    }

    /// `Último minuto`
    fn chart_time(&self) -> String {
        format::last(self.app.config.interval() * Track::HISTORY as u32)
    }
}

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

impl App {
    /// La página elegida, con su título, centrada y con su propia barra de desplazamiento.
    pub fn view_page(&self) -> Element<'_, Message> {
        let page = self.page();
        // Sin la primera medición, las páginas dirían que faltan cosas que no faltan.
        let measured = |machine: &&Machine| !machine.groups.is_empty();
        let Some(machine) = self.machine.as_ref().filter(measured) else {
            return container(text::body(fl!("reading")))
                .center(Length::Fill)
                .into();
        };
        let content = widget::responsive(move |area| {
            let spacing = theme::spacing();
            let side = if area.width < NARROW {
                spacing.space_s
            } else {
                spacing.space_l
            };
            let room = Size::new(area.width - 2.0 * f32::from(side), area.height);
            let layout = Layout::new(room);
            let context = Context {
                app: self,
                machine,
                units: self.config.units(),
                layout,
            };
            let body = match page {
                Page::Summary => summary::view(context),
                Page::Cpu => cpu::view(context),
                Page::Board => board::view(context),
                Page::Memory => memory::view(context),
                Page::Graphics => graphics::view(context),
                Page::Sensors => sensors::view(context),
            };
            let padding = Padding::from([side, 0]).bottom(spacing.space_l);
            widget::scrollable(container(body).padding(padding).center_x(Length::Fill))
                .id(scroll::page_id())
                .into()
        });
        // Una fila de la página no se entera si el puntero salta desde ella a las pestañas.
        let content = widget::mouse_area(content).on_exit(Message::PointerLeft);
        // Con un identificador por página, cada una empieza desde arriba. Sin él, heredaría hasta
        // dónde se bajó en la anterior.
        widget::id_container(content, widget::Id::new(format!("{page:?}"))).into()
    }
}
