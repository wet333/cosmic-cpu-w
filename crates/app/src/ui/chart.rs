//! Los gráficos de líneas: el último rato de uno o más sensores.
//!
//! Las líneas son de tinta. La de una temperatura va además sobre una banda del color de sus grados. Cómo
//! se dibuja cada cosa está en `chart/draw.rs`, y las cuentas en `chart/geometry.rs`.

mod draw;
mod geometry;

use super::paint::{self, Paint};
use crate::format::{Units, percent};
use crate::heat;
use cosmic::iced::mouse::{self, Cursor};
use cosmic::iced::{Color, Event, Length, Point, Rectangle, Size, Vector};
use cosmic::widget::canvas::{self, Geometry};
use cosmic::{Element, Renderer, Theme};
use cpuw_sensors::Track;
use geometry::Plot;

/// Lo que ocupan los números de la izquierda.
const NUMBERS_WIDTH: f32 = 52.0;
/// Lo que ocupan los valores de la derecha, con su nombre y sin él.
const NAMES_WIDTH: f32 = 184.0;
const VALUES_WIDTH: f32 = 66.0;
/// Desde qué ancho se escriben los nombres. Con varias líneas hacen falta antes, para saber cuál es cuál.
const NAMES_FIT: f32 = 520.0;
const SEVERAL_NAMES_FIT: f32 = 340.0;
/// El radio del punto que marca un valor. Queda ese lugar libre arriba y abajo, para que entre entero.
const DOT: f32 = 5.0;

pub struct Chart {
    lines: Vec<Line>,
    /// El valor de abajo y el de arriba.
    range: (f64, f64),
    /// En qué unidad se escriben las temperaturas. `None` si son porcentajes.
    units: Option<Units>,
    /// Sin esto es una miniatura: no tiene números ni reacciona al puntero.
    axis: Option<Axis>,
}

struct Line {
    name: String,
    /// `None` son las mediciones en las que no se pudo leer.
    values: Vec<Option<f64>>,
}

struct Axis {
    /// Cada cuánto va una línea horizontal.
    step: f64,
    /// Un tope que se marca como una pared, con su nombre.
    limit: Option<(String, f64)>,
}

impl Chart {
    /// Una línea sola, sin números. `top` es el valor del borde de arriba; el de abajo es cero.
    pub fn thumbnail(track: Option<&Track>, top: f64) -> Self {
        Self {
            lines: vec![Line::new(String::new(), track)],
            range: (0.0, top.max(f64::MIN_POSITIVE)),
            units: None,
            axis: None,
        }
    }

    /// Un porcentaje, de 0 a 100.
    pub fn percent(name: String, track: Option<&Track>) -> Self {
        Self {
            lines: vec![Line::new(name, track)],
            axis: Some(Axis {
                step: 25.0,
                limit: None,
            }),
            ..Self::thumbnail(None, 100.0)
        }
    }

    /// Una o más temperaturas en °C, cada una con su nombre.
    pub fn temperatures<'t>(
        lines: impl IntoIterator<Item = (String, &'t Track)>,
        limit: Option<(String, f64)>,
        units: Units,
    ) -> Self {
        let lines: Vec<Line> = lines
            .into_iter()
            .map(|(name, track)| Line::new(name, Some(track)))
            .collect();
        let values = lines.iter().flat_map(|line| line.values.iter().flatten());
        let highest = values
            .chain(limit.iter().map(|(_, celsius)| celsius))
            .fold(0.0, |a: f64, b| a.max(*b));
        Self {
            lines,
            range: (20.0, if highest > 100.0 { 120.0 } else { 100.0 }),
            units: Some(units),
            axis: Some(Axis { step: 20.0, limit }),
        }
    }

