//! Los SVG de un dibujo, pintados con los colores del tema.

use super::Area;
use super::tint::Tint;
use crate::ui::balloon::Heat;
use crate::ui::paint::Paint;
use cosmic::iced::mouse::Cursor;
use cosmic::iced::widget::svg::Handle;
use cosmic::iced::{Point, Rectangle, Size};
use cosmic::widget::canvas::{self, Frame, Geometry};
use cosmic::{Renderer, Theme};

/// Un SVG de `res/drawings`.
pub struct Picture {
    pub svg: &'static str,
    pub area: Area,
    pub heat: Heat,
}

pub struct Pictures {
    pub size: Size,
    pub pictures: Vec<Picture>,
}

impl<Message> canvas::Program<Message, Theme, Renderer> for Pictures {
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
        let mut frame = Frame::new(renderer, bounds.size());
        frame.scale(bounds.width / self.size.width);
        for picture in &self.pictures {
            let [x, y, width, height] = picture.area;
            let area = Rectangle::new(Point::new(x, y), Size::new(width, height));
            let svg = Tint::new(picture.heat, paint).apply(picture.svg);
            frame.draw_svg(area, &Handle::from_memory(svg.into_bytes()));
        }
        vec![frame.into_geometry()]
    }
}
