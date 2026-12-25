//! Los globos: un número en un círculo, que es la misma parte en un dibujo, en una lista y en la escala.

use super::paint::{self, Paint, dashed, solid};
use crate::heat;
use cosmic::iced::mouse::Cursor;
use cosmic::iced::{Point, Rectangle};
use cosmic::widget::canvas::{self, Frame, Geometry, Path};
use cosmic::{Element, Renderer, Theme};

/// Lo que ocupa en una lista, con el lugar del aro que lleva si está señalado.
const SIDE: f32 = 30.0;
/// Es el mismo en una lista y en la escala.
pub const RADIUS: f32 = 10.5;

/// Qué se sabe de la temperatura de algo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heat {
    /// No es algo que se mida: la caja, una ranura.
    Never,
    /// No se puede leer. Va con líneas cortadas.
    Unknown,
    Celsius(f64),
}

impl From<Option<f64>> for Heat {
    fn from(celsius: Option<f64>) -> Self {
        celsius.map_or(Self::Unknown, Self::Celsius)
    }
}

#[derive(Clone, Copy)]
pub struct Balloon {
    pub number: usize,
    pub heat: Heat,
    pub is_pointed: bool,
}

impl Balloon {
    pub fn view<'a, Message: 'a>(self) -> Element<'a, Message> {
        cosmic::widget::canvas(self).width(SIDE).height(SIDE).into()
    }

    pub fn draw(self, frame: &mut Frame, center: Point, radius: f32, paint: Paint) {
        let circle = Path::circle(center, radius);
        let (fill, ink, stroke) = match self.heat {
            Heat::Never => (paint.paper, paint.ink, solid(paint.ink, 1.5)),
            Heat::Unknown => (paint.paper, paint.ink, dashed(paint.gray(0.8), 1.2)),
            Heat::Celsius(celsius) => (heat::color(celsius), heat::INK, solid(paint.ink, 1.5)),
        };
        if self.is_pointed {
            let ring = Path::circle(center, radius + 3.5);
            frame.stroke(&ring, solid(paint.ink, 1.5));
        }
        frame.fill(&circle, fill);
        frame.stroke(&circle, stroke);
        let number = self.number.to_string();
        // Con dos cifras hay que achicarlas para que entren.
        let size = radius * if number.len() > 1 { 1.1 } else { 1.3 };
        frame.fill_text(paint::centered(paint::number(number, center, size, ink)));
    }
}

impl<Message> canvas::Program<Message, Theme, Renderer> for Balloon {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let center = frame.center();
        Balloon::draw(*self, &mut frame, center, RADIUS, Paint::of(theme));
        vec![frame.into_geometry()]
    }
}
