//! Un dibujo hecho con varios SVG, uno encima del otro, con textos y con globos que señalan sus partes.
//!
//! No sabe qué está dibujando: recibe las piezas y dónde va cada una. Todas las medidas están en las
//! unidades del dibujo, que después se estira al ancho que haya.
//!
//! iced pone siempre los trazos detrás de las imágenes. Por eso los globos y sus líneas van en una capa
//! aparte, adelante de la de los SVG.

mod callout;
mod label;
mod picture;
mod tint;

pub use callout::{Callout, Side};
pub use label::Label;

use super::balloon::Heat;
use super::paint::Paint;
use cosmic::iced::mouse::{self, Cursor};
use cosmic::iced::{Event, Point, Rectangle, Size};
use cosmic::widget::canvas::{self, Frame, Geometry};
use cosmic::{Element, Renderer, Theme};
use picture::{Picture, Pictures};

/// El contenido de un archivo de `res/drawings`: `svg!("tower/cpu")`.
macro_rules! svg {
    ($name:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/res/drawings/",
            $name,
            ".svg"
        ))
    };
}
pub(crate) use svg;

/// Izquierda, arriba, ancho y alto.
pub type Area = [f32; 4];

/// Más chico que esto, un texto no se lee.
const SMALLEST_TEXT: f32 = 11.0;

pub struct Drawing<Message> {
    size: Size,
    pictures: Vec<Picture>,
    labels: Vec<Label>,
    callouts: Vec<Callout<Message>>,
}

/// Lo que va adelante de los SVG.
struct Marks<Message> {
    size: Size,
    labels: Vec<Label>,
    callouts: Vec<Callout<Message>>,
}

impl<Message: Clone + 'static> Drawing<Message> {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            size: Size::new(width, height),
            pictures: Vec::new(),
            labels: Vec::new(),
            callouts: Vec::new(),
        }
    }

    /// Agrega un SVG de `res/drawings`, adelante de los anteriores.
    pub fn picture(mut self, svg: &'static str, area: Area, heat: Heat) -> Self {
        self.pictures.push(Picture { svg, area, heat });
        self
    }

    pub fn label(mut self, label: Label) -> Self {
        self.labels.push(label);
        self
    }

    pub fn callout(mut self, callout: Callout<Message>) -> Self {
        self.callouts.push(callout);
        self
    }

    /// El dibujo entero, del ancho pedido.
    pub fn view<'a>(self, width: f32) -> Element<'a, Message> {
        let size = self.size;
        let height = width * size.height / size.width;
        let pictures = Pictures {
            size,
            pictures: self.pictures,
        };
        let marks = Marks {
            size,
            labels: self.labels,
            callouts: self.callouts,
        };
        cosmic::iced::widget::stack![
            cosmic::widget::canvas(pictures).width(width).height(height),
            cosmic::widget::canvas(marks).width(width).height(height),
        ]
        .into()
    }
}

impl<Message> Marks<Message> {
    /// La parte que está debajo del puntero. La última que se agregó es la de más arriba.
    fn callout_at(&self, bounds: Rectangle, cursor: Cursor) -> Option<usize> {
        let point = cursor.position_in(bounds)?;
        let scale = self.size.width / bounds.width;
        let point = Point::new(point.x * scale, point.y * scale);
        self.callouts
            .iter()
            .rposition(|callout| callout.contains(point))
    }
}

impl<Message: Clone + 'static> canvas::Program<Message, Theme, Renderer> for Marks<Message> {
    /// La parte en la que está el puntero.
    type State = Option<usize>;

    fn update(
        &self,
        current: &mut Option<usize>,
        event: &Event,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> Option<canvas::Action<Message>> {
        let Event::Mouse(event) = event else {
            return None;
        };
        let part = self.callout_at(bounds, cursor);
        if let mouse::Event::ButtonPressed(mouse::Button::Left) = event {
            let [_, _, press] = &self.callouts[part?].messages;
            return Some(canvas::Action::publish(press.clone()).and_capture());
        }
        // Una parte puede dejar de estar señalada con el puntero encima: ahí se vuelve a avisar.
        let is_marked = part.is_none_or(|part| self.callouts[part].balloon.is_pointed);
        if part == *current && is_marked {
            return None;
        }
        let left = std::mem::replace(current, part);
        let message = match (part, left) {
            (Some(part), _) => &self.callouts[part].messages[0],
            // Una parte puede desaparecer mientras el puntero está encima.
            (None, left) => &self.callouts.get(left?)?.messages[1],
        };
        Some(canvas::Action::publish(message.clone()))
    }

    fn draw(
        &self,
        _current: &Option<usize>,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let paint = Paint::of(theme);
        let scale = bounds.width / self.size.width;
        let mut frame = Frame::new(renderer, bounds.size());
        frame.scale(scale);
        // Primero todas las líneas: así ninguna pasa por arriba de un globo.
        for callout in &self.callouts {
            callout.draw_leaders(&mut frame, paint);
        }
        for callout in &self.callouts {
            callout.draw_balloon(&mut frame, SMALLEST_TEXT / scale, paint);
        }
        for label in &self.labels {
            label.draw(&mut frame, SMALLEST_TEXT / scale, paint);
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _current: &Option<usize>,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> mouse::Interaction {
        match self.callout_at(bounds, cursor) {
            Some(_) => mouse::Interaction::Pointer,
            None => mouse::Interaction::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::balloon::Balloon;

    const BOUNDS: Rectangle = Rectangle {
        x: 10.0,
        y: 10.0,
        width: 200.0,
        height: 100.0,
    };

    /// Una parte cuadrada, con su globo lejos.
    fn callout([x, y, width, height]: Area) -> Callout<&'static str> {
        let (right, bottom) = (x + width, y + height);
        Callout {
            balloon: Balloon {
                number: 1,
                heat: Heat::Unknown,
                is_pointed: false,
            },
            center: (-50.0, -50.0),
            targets: Vec::new(),
            value: None,
            shapes: vec![vec![(x, y), (right, y), (right, bottom), (x, bottom)]],
            messages: ["entra", "sale", "toca"],
        }
    }

    fn part_at(x: f32, y: f32) -> Option<usize> {
        let marks = Marks {
            size: Size::new(100.0, 50.0),
            labels: Vec::new(),
            callouts: vec![
                callout([0.0, 0.0, 50.0, 50.0]),
                callout([40.0, 0.0, 20.0, 20.0]),
            ],
        };
        marks.callout_at(BOUNDS, Cursor::Available(Point::new(x, y)))
    }

    #[test]
    fn the_pointer_is_measured_in_the_units_of_the_drawing() {
        // El dibujo de 100 × 50 está estirado al doble y empieza en (10, 10).
        assert_eq!(part_at(30.0, 100.0), Some(0));
        assert_eq!(part_at(125.0, 40.0), Some(1));
        assert_eq!(part_at(150.0, 90.0), None);
        assert_eq!(part_at(5.0, 5.0), None);
    }

    #[test]
    fn where_two_parts_meet_the_top_one_wins() {
        assert_eq!(part_at(95.0, 20.0), Some(1));
    }
}
