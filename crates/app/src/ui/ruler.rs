//! Las temperaturas sobre una regla que va siempre de 20 a 100 °C: así se comparan a simple vista.

use super::balloon::{Balloon, Heat, RADIUS};
use super::paint::{self, Paint, crisp, hatching, line, solid};
use super::spread::spread;
use crate::format::Units;
use crate::heat;
use cosmic::iced::mouse::Cursor;
use cosmic::iced::{Length, Point, Rectangle, Size};
use cosmic::widget::canvas::{self, Frame, Geometry, Path};
use cosmic::{Element, Renderer, Theme};
use cpuw_sensors::Track;

const FROM: f64 = 20.0;
const TO: f64 = 100.0;
/// Las que llevan número.
const NUMBERS: [f64; 5] = [20.0, 40.0, 60.0, 80.0, 100.0];
/// El lugar que queda libre a cada lado: para un punto entero, y para lo que pasa del límite.
const MARGIN: f32 = 12.0;
/// El radio de un punto y el grosor de una barra de colores.
const DOT: f32 = 6.0;
const BAR: f32 = 8.0;
/// Lo que ocupa una letra de los números.
const LETTER: f32 = 7.3;

/// La escala de colores con sus números. Puede llevar globos, cada uno a la altura de sus grados.
pub struct Scale {
    pub balloons: Vec<Balloon>,
    pub units: Units,
}

/// Entre qué temperaturas estuvo un sensor, su promedio, la de ahora y cuánto le falta para su límite.
pub struct Ruler<'a> {
    pub track: &'a Track,
    pub limit: Option<f64>,
    pub units: Units,
}

impl<'a> Ruler<'a> {
    const HEIGHT: f32 = 48.0;

    pub fn view<Message: 'a>(self) -> Element<'a, Message> {
        cosmic::widget::canvas(self)
            .width(Length::Fill)
            .height(Self::HEIGHT)
            .into()
    }
}

impl Scale {
    /// Lo que ocupan los globos, con sus líneas.
    const BALLOONS: f32 = 42.0;

    /// La escala sola: para abajo o para arriba de una o más reglas.
    pub fn plain(units: Units) -> Self {
        Self {
            balloons: Vec::new(),
            units,
        }
    }

    pub fn view<'a, Message: 'a>(self) -> Element<'a, Message> {
        // La barra, sus rayitas y los números.
        let height = 34.0 + self.top();
        cosmic::widget::canvas(self)
            .width(Length::Fill)
            .height(height)
            .into()
    }

    /// Dónde empieza la barra de colores.
    fn top(&self) -> f32 {
        if self.balloons.is_empty() {
            2.0
        } else {
            Self::BALLOONS
        }
    }

    /// Cada globo sobre su temperatura. Los que quedarían encimados se corren, y una línea los une.
    fn draw_balloons(&self, frame: &mut Frame, paint: Paint) {
        const GAP: f32 = 2.0 * RADIUS + 3.0;
        let width = frame.width();
        let places = self.balloons.iter().filter_map(|balloon| {
            let Heat::Celsius(celsius) = balloon.heat else {
                return None;
            };
            Some((balloon, celsius))
        });
        let mut places: Vec<(&Balloon, f64)> = places.collect();
        if places.len() as f32 * GAP > width {
            // No entran todos: queda uno por parte, el de su temperatura principal.
            places.dedup_by_key(|(balloon, _)| balloon.number);
        }
        let wanted: Vec<f32> = places.iter().map(|(_, c)| x(*c, width)).collect();
        for ((balloon, celsius), place) in places.iter().zip(spread(&wanted, GAP, width)) {
            let center = Point::new(place, RADIUS + 5.0);
            let foot = x(*celsius, width);
            let leader = Path::new(|path| {
                path.move_to(center);
                path.line_to(Point::new(place, center.y + RADIUS + 5.0));
                path.line_to(Point::new(foot, self.top() - 5.0));
                path.line_to(Point::new(foot, self.top() + BAR));
            });
            let ink = if balloon.is_pointed { 1.0 } else { 0.75 };
            frame.stroke(&leader, solid(paint.gray(ink), 1.0));
            Balloon::draw(**balloon, frame, center, RADIUS, paint);
        }
    }
}

/// Dónde va una temperatura en una regla de este ancho.
fn x(celsius: f64, width: f32) -> f32 {
    let level = ((celsius - FROM) / (TO - FROM)).clamp(0.0, 1.0);
    MARGIN + level as f32 * (width - 2.0 * MARGIN)
}

/// Un punto con el color de su temperatura y borde de tinta.
fn draw_dot(frame: &mut Frame, celsius: f64, y: f32, paint: Paint) {
    let center = Point::new(x(celsius, frame.width()), y);
    frame.fill(&Path::circle(center, DOT + 1.5), paint.paper);
    frame.fill(&Path::circle(center, DOT), heat::color(celsius));
    frame.stroke(&Path::circle(center, DOT), solid(paint.ink, 1.5));
}

