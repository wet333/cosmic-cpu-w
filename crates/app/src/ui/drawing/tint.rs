//! Pinta un SVG de `res/drawings` con los colores del tema y el de una temperatura.
//!
//! Esos archivos usan solo tres colores, y sus mezclas: el negro es el fondo, el blanco es el texto y el
//! rojo es la temperatura. Un `#8c0d0d`, por ejemplo, es mitad temperatura, un poco de texto y lo demás
//! fondo. Así el mismo archivo sirve para los dos temas y para cualquier temperatura.
//!
//! El contorno de lo que se mide está dibujado con líneas cortadas ([`DASH`]), como lo que no se ve en un
//! plano. Con una temperatura pasa a ser entero.

use crate::heat;
use crate::ui::balloon::Heat;
use crate::ui::paint::Paint;
use cosmic::iced::Color;

/// Lo que se le saca al contorno de una parte que se mide.
const DASH: &str = " stroke-dasharray=\"5 3\"";

pub struct Tint {
    paper: Color,
    ink: Color,
    heat: Color,
    is_dashed: bool,
}

impl Tint {
    pub fn new(heat: Heat, paint: Paint) -> Self {
        let is_dashed = heat == Heat::Unknown;
        Self {
            paper: paint.paper,
            ink: paint.gray(if is_dashed { 0.7 } else { 1.0 }),
            heat: match heat {
                // Sin decimales: así el dibujo solo se vuelve a armar cuando la temperatura cambia de verdad.
                Heat::Celsius(celsius) => heat::color(celsius.round()),
                Heat::Never | Heat::Unknown => paint.gray(0.15),
            },
            is_dashed,
        }
    }

    pub fn apply(&self, svg: &str) -> String {
        if self.is_dashed {
            self.paint(svg)
        } else {
            self.paint(&svg.replace(DASH, ""))
        }
    }

    fn paint(&self, svg: &str) -> String {
        let mut pieces = svg.split('#');
        let mut painted = pieces.next().unwrap_or_default().to_string();
        for piece in pieces {
            painted.push('#');
            match piece.split_at_checked(6) {
                Some((code, rest)) if let Some(color) = self.color(code) => {
                    painted.push_str(&color);
                    painted.push_str(rest);
                }
                _ => painted.push_str(piece),
            }
        }
        painted
    }

    /// `None` si no es un color, como el `#` de un comentario.
    fn color(&self, code: &str) -> Option<String> {
        let red = u8::from_str_radix(code.get(0..2)?, 16).ok()?;
        let green = u8::from_str_radix(code.get(2..4)?, 16).ok()?;
        u8::from_str_radix(code.get(4..6)?, 16).ok()?;
        let ink = f32::from(green) / 255.0;
        let paper = 1.0 - f32::from(red) / 255.0;
        let heat = 1.0 - paper - ink;
        let mix = |channel: fn(&Color) -> f32| {
            let value = channel(&self.paper) * paper
                + channel(&self.ink) * ink
                + channel(&self.heat) * heat;
            (value * 255.0).round().clamp(0.0, 255.0) as u8
        };
        let (r, g, b) = (mix(|c| c.r), mix(|c| c.g), mix(|c| c.b));
        Some(format!("{r:02x}{g:02x}{b:02x}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const TINT: Tint = Tint {
        paper: Color::from_rgb8(0x10, 0x20, 0x30),
        ink: Color::from_rgb8(0xf0, 0xe0, 0xd0),
        heat: Color::from_rgb8(0x45, 0xba, 0x9a),
        is_dashed: false,
    };

    #[test]
    fn the_three_pure_colors_are_replaced() {
        let svg = r##"<path fill="#000000" stroke="#ffffff"/><path fill="#ff0000"/>"##;
        let painted = TINT.apply(svg);
        assert_eq!(
            painted,
            r##"<path fill="#102030" stroke="#f0e0d0"/><path fill="#45ba9a"/>"##
        );
    }

    #[test]
    fn a_gray_is_half_paper_and_half_ink() {
        // La mitad entre 0x10 y 0xf0, entre 0x20 y 0xe0, y entre 0x30 y 0xd0.
        assert_eq!(TINT.apply("#808080"), "#808080");
        assert_eq!(TINT.apply("#404040"), "#485058");
    }

    #[test]
    fn only_what_is_not_measured_has_a_dashed_outline() {
        let svg = format!("<path{DASH}/><path stroke-dasharray=\"10 3 2 3\"/>");
        let paint = Paint {
            paper: Color::BLACK,
            ink: Color::WHITE,
        };
        let dashes = |heat| Tint::new(heat, paint).apply(&svg).matches("dash").count();
        assert_eq!(dashes(Heat::Unknown), 2);
        // Los ejes siempre quedan cortados.
        assert_eq!(dashes(Heat::Celsius(50.0)), 1);
    }

    /// Con otro color, una parte quedaría pintada de algo que no es ni el tema ni su temperatura.
    #[test]
    fn every_drawing_uses_only_the_three_colors() {
        let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("res/drawings")];
        let mut count = 0;
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                let svg = std::fs::read_to_string(&path).unwrap();
                // `url(#…)` nombra otra parte del archivo: no es un color.
                let svg = svg.replace("url(#", "url(");
                for code in svg.split('#').skip(1) {
                    let part = |range| u8::from_str_radix(&code[range], 16).unwrap();
                    let (r, g, b) = (part(0..2), part(2..4), part(4..6));
                    assert!(g == b && r >= g, "{}: #{}", path.display(), &code[..6]);
                }
                count += 1;
            }
        }
        assert!(count > 20);
    }

    #[test]
    fn what_is_not_a_color_stays_the_same() {
        for text in ["", "sin colores", "un # suelto", "termina en #", "#ñandúes"] {
            assert_eq!(TINT.apply(text), text);
        }
    }
}
