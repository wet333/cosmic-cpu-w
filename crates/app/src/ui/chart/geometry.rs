//! Dónde va cada cosa en un gráfico. Son cuentas, sin nada de la ventana.

use cosmic::iced::{Point, Size};
use cpuw_sensors::Track;

/// Lo que se ve: el ancho y el alto del gráfico, y los valores de su borde de abajo y de arriba.
#[derive(Clone, Copy)]
pub struct Plot {
    pub size: Size,
    pub bottom: f64,
    pub top: f64,
}

impl Plot {
    /// A qué altura va un valor. Queda un píxel libre arriba y abajo para que la línea no se corte.
    pub fn y(&self, value: f64) -> f32 {
        let level = (value - self.bottom) / (self.top - self.bottom);
        1.0 + (1.0 - level.clamp(0.0, 1.0) as f32) * (self.size.height - 2.0)
    }

    /// Dónde va cada valor. El último siempre toca el borde derecho. Los que faltan dejan su lugar.
    pub fn points(&self, values: &[Option<f64>]) -> Vec<Option<Point>> {
        let step = self.size.width / (Track::HISTORY - 1) as f32;
        let newest = values.len().saturating_sub(1);
        let point = |(i, value): (usize, &Option<f64>)| {
            let x = self.size.width - (newest - i) as f32 * step;
            value.map(|value| Point::new(x, self.y(value)))
        };
        values.iter().enumerate().map(point).collect()
    }
}

/// De los lugares en los que hay un punto, el más cercano a `x`.
pub fn nearest<'a>(points: impl Iterator<Item = &'a Point>, x: f32) -> Option<f32> {
    let distance = |place: &f32| (place - x).abs();
    points
        .map(|point| point.x)
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PERCENT: Plot = Plot {
        size: Size::new(590.0, 102.0),
        bottom: 0.0,
        top: 100.0,
    };

    #[test]
    fn the_newest_value_touches_the_right_edge() {
        let points = PERCENT.points(&[Some(0.0), Some(50.0), Some(100.0)]);
        assert_eq!(points[2], Some(Point::new(590.0, 1.0)));
        assert_eq!(points[1], Some(Point::new(580.0, 51.0)));
        assert_eq!(points[0], Some(Point::new(570.0, 101.0)));
    }

    #[test]
    fn a_missing_reading_keeps_its_place() {
        let points = PERCENT.points(&[Some(0.0), None, Some(100.0)]);
        assert_eq!(points[0], Some(Point::new(570.0, 101.0)));
        assert_eq!(points[1], None);
        // Señalado, vale el que esté más cerca.
        let nearest = |x| nearest(points.iter().flatten(), x);
        assert_eq!(nearest(581.0), Some(590.0));
        assert_eq!(nearest(575.0), Some(570.0));
    }

    #[test]
    fn the_bottom_does_not_have_to_be_zero() {
        let celsius = Plot {
            bottom: 20.0,
            ..PERCENT
        };
        assert_eq!(celsius.y(20.0), 101.0);
        assert_eq!(celsius.y(60.0), 51.0);
    }

    #[test]
    fn a_chart_without_values_is_empty() {
        assert!(PERCENT.points(&[]).is_empty());
        assert_eq!(nearest([].iter(), 10.0), None);
    }

    #[test]
    fn values_out_of_range_stay_inside() {
        assert_eq!(PERCENT.y(-5.0), 101.0);
        assert_eq!(PERCENT.y(130.0), 1.0);
    }
}
