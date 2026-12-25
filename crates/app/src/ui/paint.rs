//! Los colores, los trazos y los textos de lo que se dibuja a mano, en vez de armarlo con widgets.
//!
//! La app parece un plano de ingeniería, pero con los colores del tema: el papel es el fondo de la
//! ventana y la tinta es el color del texto. La tinta dibuja, y el color solo rellena lo que tiene una
//! temperatura.

use crate::heat::{self, mix};
use cosmic::iced::alignment::Vertical;
use cosmic::iced::core::text::Alignment;
use cosmic::iced::font::Weight;
use cosmic::iced::{Color, Font, Pixels, Point, Rectangle, Vector};
use cosmic::widget::canvas::{Frame, LineDash, Path, Stroke, Style, Text, gradient};
use cosmic::{Renderer, Theme, font};

/// Los dos colores del tema con los que se dibuja todo lo que no es una temperatura.
#[derive(Clone, Copy)]
pub struct Paint {
    /// El fondo de la ventana.
    pub paper: Color,
    /// El del texto.
    pub ink: Color,
}

impl Paint {
    pub fn of(theme: &Theme) -> Self {
        let cosmic = theme.cosmic();
        Self {
            paper: cosmic.bg_color().into(),
            ink: cosmic.on_bg_color().into(),
        }
    }

    /// Los del tema de ahora, para los textos que no reciben uno.
    pub fn now() -> Self {
        Self::of(&cosmic::theme::active())
    }

    /// Un gris que tapa lo que tiene atrás: con 0 es el papel, y con 1 la tinta.
    pub fn gray(self, amount: f32) -> Color {
        mix(self.paper, self.ink, amount)
    }

    /// Tinta transparente, para las líneas. En una ventana de vidrio el fondo no es el papel, y un gris
    /// podría quedar más oscuro que él.
    pub fn trace(self, amount: f32) -> Color {
        self.ink.scale_alpha(amount)
    }

    /// El de un texto que acompaña a otro más importante.
    pub fn muted(self) -> Color {
        self.gray(0.8)
    }
}

/// Dónde se dibuja, desde un píxel entero: un widget puede empezar en la mitad de uno.
pub fn frame(renderer: &Renderer, bounds: Rectangle) -> Frame {
    let mut frame = Frame::new(renderer, bounds.size());
    let start = Point::new(bounds.x.round(), bounds.y.round());
    frame.translate(start - bounds.position());
    frame
}

/// El medio de un píxel, para que una línea fina ocupe uno entero y no dos a medias.
pub fn crisp(place: f32) -> f32 {
    place.floor() + 0.5
}

/// Los colores de las temperaturas, desde la primera de `range` en `from` hasta la última en `to`.
pub fn heat_scale(from: Point, to: Point, range: (f64, f64)) -> Style {
    let (first, last) = range;
    let stops = heat::SCALE.into_iter();
    let colors = stops.fold(gradient::Linear::new(from, to), |all, (celsius, color)| {
        all.add_stop(((celsius - first) / (last - first)) as f32, color)
    });
    Style::Gradient(colors.into())
}

/// Un trazo entero.
pub fn solid(color: Color, width: f32) -> Stroke<'static> {
    Stroke::default().with_color(color).with_width(width)
}

/// Un trazo cortado: en un plano, lo que no se ve. Acá, lo que no se mide.
pub fn dashed(color: Color, width: f32) -> Stroke<'static> {
    Stroke {
        line_dash: LineDash {
            segments: &[4.0, 2.5],
            offset: 0,
        },
        ..solid(color, width)
    }
}

pub fn line(from: (f32, f32), to: (f32, f32)) -> Path {
    Path::line(from.into(), to.into())
}

/// Un rayado a 45 grados que no se sale de `area`. En un plano es un corte: acá, lo que ya es demasiado.
pub fn hatching(area: Rectangle) -> Path {
    const GAP: f32 = 5.0;
    let count = ((area.width + area.height) / GAP) as usize;
    Path::new(|path| {
        for i in 1..=count {
            // Dónde toca cada raya el borde de abajo: puede ser antes de que empiece el área.
            let foot = i as f32 * GAP - area.height;
            let (from, to) = (foot.max(0.0), (foot + area.height).min(area.width));
            if from < to {
                let at = |x: f32| {
                    let up = Vector::new(x, area.height - (x - foot));
                    area.position() + up
                };
                path.move_to(at(from));
                path.line_to(at(to));
            }
        }
    })
}

/// La letra de los números: todos ocupan lo mismo, así que no se mueven al cambiar.
pub fn number_font() -> Font {
    Font {
        weight: Weight::Bold,
        ..font::mono()
    }
}

/// Un texto con `position` en el medio de su altura. La fuente se pone a mano porque los dibujos no
/// usan la del tema.
pub fn text(content: impl Into<String>, position: Point, size: f32, color: Color) -> Text {
    Text {
        content: content.into(),
        position,
        color,
        size: Pixels(size),
        font: font::default(),
        align_y: Vertical::Center,
        ..Text::default()
    }
}

/// Un valor.
pub fn number(content: impl Into<String>, position: Point, size: f32, color: Color) -> Text {
    Text {
        font: number_font(),
        ..text(content, position, size, color)
    }
}

/// Un número de una escala: acompaña a un valor.
pub fn small_number(content: impl Into<String>, position: Point, color: Color) -> Text {
    Text {
        font: font::mono(),
        ..text(content, position, 12.0, color)
    }
}

pub fn centered(text: Text) -> Text {
    Text {
        align_x: Alignment::Center,
        ..text
    }
}

/// `position` queda en su borde derecho.
pub fn right_aligned(text: Text) -> Text {
    Text {
        align_x: Alignment::Right,
        ..text
    }
}
