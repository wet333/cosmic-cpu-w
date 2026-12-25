//! Lo que se dibuja en un gráfico: la grilla, las líneas y, a la derecha, los valores.

use super::geometry::{Plot, nearest};
use super::{Axis, Chart, DOT, Line};
use crate::ui::paint::{self, Paint, crisp, hatching, line, solid};
use crate::ui::spread::spread;
use cosmic::iced::{Color, Point, Rectangle, Size};
use cosmic::widget::canvas::{Frame, LineJoin, Path, Stroke};
use cpuw_sensors::Track;

/// Entre un texto y el de abajo.
const LINE_HEIGHT: f32 = 16.0;

/// Un valor que se escribe a la derecha, a la altura que le toca.
pub struct Mark<'a> {
    y: f32,
    value: String,
    name: &'a str,
    /// Dónde está sobre su línea, y de qué color. El límite no lleva un punto.
    dot: Option<(Point, Color)>,
}

impl Chart {
    /// El papel cuadriculado, los números de la izquierda y el límite.
    pub(super) fn draw_grid(&self, frame: &mut Frame, plot: Plot, axis: &Axis, paint: Paint) {
        let Size { width, height } = plot.size;
        let across = |y| line((0.0, y), (width, y));
        // Una línea vertical cada diez mediciones.
        let ten = 10.0 * width / (Track::HISTORY - 1) as f32;
        for i in 1..=(width / ten) as usize {
            let x = crisp(width - i as f32 * ten);
            let down = line((x, 0.0), (x, height));
            frame.stroke(&down, solid(paint.trace(0.09), 1.0));
        }
        let count = ((plot.top - plot.bottom) / axis.step).round() as u32;
        for i in 0..=count {
            let value = plot.bottom + f64::from(i) * axis.step;
            let y = plot.y(value);
            frame.stroke(&across(crisp(y)), solid(paint.trace(0.16), 1.0));
            // Los números de las puntas no se salen del gráfico.
            let position = Point::new(-8.0, y.clamp(8.0 - DOT, height - 8.0 + DOT));
            let number = paint::small_number(self.show(value), position, paint.muted());
            frame.fill_text(paint::right_aligned(number));
        }
        let bottom = crisp(plot.y(plot.bottom));
        let axes = Path::new(|path| {
            path.move_to(Point::new(crisp(0.0), 0.0));
            path.line_to(Point::new(crisp(0.0), bottom));
            path.line_to(Point::new(width, bottom));
        });
        frame.stroke(&axes, solid(paint.trace(0.6), 1.0));
        if let Some((_, limit)) = &axis.limit {
            // Lo que pasa del límite va rayado.
            let y = plot.y(*limit);
            let beyond = Rectangle::with_size(Size::new(width, y));
            frame.stroke(&hatching(beyond), solid(paint.trace(0.3), 1.0));
            frame.stroke(&across(y), solid(paint.gray(0.9), 1.5));
        }
    }

    pub(super) fn draw_lines(&self, frame: &mut Frame, plot: Plot, paint: Paint) {
        for line in &self.lines {
            let points = plot.points(&line.values);
            // Donde falta una lectura, la línea se corta.
            for run in points.split(Option::is_none) {
                let run: Vec<Point> = run.iter().flatten().copied().collect();
                let path = polyline(&run);
                let ink = solid(paint.ink, 1.5).with_line_join(LineJoin::Round);
                if self.units.is_some() {
                    // Cada color a la altura de sus grados.
                    let bottom = Point::new(0.0, plot.size.height);
                    let range = (plot.bottom, plot.top);
                    let style = paint::heat_scale(bottom, Point::ORIGIN, range);
                    let band = ink.with_width(6.0);
                    frame.stroke(&path, Stroke { style, ..band });
                }
                frame.stroke(&path, ink);
                if let (None, Some(last)) = (&self.axis, run.last()) {
                    frame.fill(&Path::circle(*last, 2.5), paint.ink);
                }
            }
        }
    }

