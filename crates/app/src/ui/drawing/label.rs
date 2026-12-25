//! Los textos de un dibujo: qué es una parte y cuánto mide.

use crate::ui::paint::{self, Paint};
use cosmic::iced::{Point, Vector};
use cosmic::widget::canvas::Frame;

const NAME_SIZE: f32 = 14.0;
const VALUE_SIZE: f32 = 19.0;
/// Entre el medio del nombre y el del valor.
const LINE_HEIGHT: f32 = 19.0;

/// Un nombre, en gris, y abajo su valor.
pub struct Label {
    pub name: String,
    pub value: String,
    /// El medio del borde izquierdo del nombre.
    pub position: (f32, f32),
}

impl Label {
    /// `smallest` es el tamaño del texto más chico que se lee.
    pub fn draw(&self, frame: &mut Frame, smallest: f32, paint: Paint) {
        let name = Point::from(self.position);
        // En un dibujo chico los textos no se achican tanto como él: la distancia entre ellos tampoco.
        let value = name + Vector::new(0.0, LINE_HEIGHT.max(smallest));
        let name_size = NAME_SIZE.max(smallest);
        let value_size = VALUE_SIZE.max(smallest);
        frame.fill_text(paint::text(&self.name, name, name_size, paint.muted()));
        frame.fill_text(paint::number(&self.value, value, value_size, paint.ink));
    }
}
