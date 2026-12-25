//! Un globo que señala una parte del dibujo, y que reacciona al puntero junto con ella.

use crate::ui::balloon::{Balloon, Heat};
use crate::ui::paint::{self, Paint, line, solid};
use cosmic::iced::Point;
use cosmic::widget::canvas::{Frame, Path};

const RADIUS: f32 = 10.0;
const VALUE_SIZE: f32 = 14.0;

pub struct Callout<Message> {
    pub balloon: Balloon,
    pub center: (f32, f32),
    /// Los lugares que señala: a cada uno le llega una línea.
    pub targets: Vec<(f32, f32)>,
    /// Lo que se escribe al lado del globo.
    pub value: Option<(String, Side)>,
    /// Los contornos de la parte. Ahí adentro el puntero también la señala.
    pub shapes: Vec<Vec<(f32, f32)>>,
    /// Qué hacer cuando el puntero entra, cuando sale y cuando se toca.
    pub messages: [Message; 3],
}

/// De qué lado del globo va su valor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl<Message> Callout<Message> {
    pub fn contains(&self, point: Point) -> bool {
        Point::from(self.center).distance(point) <= RADIUS + 2.0
            || self.shapes.iter().any(|shape| is_inside(shape, point))
    }

    pub fn draw_leaders(&self, frame: &mut Frame, paint: Paint) {
        let ink = match self.balloon.heat {
            Heat::Unknown if !self.balloon.is_pointed => paint.gray(0.75),
            _ => paint.ink,
        };
        for target in &self.targets {
            let leader = line(self.center, *target);
            // Un borde de papel, para que se distinga de las líneas del dibujo.
            frame.stroke(&leader, solid(paint.paper, 4.0));
            frame.stroke(&leader, solid(ink, 1.0));
            frame.fill(&Path::circle((*target).into(), 2.5), ink);
        }
    }

    /// `smallest` es el tamaño del texto más chico que se lee.
    pub fn draw_balloon(&self, frame: &mut Frame, smallest: f32, paint: Paint) {
        let center = Point::from(self.center);
        // En un dibujo chico no se achican tanto como él.
        let radius = RADIUS.max(smallest * 0.8);
        if self.targets.is_empty() {
            // Está arriba de lo que señala: un borde de papel lo separa del dibujo.
            frame.fill(&Path::circle(center, radius + 3.0), paint.paper);
        }
        self.balloon.draw(frame, center, radius, paint);
        if let Some((value, side)) = &self.value {
            let size = VALUE_SIZE.max(smallest);
            // Con lugar para el aro que lleva si está señalado.
            let gap = radius + 8.0;
            let at = |x| paint::number(value, Point::new(x, center.y), size, paint.ink);
            frame.fill_text(match side {
                Side::Right => at(center.x + gap),
                Side::Left => paint::right_aligned(at(center.x - gap)),
            });
        }
    }
}

/// Si un punto está adentro de un polígono: lo está si, yendo hacia un costado, cruza su borde un número
/// impar de veces.
fn is_inside(shape: &[(f32, f32)], point: Point) -> bool {
    let next = shape.iter().cycle().skip(1);
    let crossings = shape.iter().zip(next).filter(|((x1, y1), (x2, y2))| {
        let crosses_height = (*y1 > point.y) != (*y2 > point.y);
        crosses_height && point.x < x1 + (x2 - x1) * (point.y - y1) / (y2 - y1)
    });
    crossings.count() % 2 == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_does_not_have_to_be_a_rectangle() {
        let rhombus = [(10.0, 0.0), (20.0, 10.0), (10.0, 20.0), (0.0, 10.0)];
        let is_inside = |x, y| is_inside(&rhombus, Point::new(x, y));
        assert!(is_inside(10.0, 10.0) && is_inside(3.0, 9.0));
        assert!(!is_inside(2.0, 2.0) && !is_inside(25.0, 10.0));
    }
}