    /// El último valor de cada línea, si se pudo leer, y el límite. Con el puntero sobre el gráfico
    /// (`pointed`), los valores son los de ese momento.
    pub(super) fn marks<'a>(
        &'a self,
        plot: Plot,
        axis: &'a Axis,
        pointed: Option<f32>,
        paint: Paint,
    ) -> Vec<Mark<'a>> {
        let lines = self.lines.iter();
        let lines: Vec<(&Line, Vec<Option<Point>>)> = lines
            .map(|line| (line, plot.points(&line.values)))
            .collect();
        // Un solo momento para todas las líneas. La que no se pudo leer en ese momento no lleva valor.
        let points = lines.iter().flat_map(|(_, points)| points.iter().flatten());
        let x = match pointed {
            Some(pointed) => nearest(points, pointed),
            None => Some(plot.size.width),
        };
        let current = lines.iter().filter_map(|(line, points)| {
            let mut readings = points.iter().flatten().zip(line.values.iter().flatten());
            let (&point, &value) = readings.find(|(point, _)| Some(point.x) == x)?;
            Some(Mark {
                y: point.y,
                value: self.show(value),
                name: &line.name,
                dot: Some((point, self.color(value, paint))),
            })
        });
        let limit = axis.limit.iter().map(|(name, limit)| Mark {
            y: plot.y(*limit),
            value: self.show(*limit),
            name,
            dot: None,
        });
        current.chain(limit).collect()
    }
}

/// Los bordes de una miniatura: el de abajo es cero, y el de arriba el valor más alto que entra.
pub fn draw_edges(frame: &mut Frame, plot: Plot, paint: Paint) {
    let Size { width, height } = plot.size;
    for y in [crisp(0.0), crisp(height)] {
        let edge = line((0.0, y), (width, y));
        frame.stroke(&edge, solid(paint.trace(0.3), 1.0));
    }
}

/// La raya vertical que une los valores del momento que señala el puntero.
pub fn draw_rule(frame: &mut Frame, plot: Plot, marks: &[Mark], paint: Paint) {
    if let Some((dot, _)) = marks.iter().find_map(|mark| mark.dot) {
        let x = crisp(dot.x);
        let rule = line((x, 0.0), (x, plot.size.height));
        frame.stroke(&rule, solid(paint.trace(0.6), 1.0));
    }
}

pub fn draw_marks(frame: &mut Frame, plot: Plot, marks: &[Mark], shows_names: bool, paint: Paint) {
    let wanted: Vec<f32> = marks.iter().map(|mark| mark.y).collect();
    let heights = spread(&wanted, LINE_HEIGHT, plot.size.height);
    let left = plot.size.width + 14.0;
    for (mark, y) in marks.iter().zip(heights) {
        let position = Point::new(left, y);
        match mark.dot {
            Some((center, color)) => {
                // Si el valor se corrió para no tapar a otro, la línea dice de cuál es.
                if center.x >= plot.size.width - 1.0 {
                    let leader = line((center.x, center.y), (left - 3.0, y));
                    frame.stroke(&leader, solid(paint.trace(0.7), 1.0));
                }
                let circle = Path::circle(center, DOT - 1.0);
                frame.fill(&circle, color);
                frame.stroke(&circle, solid(paint.ink, 1.5));
                frame.fill_text(paint::number(&mark.value, position, 13.0, paint.ink));
            }
            None => {
                frame.fill_text(paint::small_number(&mark.value, position, paint.muted()));
            }
        }
        if shows_names {
            let position = Point::new(left + 54.0, y);
            frame.fill_text(paint::text(mark.name, position, 12.0, paint.muted()));
        }
    }
}

fn polyline(points: &[Point]) -> Path {
    Path::new(|path| {
        let mut points = points.iter();
        if let Some(first) = points.next() {
            path.move_to(*first);
        }
        points.for_each(|point| path.line_to(*point));
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Units;
    use cosmic::iced::Size;

    #[test]
    fn every_value_is_of_the_moment_pointed_at() {
        // Las dos líneas se leyeron juntas una vez. Después, solo la primera.
        let line = |name: &str, values: [Option<f64>; 2]| Line {
            name: name.into(),
            values: values.into(),
        };
        let mut chart = Chart::temperatures([], None, Units::default());
        chart.lines = vec![
            line("chip", [Some(50.0), Some(51.0)]),
            line("hotspot", [Some(60.0), None]),
        ];
        let plot = Plot {
            size: Size::new(590.0, 102.0),
            bottom: 20.0,
            top: 100.0,
        };
        let paint = Paint {
            ink: Color::WHITE,
            paper: Color::BLACK,
        };
        let axis = chart.axis.as_ref().unwrap();
        let names = |pointed| -> Vec<&str> {
            let marks = chart.marks(plot, axis, pointed, paint);
            marks.iter().map(|mark| mark.name).collect()
        };
        assert_eq!(names(Some(580.0)), ["chip", "hotspot"]);
        assert_eq!(names(Some(590.0)), ["chip"]);
        assert_eq!(names(None), ["chip"]);
    }
}
