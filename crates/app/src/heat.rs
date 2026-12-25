//! La escala de temperaturas: qué color le toca a cada una, y cuándo está cerca de su límite.
//!
//! Es una sola para toda la app y para los dos temas, así un color siempre quiere decir lo mismo. En el
//! resto de la app ningún dato usa colores: el uso, los GB y los vatios van con la tinta del tema.

use cosmic::iced::Color;

/// De azul (frío) a rojo (caliente). Entre dos temperaturas, los colores se mezclan.
pub const SCALE: [(f64, Color); 7] = [
    (30.0, Color::from_rgb8(0x4a, 0x86, 0xd8)),
    (46.0, Color::from_rgb8(0x36, 0xa6, 0xcc)),
    (55.0, Color::from_rgb8(0x45, 0xba, 0x9a)),
    (64.0, Color::from_rgb8(0xb4, 0xc6, 0x54)),
    (72.0, Color::from_rgb8(0xf4, 0xc2, 0x3c)),
    (84.0, Color::from_rgb8(0xf5, 0x83, 0x2b)),
    (95.0, Color::from_rgb8(0xe2, 0x47, 0x2a)),
];

/// El color de lo que se escribe encima de cualquiera de los de la escala.
pub const INK: Color = Color::from_rgb8(0x0f, 0x12, 0x1c);

/// A cuántos grados de su límite se avisa que una parte está muy caliente.
const MARGIN: f64 = 5.0;

pub fn color(celsius: f64) -> Color {
    let above = SCALE.partition_point(|(degrees, _)| *degrees <= celsius);
    if above == 0 {
        return SCALE[0].1;
    }
    let (from, cold) = SCALE[above - 1];
    let Some((to, hot)) = SCALE.get(above) else {
        return cold;
    };
    mix(cold, *hot, ((celsius - from) / (to - from)) as f32)
}

pub fn is_near_limit(celsius: f64, limit: f64) -> bool {
    celsius >= limit - MARGIN
}

/// Con `amount` en 0 es el primer color, y en 1 es el segundo.
pub fn mix(from: Color, to: Color, amount: f32) -> Color {
    let channel = |from: f32, to: f32| from + (to - from) * amount;
    Color::from_rgb(
        channel(from.r, to.r),
        channel(from.g, to.g),
        channel(from.b, to.b),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_step_of_the_scale_has_its_own_color() {
        for (celsius, expected) in SCALE {
            assert_eq!(color(celsius), expected);
        }
    }

    #[test]
    fn between_two_steps_the_colors_are_mixed() {
        let middle = color(78.0);
        assert_eq!(middle, mix(SCALE[4].1, SCALE[5].1, 0.5));
    }

    #[test]
    fn out_of_the_scale_the_last_color_is_kept() {
        assert_eq!(color(-10.0), SCALE[0].1);
        assert_eq!(color(120.0), SCALE[6].1);
    }

    #[test]
    fn five_degrees_below_the_limit_is_already_near() {
        assert!(is_near_limit(90.0, 95.0));
        assert!(!is_near_limit(89.9, 95.0));
    }
}