    pub fn view<'a, Message: 'a>(self, height: f32) -> Element<'a, Message> {
        cosmic::widget::canvas(self)
            .width(Length::Fill)
            .height(height)
            .into()
    }

    fn shows_names(&self, width: f32) -> bool {
        let is_alone = self.lines.len() < 2;
        width
            >= if is_alone {
                NAMES_FIT
            } else {
                SEVERAL_NAMES_FIT
            }
    }

    /// La parte del gráfico donde van las líneas.
    fn plot_area(&self, bounds: Size) -> Rectangle {
        if self.axis.is_none() {
            // Con lugar para el punto del último valor.
            return Rectangle::with_size(bounds).shrink(3.0);
        }
        let right = if self.shows_names(bounds.width) {
            NAMES_WIDTH
        } else {
            VALUES_WIDTH
        };
        let width = bounds.width - NUMBERS_WIDTH - right;
        Rectangle::new(
            Point::new(NUMBERS_WIDTH, DOT),
            Size::new(width.max(1.0), bounds.height - 2.0 * DOT),
        )
    }

    /// Un valor escrito en su unidad.
    fn show(&self, value: f64) -> String {
        match self.units {
            Some(units) => units.temperature(value),
            None => percent(value),
        }
    }

    /// El color de un valor.
    fn color(&self, value: f64, paint: Paint) -> Color {
        match self.units {
            Some(_) => heat::color(value),
            None => paint.ink,
        }
    }
}

impl Line {
    fn new(name: String, track: Option<&Track>) -> Self {
        let values = track.map(|track| track.history().iter().copied().collect());
        Self {
            name,
            values: values.unwrap_or_default(),
        }
    }
}

impl<Message> canvas::Program<Message, Theme, Renderer> for Chart {
    /// Si el puntero está encima.
    type State = bool;

    /// iced solo redibuja si alguien lo pide: hace falta mientras el puntero se mueve por el gráfico.
    fn update(
        &self,
        hovered: &mut bool,
        event: &Event,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> Option<canvas::Action<Message>> {
        if self.axis.is_none() || !matches!(event, Event::Mouse(_)) {
            return None;
        }
        let was_hovered = std::mem::replace(hovered, cursor.is_over(bounds));
        (was_hovered || *hovered).then(canvas::Action::request_redraw)
    }

    fn draw(
        &self,
        _hovered: &bool,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> Vec<Geometry> {
        let paint = Paint::of(theme);
        let mut frame = paint::frame(renderer, bounds);
        let area = self.plot_area(bounds.size());
        let plot = Plot {
            size: area.size(),
            bottom: self.range.0,
            top: self.range.1,
        };
        frame.translate(Vector::new(area.x, area.y));
        match &self.axis {
            Some(axis) => self.draw_grid(&mut frame, plot, axis, paint),
            None => draw::draw_edges(&mut frame, plot, paint),
        }
        self.draw_lines(&mut frame, plot, paint);
        if let Some(axis) = &self.axis {
            let pointed = cursor.position_in(bounds).map(|cursor| cursor.x - area.x);
            let marks = self.marks(plot, axis, pointed, paint);
            if pointed.is_some() {
                draw::draw_rule(&mut frame, plot, &marks, paint);
            }
            let shows_names = self.shows_names(bounds.width);
            draw::draw_marks(&mut frame, plot, &marks, shows_names, paint);
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _hovered: &bool,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> mouse::Interaction {
        if self.axis.is_some() && cursor.is_over(bounds) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpuw_sensors::{Quantity, SensorId, Sensors};

    #[test]
    fn a_temperature_never_leaves_the_chart() {
        let top_with = |celsius| {
            let mut sensors = Sensors::default();
            let id = SensorId::new("memory", "temperature");
            sensors.record(id.clone(), Quantity::Temperature, Some(celsius));
            let line = (String::new(), sensors.get(&id).unwrap());
            Chart::temperatures([line], None, Units::default()).range.1
        };
        assert_eq!((top_with(60.0), top_with(108.0)), (100.0, 120.0));
    }
}
