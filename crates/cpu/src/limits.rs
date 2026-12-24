//! La potencia de diseño y la temperatura máxima de los AMD de escritorio.
//!
//! Un AMD no se las dice a un programa sin permisos, así que salen de una tabla. Los Intel sí
//! informan la potencia.

use crate::identity::Vendor;
use crate::power;
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Limits {
    /// En vatios.
    pub tdp: Option<u32>,
    /// En °C.
    pub max_temperature: Option<u32>,
}

/// `name` es el nombre corto: `AMD Ryzen 5 5600G`.
pub fn read(root: &Path, vendor: Option<Vendor>, name: &str) -> Limits {
    match vendor {
        Some(Vendor::Amd) => amd(name),
        Some(Vendor::Intel) => Limits {
            tdp: intel_tdp(root),
            max_temperature: None,
        },
        None => Limits::default(),
    }
}

/// Busca el nombre completo y no el comienzo: 5600, 5600G y 5600X son procesadores distintos.
fn amd(name: &str) -> Limits {
    let model = name.trim_start_matches("AMD ");
    for (tdp, max_temperature, models) in AMD_DESKTOP {
        if models.contains(&model) {
            return Limits {
                tdp: Some(*tdp),
                max_temperature: *max_temperature,
            };
        }
    }
    Limits::default()
}

/// La potencia sostenida que Intel grabó en el procesador. No es el límite que puso la placa.
fn intel_tdp(root: &Path) -> Option<u32> {
    let zones = power::package_zones(root);
    let microwatts: u32 = cpuw_sysfs::number(zones.first()?.join("constraint_0_max_power_uw"))?;
    // Algunos procesadores no la informan y el archivo dice 0.
    (microwatts > 0).then_some(microwatts / 1_000_000)
}

