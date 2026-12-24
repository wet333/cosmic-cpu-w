//! El gráfico de líneas de un sensor, de 0 a 100, con los colores del tema de COSMIC.

use cosmic::iced::alignment::Vertical;
use cosmic::iced::core::text::Alignment;
use cosmic::iced::mouse::Cursor;
use cosmic::iced::{Color, Event, Length, Pixels, Point, Rectangle, Size, mouse};
use cosmic::widget::canvas::{self, Frame, Geometry, LineJoin, Path, Stroke};
use cosmic::{Element, Renderer, Theme};
use cpuw_sensors::Track;

/// Lo que ocupan los números del eje, a la derecha.
const AXIS_WIDTH: f32 = 52.0;

/// Cómo se escribe un valor del eje.
type Label<'a> = Box<dyn Fn(f64) -> String + 'a>;

pub struct Chart<'a> {
    values: Vec<f64>,
    /// Sin eje es una miniatura: no tiene números ni reacciona al puntero.
    axis: Option<Label<'a>>,
}

impl<'a> Chart<'a> {
    pub fn thumbnail(track: Option<&Track>) -> Self {
        let values = track.map(|track| track.history().iter().copied().collect());
        Self {
            values: values.unwrap_or_default(),
            axis: None,
        }
    }

    pub fn with_axis(track: Option<&Track>, label: impl Fn(f64) -> String + 'a) -> Self {
        Self {
            axis: Some(Box::new(label)),
            ..Self::thumbnail(track)
        }
    }

    pub fn view<Message: 'a>(self, height: f32) -> Element<'a, Message> {
        cosmic::widget::canvas(self)
            .width(Length::Fill)
            .height(height)
            .into()
    }

    /// Dónde va cada valor. El último siempre toca el borde derecho.
    fn points(&self, plot: Size) -> Vec<Point> {
        let step = plot.width / (Track::HISTORY - 1) as f32;
        let newest = self.values.len().saturating_sub(1);
        self.values
            .iter()
            .enumerate()
            .map(|(i, value)| {
                let x = plot.width - (newest - i) as f32 * step;
                Point::new(x, height_of(*value, plot))
            })
            .collect()
    }
}

/// Queda un píxel libre arriba y abajo para que la línea no se corte.
fn height_of(value: f64, plot: Size) -> f32 {
    let level = (value / 100.0).clamp(0.0, 1.0) as f32;
    1.0 + (1.0 - level) * (plot.height - 2.0)
}

impl<Message> canvas::Program<Message, Theme, Renderer> for Chart<'_> {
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
        let line_color = Color::from(theme.cosmic().accent_color());
        let text_color = Color::from(theme.cosmic().on_bg_component_color());
        let mut frame = Frame::new(renderer, bounds.size());
        let mut plot = bounds.size();
        if let Some(label) = &self.axis {
            plot.width -= AXIS_WIDTH;
            draw_axis(&mut frame, plot, label, text_color);
        }
        let points = self.points(plot);
        draw_line(&mut frame, plot, &points, line_color);
        if let Some(label) = &self.axis
            && let Some(cursor) = cursor.position_in(bounds)
            && let Some(i) = nearest(&points, cursor.x)
        {
            draw_rule(&mut frame, plot, points[i], text_color, line_color);
            let left = (points[i].x + 8.0).min(plot.width - 60.0);
            let position = Point::new(left, 4.0);
            frame.fill_text(caption(label(self.values[i]), position, text_color));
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

/// Las líneas horizontales de 0, 25, 50, 75 y 100, con sus números.
fn draw_axis(frame: &mut Frame, plot: Size, label: &Label, color: Color) {
    let grid = Stroke::default().with_color(Color { a: 0.12, ..color });
    for level in [0.0, 25.0, 50.0, 75.0, 100.0] {
        let y = height_of(level, plot);
        let line = Path::line(Point::new(0.0, y), Point::new(plot.width, y));
        frame.stroke(&line, grid);
        // Los números de las puntas no se salen del gráfico.
        let align_y = match level {
            0.0 => Vertical::Bottom,
            100.0 => Vertical::Top,
            _ => Vertical::Center,
        };
        let position = Point::new(plot.width + AXIS_WIDTH, y);
        frame.fill_text(canvas::Text {
            align_x: Alignment::Right,
            align_y,
            ..caption(label(level), position, Color { a: 0.7, ..color })
        });
    }
}

/// La línea y el área que queda debajo.
fn draw_line(frame: &mut Frame, plot: Size, points: &[Point], color: Color) {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return;
    };
    let area = Path::new(|path| {
        path.move_to(Point::new(first.x, plot.height));
        points.iter().for_each(|point| path.line_to(*point));
        path.line_to(Point::new(last.x, plot.height));
        path.close();
    });
    frame.fill(&area, Color { a: 0.2, ..color });
    let line = Path::new(|path| {
        path.move_to(*first);
        points.iter().for_each(|point| path.line_to(*point));
    });
    let stroke = Stroke::default()
        .with_color(color)
        .with_width(2.0)
        .with_line_join(LineJoin::Round);
    frame.stroke(&line, stroke);
}

/// La marca sobre el valor que señala el puntero.
fn draw_rule(frame: &mut Frame, plot: Size, point: Point, rule: Color, dot: Color) {
    let line = Path::line(Point::new(point.x, 0.0), Point::new(point.x, plot.height));
    frame.stroke(&line, Stroke::default().with_color(rule));
    frame.fill(&Path::circle(point, 4.0), dot);
}

fn nearest(points: &[Point], x: f32) -> Option<usize> {
    let distance = |i: &usize| (points[*i].x - x).abs();
    (0..points.len()).min_by(|a, b| distance(a).total_cmp(&distance(b)))
}

/// Texto chico. La fuente se pone a mano porque `canvas::Text` no usa la del tema.
fn caption(content: String, position: Point, color: Color) -> canvas::Text {
    canvas::Text {
        content,
        position,
        color,
        size: Pixels(12.0),
        font: cosmic::font::default(),
        ..canvas::Text::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLOT: Size = Size::new(590.0, 102.0);

    fn chart(values: &[f64]) -> Chart<'static> {
        Chart {
            values: values.to_vec(),
            axis: None,
        }
    }

    #[test]
    fn the_newest_value_touches_the_right_edge() {
        let points = chart(&[0.0, 50.0, 100.0]).points(PLOT);
        assert_eq!(points[2], Point::new(590.0, 1.0));
        assert_eq!(points[1], Point::new(580.0, 51.0));
        assert_eq!(points[0], Point::new(570.0, 101.0));
    }

    #[test]
    fn a_chart_without_values_is_empty() {
        assert!(chart(&[]).points(PLOT).is_empty());
        assert_eq!(nearest(&[], 10.0), None);
    }

    #[test]
    fn values_out_of_range_stay_inside() {
        let points = chart(&[-5.0, 130.0]).points(PLOT);
        assert_eq!(points[0].y, 101.0);
        assert_eq!(points[1].y, 1.0);
    }
}
