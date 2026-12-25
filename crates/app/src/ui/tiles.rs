//! Un tablero de casilleros parecidos, separados por una línea. Con pocos, cada uno dice su nombre, su
//! valor y el porcentaje de cada barra. Con muchos, se va quedando solo con las barras.

use super::meters::draw_bar;
use super::paint::{self, Paint, line, solid};
use cosmic::iced::mouse::Cursor;
use cosmic::iced::{Point, Rectangle, Size};
use cosmic::widget::canvas::{self, Frame, Geometry};
use cosmic::{Element, Renderer, Theme};

const PADDING: f32 = 8.0;
const BAR_HEIGHT: f32 = 6.0;
const PERCENT_WIDTH: f32 = 40.0;
/// Con menos ancho que esto, las barras van sin su porcentaje.
const PERCENTS_FIT: f32 = 64.0;

pub struct Tile {
    /// `Núcleo 3`
    pub name: String,
    /// Lo que se escribe si el nombre no entra: `3`.
    pub short_name: String,
    /// `4417 MHz`
    pub value: String,
    /// Lo que se escribe si el valor no entra: `4417`.
    pub short_value: String,
    /// Cada nivel es una barra, de 0 a 100.
    pub levels: Vec<Option<f64>>,
}

struct Tiles(Vec<Tile>);

pub fn tiles<'a, Message: 'a>(tiles: Vec<Tile>, side: f32) -> Element<'a, Message> {
    cosmic::widget::canvas(Tiles(tiles))
        .width(side)
        .height(side)
        .into()
}

/// El tamaño de la letra del nombre y el del valor.
const NAME_SIZE: f32 = 12.0;
const VALUE_SIZE: f32 = 13.0;

/// Cuántas columnas hacen falta para que el tablero quede parejo y, si se puede, sin lugares vacíos.
fn columns(count: usize) -> usize {
    let root = (count as f32).sqrt();
    let square = root.ceil().max(1.0) as usize;
    let widest = (root * 1.45) as usize;
    (square..=widest)
        .find(|columns| count.is_multiple_of(*columns))
        .unwrap_or(square)
}

/// El texto largo si entra en ese ancho, o si no el corto. `None` si no entra ninguno.
fn fitting<'a>(long: &'a str, short: &'a str, size: f32, width: f32) -> Option<&'a str> {
    // Es una cuenta aproximada: una letra es algo más de la mitad de ancha que de alta.
    let fits = |text: &&str| text.chars().count() as f32 * size * 0.6 <= width;
    [long, short].into_iter().find(fits)
}

impl<Message> canvas::Program<Message, Theme, Renderer> for Tiles {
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
        let columns = columns(self.0.len());
        let rows = self.0.len().div_ceil(columns).max(1);
        let cell = Size::new(bounds.width / columns as f32, bounds.height / rows as f32);
        // Los textos dejan lugar para el casillero que tenga más barras: así todos dicen lo mismo.
        let bars = self.0.iter().map(|tile| tile.levels.len()).max();
        let bars = bars.unwrap_or(0);
        for (i, tile) in self.0.iter().enumerate() {
            let corner = Point::new(
                (i % columns) as f32 * cell.width,
                (i / columns) as f32 * cell.height,
            );
            tile.draw(&mut frame, Rectangle::new(corner, cell), bars, paint);
        }
        // Las líneas entre un casillero y otro.
        let wall = solid(paint.trace(0.5), 1.0);
        for i in 1..columns {
            let x = paint::crisp(i as f32 * cell.width);
            frame.stroke(&line((x, 0.0), (x, bounds.height)), wall);
        }
        for i in 1..rows {
            let y = paint::crisp(i as f32 * cell.height);
            frame.stroke(&line((0.0, y), (bounds.width, y)), wall);
        }
        vec![frame.into_geometry()]
    }
}

impl Tile {
    /// `bars` es para cuántas barras hay que dejar lugar.
    fn draw(&self, frame: &mut Frame, area: Rectangle, bars: usize, paint: Paint) {
        let padding = PADDING.min(area.width * 0.12);
        let inner = area.shrink(padding);
        self.draw_bars(frame, inner, paint);
        let room = inner.height - bars as f32 * line_height(inner.width);
        let name = fitting(&self.name, &self.short_name, NAME_SIZE, inner.width);
        if let Some(name) = name.filter(|_| room >= 14.0) {
            let place = Point::new(inner.x, inner.y + 7.0);
            frame.fill_text(paint::text(name, place, NAME_SIZE, paint.muted()));
        }
        let value = fitting(&self.value, &self.short_value, VALUE_SIZE, inner.width);
        if let Some(value) = value.filter(|_| room >= 28.0) {
            let place = Point::new(inner.x, inner.y + 22.0);
            frame.fill_text(paint::number(value, place, VALUE_SIZE, paint.ink));
        }
    }

    /// Las barras van abajo de todo.
    fn draw_bars(&self, frame: &mut Frame, inner: Rectangle, paint: Paint) {
        let has_percents = inner.width >= PERCENTS_FIT;
        let height = line_height(inner.width);
        let first = inner.y + inner.height - height * self.levels.len() as f32;
        for (i, level) in self.levels.iter().enumerate() {
            let middle = first + (i as f32 + 0.5) * height;
            let width = if has_percents {
                inner.width - PERCENT_WIDTH
            } else {
                inner.width
            };
            let bar = Rectangle::new(
                Point::new(inner.x, middle - BAR_HEIGHT / 2.0),
                Size::new(width, BAR_HEIGHT),
            );
            draw_bar(frame, bar, *level, paint);
            if let Some(level) = level.filter(|_| has_percents) {
                let right = Point::new(inner.x + inner.width, middle);
                let percent = crate::format::percent(level);
                let text = paint::small_number(percent, right, paint.muted());
                frame.fill_text(paint::right_aligned(text));
            }
        }
    }
}

/// Lo que ocupa una barra a lo alto, según el ancho que tenga.
fn line_height(width: f32) -> f32 {
    if width >= PERCENTS_FIT {
        14.0
    } else {
        BAR_HEIGHT + 3.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_board_is_even_and_has_no_holes_if_possible() {
        let expected = [
            (1, 1),
            (2, 2),
            (4, 2),
            (6, 3),
            (8, 4),
            (12, 4),
            (16, 4),
            (24, 6),
        ];
        for (count, expected) in expected {
            assert_eq!(columns(count), expected, "{count} casilleros");
        }
        // Con 10 y con 14 quedan dos lugares vacíos, pero los casilleros no son tan finitos.
        assert_eq!((columns(10), columns(14)), (4, 4));
    }

    #[test]
    fn a_processor_without_cores_does_not_fail() {
        assert_eq!(columns(0), 1);
    }

    #[test]
    fn what_does_not_fit_is_written_shorter() {
        let name = |width| fitting("Núcleo 3", "3", 12.0, width);
        assert_eq!(name(60.0), Some("Núcleo 3"));
        assert_eq!(name(30.0), Some("3"));
        assert_eq!(name(4.0), None);
    }
}