/// Una barra con los colores de la escala. `top` es su borde de arriba.
fn draw_bar(frame: &mut Frame, from: f64, to: f64, top: f32) {
    let width = frame.width();
    let (from, to) = (x(from, width), x(to, width));
    // Aunque el mínimo y el máximo sean iguales, se tiene que ver algo.
    let length = (to - from).max(BAR);
    let corner = Point::new((from + to - length) / 2.0, top);
    let bar = Path::rectangle(corner, Size::new(length, BAR));
    let (start, end) = (x(FROM, width), x(TO, width));
    let (start, end) = (Point::new(start, 0.0), Point::new(end, 0.0));
    let style = paint::heat_scale(start, end, (FROM, TO));
    let fill = canvas::Fill::default();
    frame.fill(&bar, canvas::Fill { style, ..fill });
}

/// Una cota: una línea con una flecha en cada punta y, en el medio, cuánto mide. Si no entra, nada.
fn draw_dimension(frame: &mut Frame, from: f32, to: f32, y: f32, size: String, paint: Paint) {
    const ARROW: f32 = 6.0;
    let half = size.chars().count() as f32 * LETTER / 2.0 + 5.0;
    let middle = (from + to) / 2.0;
    if to - from < 2.0 * (half + ARROW + 3.0) {
        return;
    }
    let thin = solid(paint.trace(0.7), 1.0);
    frame.stroke(&line((from, y), (middle - half, y)), thin);
    frame.stroke(&line((middle + half, y), (to, y)), thin);
    for (tip, back) in [(from, ARROW), (to, -ARROW)] {
        let arrow = Path::new(|path| {
            path.move_to(Point::new(tip, y));
            path.line_to(Point::new(tip + back, y - 2.5));
            path.line_to(Point::new(tip + back, y + 2.5));
            path.close();
        });
        frame.fill(&arrow, paint.trace(0.8));
    }
    let size = paint::small_number(size, Point::new(middle, y), paint.gray(0.95));
    frame.fill_text(paint::centered(size));
}

impl<Message> canvas::Program<Message, Theme, Renderer> for Scale {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let paint = Paint::of(theme);
        let mut frame = paint::frame(renderer, bounds);
        let width = bounds.width;
        let top = self.top();
        let bottom = top + BAR;
        draw_bar(&mut frame, FROM, TO, top);
        for ten in 2..=10 {
            let x = crisp(x(f64::from(ten) * 10.0, width));
            let length = if ten % 2 == 0 { 6.0 } else { 3.0 };
            let tick = line((x, bottom), (x, bottom + length));
            frame.stroke(&tick, solid(paint.trace(0.6), 1.0));
        }
        for celsius in NUMBERS {
            let number = self.units.temperature(celsius);
            // Los de las puntas se corren un poco, para no salirse.
            let half = number.chars().count() as f32 * LETTER / 2.0;
            let x = x(celsius, width).max(half).min(width - half);
            let position = Point::new(x, bottom + 15.0);
            let number = paint::small_number(number, position, paint.muted());
            frame.fill_text(paint::centered(number));
        }
        self.draw_balloons(&mut frame, paint);
        vec![frame.into_geometry()]
    }
}

impl<Message> canvas::Program<Message, Theme, Renderer> for Ruler<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        const Y: f32 = 17.0;
        /// La mitad de lo que mide el límite a lo alto.
        const HALF_WALL: f32 = 11.0;
        let paint = Paint::of(theme);
        let mut frame = paint::frame(renderer, bounds);
        let width = bounds.width;
        for celsius in NUMBERS {
            let x = crisp(x(celsius, width));
            let line = line((x, 0.0), (x, bounds.height));
            frame.stroke(&line, solid(paint.trace(0.13), 1.0));
        }
        let axis = line((x(FROM, width), crisp(Y)), (x(TO, width), crisp(Y)));
        frame.stroke(&axis, solid(paint.trace(0.45), 1.0));
        draw_bar(&mut frame, self.track.min, self.track.max, Y - BAR / 2.0);
        let average = x(self.track.average(), width);
        let average = line((average, Y - 8.0), (average, Y + 8.0));
        frame.stroke(&average, solid(paint.ink, 2.0));
        if let Some(limit) = self.limit {
            // El límite es una pared: lo que pasa de ahí va rayado.
            let wall = x(limit, width);
            let beyond = Rectangle::new(
                Point::new(wall, Y - HALF_WALL),
                Size::new(width - wall, 2.0 * HALF_WALL),
            );
            frame.stroke(&hatching(beyond), solid(paint.trace(0.4), 1.0));
            let wall_line = line((wall, Y - HALF_WALL), (wall, Y + HALF_WALL));
            frame.stroke(&wall_line, solid(paint.ink, 2.0));
            if let Some(now) = self.track.now {
                let y = crisp(bounds.height - 9.0);
                let size = self.units.difference(now, limit);
                draw_dimension(&mut frame, x(now, width), wall, y, size, paint);
            }
        }
        if let Some(now) = self.track.now {
            draw_dot(&mut frame, now, Y, paint);
        }
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ruler_is_the_same_for_every_sensor() {
        let width = 2.0 * MARGIN + 80.0;
        assert_eq!(x(20.0, width), MARGIN);
        assert_eq!(x(60.0, width), MARGIN + 40.0);
        assert_eq!(x(100.0, width), MARGIN + 80.0);
    }

    #[test]
    fn what_is_out_of_the_ruler_stays_at_its_ends() {
        assert_eq!(x(5.0, 200.0), MARGIN);
        assert_eq!(x(110.0, 200.0), 200.0 - MARGIN);
    }
}
