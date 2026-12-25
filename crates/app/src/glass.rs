//! Las ventanas de vidrio: que se pueda leer sobre cualquier fondo de pantalla.
//!
//! COSMIC puede hacer transparentes las ventanas, y el tema dice cuánto. Con mucha transparencia el texto
//! queda escrito directamente sobre el fondo de pantalla. Acá se le agrega a la ventana una capa de su
//! propio color, tan opaca como haría falta si el tema no tapara nada. libcosmic pinta encima el fondo del
//! tema: si ese ya es bastante opaco, el vidrio casi no se nota, pero las letras se leen mejor.

use crate::ui::Paint;
use cosmic::iced::Color;
use cosmic::iced::theme::Style;
use cosmic::{Theme, theme};

/// El contraste que necesita un texto, según las pautas de accesibilidad WCAG.
const TEXT: f32 = 4.5;
/// El que necesitan los íconos.
const ICON: f32 = 3.0;
/// Lo más opaca que puede quedar la capa, si los colores del tema ya tienen poco contraste sin vidrio.
const MOST: u8 = 92;

/// El fondo de la ventana. `None` si no es de vidrio: alcanza con el de libcosmic.
pub fn style(is_maximized: bool) -> Option<Style> {
    let theme = theme::active();
    let cosmic = theme.cosmic();
    let is_glass = theme.transparent && (!is_maximized || cosmic.frosted_maximized_apps);
    is_glass.then(|| Style {
        background_color: premultiplied(window(&theme)),
        icon_color: cosmic.on_bg_color().into(),
        text_color: cosmic.on_bg_color().into(),
    })
}

/// El color de la ventana, con la opacidad que hace falta para leer lo que lleva encima.
fn window(theme: &Theme) -> Color {
    let cosmic = theme.cosmic();
    let paper = Color::from(cosmic.bg_color());
    let accent = Color::from(cosmic.accent_text_color());
    let writings = [(Paint::of(theme).muted(), TEXT), (accent, ICON)];
    let opacity = least_opacity(paper, cosmic.on_bg_color().into(), &writings);
    paper.scale_alpha(opacity)
}

/// iced pinta el fondo de la ventana tal cual, y el escritorio espera que cada color ya venga multiplicado
/// por su opacidad.
fn premultiplied(color: Color) -> Color {
    Color {
        r: color.r * color.a,
        g: color.g * color.a,
        b: color.b * color.a,
        a: color.a,
    }
}

/// La opacidad más baja con la que cada color de `writings` llega a su contraste. `ink` es el color del
/// texto: el peor fondo de pantalla para leerlo es uno blanco si es claro, y uno negro si es oscuro.
fn least_opacity(paper: Color, ink: Color, writings: &[(Color, f32)]) -> f32 {
    let is_light = ink.relative_luminance() > paper.relative_luminance();
    let wallpaper = if is_light { Color::WHITE } else { Color::BLACK };
    let is_readable = |opacity: f32| {
        let behind = crate::heat::mix(wallpaper, paper, opacity);
        writings
            .iter()
            .all(|(color, contrast)| behind.relative_contrast(*color) >= *contrast)
    };
    let percent = (0..MOST).find(|percent| is_readable(f32::from(*percent) / 100.0));
    f32::from(percent.unwrap_or(MOST)) / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: Color = Color::from_rgb8(0x12, 0x14, 0x28);
    const LIGHT: Color = Color::from_rgb8(0xec, 0xf7, 0xfc);
    const GRAY: Color = Color::from_rgb8(0xc2, 0xc3, 0xc9);

    #[test]
    fn the_text_is_readable_over_the_worst_wallpaper() {
        for (paper, ink, wallpaper) in [
            (DARK, Color::WHITE, Color::WHITE),
            (LIGHT, Color::BLACK, Color::BLACK),
        ] {
            let opacity = least_opacity(paper, ink, &[(ink, TEXT)]);
            let behind = crate::heat::mix(wallpaper, paper, opacity);
            assert!(behind.relative_contrast(ink) >= TEXT);
        }
    }

    /// Con los colores de COSMIC y el texto secundario de la app, que es el que menos contraste tiene.
    #[test]
    fn the_secondary_text_is_readable_in_both_themes() {
        for (theme, wallpaper) in [
            (Theme::dark(), Color::WHITE),
            (Theme::light(), Color::BLACK),
        ] {
            let paper = window(&theme);
            let behind = crate::heat::mix(wallpaper, paper, paper.a);
            let contrast = behind.relative_contrast(Paint::of(&theme).muted());
            assert!(contrast >= TEXT, "{contrast}");
        }
    }

    #[test]
    fn the_glass_is_no_more_opaque_than_needed() {
        let opacity = least_opacity(DARK, Color::WHITE, &[(GRAY, TEXT)]);
        assert!((0.6..0.8).contains(&opacity), "{opacity}");
    }

    #[test]
    fn a_color_that_is_never_readable_does_not_remove_the_glass() {
        let middle = Color::from_rgb8(0x78, 0x78, 0x78);
        let opacity = least_opacity(DARK, Color::WHITE, &[(middle, TEXT)]);
        assert_eq!(opacity, f32::from(MOST) / 100.0);
    }
}