/// Vatios, temperatura máxima y modelos: los Ryzen y Athlon de AM4 y AM5 del catálogo de AMD
/// (<https://www.amd.com/en/products/specifications/processors.html>, diciembre de 2026). La
/// temperatura es `None` si el catálogo no la dice.
#[rustfmt::skip] // Con un modelo por línea serían más de 200 líneas.
const AMD_DESKTOP: &[(u32, Option<u32>, &[&str])] = &[
    // Summit Ridge
    (65, Some(95), &["Ryzen 3 1200", "Ryzen 3 1300X", "Ryzen 3 PRO 1200", "Ryzen 3 PRO 1300",
        "Ryzen 5 1400", "Ryzen 5 1500X", "Ryzen 5 PRO 1500", "Ryzen 5 PRO 1600", "Ryzen 7 1700",
        "Ryzen 7 PRO 1700"]),
    (95, Some(95), &["Ryzen 5 1600X", "Ryzen 7 1700X", "Ryzen 7 1800X", "Ryzen 7 PRO 1700X"]),
    // Raven Ridge
    (35, Some(95), &["Athlon 240GE", "Athlon PRO 200GE", "Ryzen 3 2200GE", "Ryzen 3 PRO 2200GE",
        "Ryzen 5 2400GE", "Ryzen 5 PRO 2400GE"]),
    (65, Some(95), &["Ryzen 3 2200G", "Ryzen 3 PRO 2200G", "Ryzen 5 2400G", "Ryzen 5 PRO 2400G"]),
    // Pinnacle Ridge
    (45, Some(95), &["Ryzen 5 2600E", "Ryzen 7 2700E"]),
    (65, Some(95), &["Ryzen 3 2300X", "Ryzen 5 1600", "Ryzen 5 2500X", "Ryzen 5 2600",
        "Ryzen 5 PRO 2600", "Ryzen 7 2700", "Ryzen 7 PRO 2700"]),
    (95, Some(95), &["Ryzen 5 2600X", "Ryzen 7 PRO 2700X"]),
    (105, Some(85), &["Ryzen 7 2700X"]),
    // Picasso
    (35, Some(95), &["Athlon 200GE", "Athlon 220GE", "Athlon 3000G", "Athlon Gold 3150GE",
        "Athlon Gold PRO 3150GE", "Athlon PRO 300GE", "Athlon Silver 3050GE",
        "Athlon Silver PRO 3125GE", "Ryzen 3 3200GE", "Ryzen 3 PRO 3200GE", "Ryzen 5 3400GE",
        "Ryzen 5 PRO 3400GE"]),
    (65, Some(95), &["Athlon Gold 3150G", "Athlon Gold PRO 3150G", "Ryzen 3 3200G",
        "Ryzen 3 PRO 3200G", "Ryzen 5 3400G", "Ryzen 5 PRO 3350G", "Ryzen 5 PRO 3400G"]),
    // Dali
    (35, Some(95), &["Athlon 300GE"]),
    // Sin nombre en clave en el catálogo
    (35, Some(95), &["Athlon 320GE"]),
    // Matisse
    (65, None, &["Ryzen 3 3100", "Ryzen 3 3300X"]),
    (65, Some(95), &["Ryzen 5 3500", "Ryzen 5 3600", "Ryzen 5 PRO 3600", "Ryzen 7 3700X",
        "Ryzen 7 PRO 3700", "Ryzen 9 3900", "Ryzen 9 PRO 3900"]),
    (95, Some(95), &["Ryzen 5 3600X", "Ryzen 5 3600XT"]),
    (105, Some(95), &["Ryzen 7 3800X", "Ryzen 7 3800XT", "Ryzen 9 3900X", "Ryzen 9 3950X"]),
    // Renoir
    (35, Some(95), &["Ryzen 3 4300GE", "Ryzen 3 PRO 4350GE", "Ryzen 3 PRO 4355GE",
        "Ryzen 5 4600GE", "Ryzen 5 PRO 4650GE", "Ryzen 5 PRO 4655GE", "Ryzen 7 4700GE",
        "Ryzen 7 PRO 4750GE"]),
    (65, Some(95), &["Ryzen 3 4100", "Ryzen 3 4300G", "Ryzen 3 PRO 4350G", "Ryzen 3 PRO 4355G",
        "Ryzen 5 4500", "Ryzen 5 4600G", "Ryzen 5 PRO 4650G", "Ryzen 5 PRO 4655G", "Ryzen 7 4700G",
        "Ryzen 7 4700LE", "Ryzen 7 PRO 4750G"]),
    // Vermeer
    (65, Some(90), &["Ryzen 5 5600", "Ryzen 7 5700X"]),
    (65, Some(95), &["Ryzen 5 5500F", "Ryzen 5 5600F", "Ryzen 5 5600T", "Ryzen 5 5600X",
        "Ryzen 5 5600XT", "Ryzen 5 PRO 5645", "Ryzen 7 5800", "Ryzen 7 PRO 5845", "Ryzen 9 5900",
        "Ryzen 9 PRO 5945"]),
    (105, Some(90), &["Ryzen 5 5500X3D", "Ryzen 5 5600X3D", "Ryzen 7 5700X3D", "Ryzen 7 5800X",
        "Ryzen 7 5800X3D", "Ryzen 7 5800XT", "Ryzen 9 5900X", "Ryzen 9 5900XT", "Ryzen 9 5950X"]),
    // Cezanne
    (35, Some(95), &["Ryzen 3 5300GE", "Ryzen 3 5305GE", "Ryzen 3 PRO 5350GE",
        "Ryzen 3 PRO 5355GE", "Ryzen 5 5600GE", "Ryzen 5 5605GE", "Ryzen 5 PRO 5650GE",
        "Ryzen 5 PRO 5655GE", "Ryzen 7 5700GE", "Ryzen 7 5705GE", "Ryzen 7 PRO 5750GE",
        "Ryzen 7 PRO 5755GE"]),
    (65, Some(90), &["Ryzen 5 5500"]),
    (65, Some(95), &["Ryzen 3 5300G", "Ryzen 3 5305G", "Ryzen 3 PRO 5350G", "Ryzen 3 PRO 5355G",
        "Ryzen 5 5500GT", "Ryzen 5 5600G", "Ryzen 5 5600GT", "Ryzen 5 5605G", "Ryzen 5 PRO 5650G",
        "Ryzen 5 PRO 5655G", "Ryzen 7 5700", "Ryzen 7 5700G", "Ryzen 7 5705G", "Ryzen 7 PRO 5750G",
        "Ryzen 7 PRO 5755G"]),
    // Raphael
    (65, Some(89), &["Ryzen 5 7500X3D", "Ryzen 5 7600X3D"]),
    (65, Some(95), &["Ryzen 5 7400", "Ryzen 5 7400F", "Ryzen 5 7500", "Ryzen 5 7500F",
        "Ryzen 5 7600", "Ryzen 5 PRO 7445", "Ryzen 5 PRO 7645", "Ryzen 7 7700", "Ryzen 7 PRO 7745",
        "Ryzen 9 7900", "Ryzen 9 PRO 7945"]),
    (105, Some(95), &["Ryzen 5 7600X", "Ryzen 7 7700X"]),
    (120, Some(89), &["Ryzen 7 7700X3D", "Ryzen 7 7800X3D", "Ryzen 9 7900X3D", "Ryzen 9 7950X3D"]),
    (170, Some(95), &["Ryzen 9 7900X", "Ryzen 9 7950X"]),
    // Phoenix
    (35, Some(95), &["Ryzen 3 8295GE", "Ryzen 3 8300GE", "Ryzen 3 8305GE", "Ryzen 3 PRO 8295GE",
        "Ryzen 3 PRO 8300GE", "Ryzen 3 PRO 8305GE", "Ryzen 5 8495GE", "Ryzen 5 8500GE",
        "Ryzen 5 8505GE", "Ryzen 5 PRO 8495GE", "Ryzen 5 PRO 8500GE", "Ryzen 5 PRO 8505GE",
        "Ryzen 5 PRO 8600GE", "Ryzen 5 PRO 8605GE", "Ryzen 7 PRO 8695GE", "Ryzen 7 PRO 8700GE",
        "Ryzen 7 PRO 8705GE"]),
    (65, Some(95), &["Ryzen 3 8300G", "Ryzen 3 8305G", "Ryzen 3 PRO 8300G", "Ryzen 3 PRO 8305G",
        "Ryzen 5 8395F", "Ryzen 5 8400F", "Ryzen 5 8495G", "Ryzen 5 8500G", "Ryzen 5 8505G",
        "Ryzen 5 8595G", "Ryzen 5 8600G", "Ryzen 5 8605G", "Ryzen 5 PRO 8495G",
        "Ryzen 5 PRO 8500G", "Ryzen 5 PRO 8505G", "Ryzen 5 PRO 8595G", "Ryzen 5 PRO 8600G",
        "Ryzen 5 PRO 8605G", "Ryzen 7 8695F", "Ryzen 7 8695G", "Ryzen 7 8700F", "Ryzen 7 8700G",
        "Ryzen 7 8705G", "Ryzen 7 PRO 8695G", "Ryzen 7 PRO 8700G", "Ryzen 7 PRO 8705G"]),
    // Granite Ridge
    (65, Some(95), &["Ryzen 5 9500F", "Ryzen 5 9600", "Ryzen 5 9600X", "Ryzen 5 PRO 9645",
        "Ryzen 7 9700F", "Ryzen 7 9700X", "Ryzen 7 PRO 9745", "Ryzen 9 PRO 9945"]),
    (120, Some(95), &["Ryzen 5 PRO 9655", "Ryzen 7 9800X3D", "Ryzen 7 9850X3D", "Ryzen 7 PRO 9755",
        "Ryzen 7 PRO 9755X3D", "Ryzen 9 9900X", "Ryzen 9 9900X3D", "Ryzen 9 PRO 9955"]),
    (170, Some(95), &["Ryzen 9 9950X", "Ryzen 9 9950X3D", "Ryzen 9 PRO 9965",
        "Ryzen 9 PRO 9965X3D"]),
    (200, Some(95), &["Ryzen 9 9950X3D2"]),
    // Gorgon Point
    (35, Some(95), &["Ryzen AI 5 435GE", "Ryzen AI 5 440GE", "Ryzen AI 5 PRO 435GE",
        "Ryzen AI 5 PRO 440GE", "Ryzen AI 7 450GE", "Ryzen AI 7 PRO 450GE"]),
    (65, Some(95), &["Ryzen AI 5 435G", "Ryzen AI 5 440G", "Ryzen AI 5 PRO 435G",
        "Ryzen AI 5 PRO 440G", "Ryzen AI 7 450G", "Ryzen AI 7 PRO 450G"]),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn similar_names_are_different_processors() {
        let limits = |name| {
            let limits = amd(name);
            (limits.tdp, limits.max_temperature)
        };
        assert_eq!(limits("AMD Ryzen 5 5600"), (Some(65), Some(90)));
        assert_eq!(limits("AMD Ryzen 5 5600G"), (Some(65), Some(95)));
        assert_eq!(limits("AMD Ryzen 5 5600GE"), (Some(35), Some(95)));
        assert_eq!(limits("AMD Ryzen 5 5600X3D"), (Some(105), Some(90)));
    }

    #[test]
    fn a_model_outside_the_table_has_no_limits() {
        assert_eq!(amd("AMD Ryzen 5 5600H"), Limits::default());
        assert_eq!(amd(""), Limits::default());
    }

    #[test]
    fn temperature_missing_in_the_catalog_does_not_hide_the_power() {
        let limits = amd("AMD Ryzen 3 3300X");
        assert_eq!((limits.tdp, limits.max_temperature), (Some(65), None));
    }

    #[test]
    fn no_model_is_listed_twice() {
        let mut seen = HashSet::new();
        for (_, _, models) in AMD_DESKTOP {
            for model in *models {
                assert!(seen.insert(model), "{model} is repeated");
            }
        }
    }
}
