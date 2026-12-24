//! De familia y modelo a nombre en clave, arquitectura, proceso y zócalo.
//!
//! Las fuentes son el catálogo de AMD, las notas del microcódigo de Intel y el kernel
//! (`intel-family.h` y `amd.c`). Lo que no está en la tabla se muestra como desconocido.

use crate::Signature;
use crate::identity::Vendor;
use std::ops::RangeInclusive;

#[derive(Debug)]
pub struct Model {
    pub vendor: Vendor,
    family: u32,
    models: RangeInclusive<u32>,
    pub codename: &'static str,
    pub architecture: &'static str,
    pub process: Option<&'static str>,
    /// El de la versión de escritorio. `None` si solo existe soldado, o no se sabe.
    pub socket: Option<&'static str>,
}

const fn amd(
    family: u32,
    models: RangeInclusive<u32>,
    codename: &'static str,
    architecture: &'static str,
    process: &'static str,
    socket: &'static str,
) -> Model {
    Model {
        vendor: Vendor::Amd,
        family,
        models,
        codename,
        architecture,
        process: known(process),
        socket: known(socket),
    }
}

const fn intel(
    family: u32,
    model: u32,
    codename: &'static str,
    architecture: &'static str,
    process: &'static str,
    socket: &'static str,
) -> Model {
    Model {
        vendor: Vendor::Intel,
        family,
        models: model..=model,
        codename,
        architecture,
        process: known(process),
        socket: known(socket),
    }
}

/// En la tabla, un texto vacío es un dato que no se sabe.
const fn known(text: &'static str) -> Option<&'static str> {
    if text.is_empty() { None } else { Some(text) }
}

/// Gana la primera fila que coincide: un modelo exacto va antes que el rango que lo contiene.
#[rustfmt::skip] // En columnas se lee y se compara mejor.
static MODELS: &[Model] = &[
    // Zen y Zen+
    amd(0x17, 0x00..=0x07, "Summit Ridge",   "Zen",    "14 nm", "AM4"),
    amd(0x17, 0x08..=0x0F, "Pinnacle Ridge", "Zen+",   "12 nm", "AM4"),
    amd(0x17, 0x10..=0x17, "Raven Ridge",    "Zen",    "14 nm", "AM4"),
    amd(0x17, 0x18..=0x1F, "Picasso",        "Zen+",   "12 nm", "AM4"),
    amd(0x17, 0x20..=0x2F, "Dali",           "Zen",    "14 nm", ""),
    // Zen 2
    amd(0x17, 0x30..=0x3F, "Castle Peak",    "Zen 2",  "7 nm",  "sTRX4"),
    amd(0x17, 0x60..=0x67, "Renoir",         "Zen 2",  "7 nm",  "AM4"),
    amd(0x17, 0x68..=0x6F, "Lucienne",       "Zen 2",  "7 nm",  ""),
    amd(0x17, 0x70..=0x7F, "Matisse",        "Zen 2",  "7 nm",  "AM4"),
    amd(0x17, 0x90..=0x91, "Van Gogh",       "Zen 2",  "7 nm",  ""),
    amd(0x17, 0xA0..=0xAF, "Mendocino",      "Zen 2",  "6 nm",  ""),
    // Zen 3 y Zen 3+
    amd(0x19, 0x08..=0x08, "Chagall",        "Zen 3",  "7 nm",  "sWRX8"),
    amd(0x19, 0x00..=0x0F, "Milan",          "Zen 3",  "7 nm",  "SP3"),
    amd(0x19, 0x20..=0x2F, "Vermeer",        "Zen 3",  "7 nm",  "AM4"),
    amd(0x19, 0x40..=0x4F, "Rembrandt",      "Zen 3+", "6 nm",  ""),
    amd(0x19, 0x50..=0x5F, "Cezanne",        "Zen 3",  "7 nm",  "AM4"), // También Barcelo.
    // Zen 4
    amd(0x19, 0x18..=0x18, "Storm Peak",     "Zen 4",  "5 nm",  "sTR5"),
    amd(0x19, 0x10..=0x1F, "Genoa",          "Zen 4",  "5 nm",  "SP5"),
    amd(0x19, 0x60..=0x6F, "Raphael",        "Zen 4",  "5 nm",  "AM5"),
    amd(0x19, 0x70..=0x7F, "Phoenix",        "Zen 4",  "4 nm",  "AM5"), // También Hawk Point.
    amd(0x19, 0xA0..=0xAF, "Bergamo",        "Zen 4c", "5 nm",  "SP5"),
    // Zen 5
    amd(0x1A, 0x08..=0x08, "Shimada Peak",   "Zen 5",  "4 nm",  "sTR5"),
    amd(0x1A, 0x00..=0x0F, "Turin",          "Zen 5",  "4 nm",  "SP5"),
    amd(0x1A, 0x10..=0x1F, "Turin Dense",    "Zen 5c", "3 nm",  "SP5"),
    amd(0x1A, 0x20..=0x2F, "Strix Point",    "Zen 5",  "4 nm",  ""),
    amd(0x1A, 0x40..=0x4F, "Granite Ridge",  "Zen 5",  "4 nm",  "AM5"),
    amd(0x1A, 0x60..=0x6F, "Krackan Point",  "Zen 5",  "4 nm",  "AM5"), // También Gorgon Point.
    amd(0x1A, 0x70..=0x77, "Strix Halo",     "Zen 5",  "4 nm",  ""),
    // Zen 6. Los de escritorio y portátil salen de la prensa, no de AMD.
    amd(0x1A, 0x50..=0x57, "Venice",         "Zen 6",  "2 nm",  "SP7"),
    amd(0x1A, 0x80..=0x87, "Medusa 1",       "Zen 6",  "",      "AM5"),
    amd(0x1A, 0x88..=0x8F, "Olympic Ridge",  "Zen 6",  "",      "AM5"),
    amd(0x1A, 0xE0..=0xE3, "Medusa 2",       "Zen 6",  "",      ""),

    intel(6, 0x2A, "Sandy Bridge",   "Sandy Bridge", "32 nm", "LGA 1155"),
    intel(6, 0x2D, "Sandy Bridge-E", "Sandy Bridge", "32 nm", "LGA 2011"),
    intel(6, 0x3A, "Ivy Bridge",     "Ivy Bridge",   "22 nm", "LGA 1155"),
    intel(6, 0x3E, "Ivy Bridge-E",   "Ivy Bridge",   "22 nm", "LGA 2011"),
    intel(6, 0x3C, "Haswell",        "Haswell",      "22 nm", "LGA 1150"),
    intel(6, 0x3F, "Haswell-E",      "Haswell",      "22 nm", "LGA 2011-3"),
    intel(6, 0x45, "Haswell-U",      "Haswell",      "22 nm", ""),
    intel(6, 0x46, "Haswell-H",      "Haswell",      "22 nm", ""),
    intel(6, 0x3D, "Broadwell-U",    "Broadwell",    "14 nm", ""),
    intel(6, 0x47, "Broadwell-H",    "Broadwell",    "14 nm", "LGA 1150"),
    intel(6, 0x4F, "Broadwell-E",    "Broadwell",    "14 nm", "LGA 2011-3"),
    intel(6, 0x4E, "Skylake-U",      "Skylake",      "14 nm", ""),
    intel(6, 0x5E, "Skylake",        "Skylake",      "14 nm", "LGA 1151"),
    intel(6, 0x55, "Skylake-X",      "Skylake",      "14 nm", "LGA 2066"),
    intel(6, 0x8E, "Kaby Lake-U",    "Skylake",      "14 nm", ""),
    intel(6, 0x9E, "Kaby Lake",      "Skylake",      "14 nm", "LGA 1151"),
    intel(6, 0xA5, "Comet Lake",     "Skylake",      "14 nm", "LGA 1200"),
    intel(6, 0xA6, "Comet Lake-U",   "Skylake",      "14 nm", ""),
    intel(6, 0x66, "Cannon Lake",    "Palm Cove",    "10 nm", ""),
    intel(6, 0x7D, "Ice Lake",       "Sunny Cove",   "10 nm", ""),
    intel(6, 0x7E, "Ice Lake-U",     "Sunny Cove",   "10 nm", ""),
    intel(6, 0x8C, "Tiger Lake",     "Willow Cove",  "10 nm", ""),
    intel(6, 0x8D, "Tiger Lake-H",   "Willow Cove",  "10 nm", ""),
    intel(6, 0xA7, "Rocket Lake",    "Cypress Cove", "14 nm", "LGA 1200"),
    intel(6, 0x97, "Alder Lake",     "Golden Cove + Gracemont",   "Intel 7",   "LGA 1700"),
    intel(6, 0x9A, "Alder Lake-P",   "Golden Cove + Gracemont",   "Intel 7",   ""),
    intel(6, 0xBE, "Alder Lake-N",   "Gracemont",                 "Intel 7",   ""),
    intel(6, 0xB7, "Raptor Lake",    "Raptor Cove + Gracemont",   "Intel 7",   "LGA 1700"),
    intel(6, 0xBA, "Raptor Lake-P",  "Raptor Cove + Gracemont",   "Intel 7",   ""),
    // Se vende como Raptor Lake, pero por dentro es un Alder Lake.
    intel(6, 0xBF, "Raptor Lake",    "Golden Cove + Gracemont",   "Intel 7",   "LGA 1700"),
    intel(6, 0xD7, "Bartlett Lake",  "Raptor Cove",               "Intel 7",   "LGA 1700"),
    intel(6, 0xAA, "Meteor Lake",    "Redwood Cove + Crestmont",  "Intel 4",   ""),
    intel(6, 0xAC, "Meteor Lake",    "Redwood Cove + Crestmont",  "Intel 4",   ""),
    intel(6, 0xB5, "Arrow Lake-U",   "Redwood Cove + Crestmont",  "Intel 3",   ""),
    intel(6, 0xC5, "Arrow Lake-H",   "Lion Cove + Skymont",       "TSMC N3B",  ""),
    intel(6, 0xC6, "Arrow Lake",     "Lion Cove + Skymont",       "TSMC N3B",  "LGA 1851"),
    intel(6, 0xBD, "Lunar Lake",     "Lion Cove + Skymont",       "TSMC N3B",  ""),
    intel(6, 0xCC, "Panther Lake",   "Cougar Cove + Darkmont",    "Intel 18A", ""),
    intel(6, 0xE5, "Panther Lake",   "Cougar Cove + Darkmont",    "Intel 18A", ""),
    intel(6, 0xD5, "Wildcat Lake",   "Cougar Cove + Darkmont",    "Intel 18A", ""),
    intel(18, 0x01, "Nova Lake",     "Coyote Cove + Arctic Wolf", "",          "LGA 1954"),
    intel(18, 0x03, "Nova Lake-L",   "Coyote Cove + Arctic Wolf", "",          ""),
];

pub fn find(vendor: Vendor, signature: Signature) -> Option<&'static Model> {
    MODELS.iter().find(|row| {
        row.vendor == vendor
            && row.family == signature.family
            && row.models.contains(&signature.model)
    })
}

/// El nombre en clave. La tabla no alcanza cuando dos productos comparten el modelo: a los AMD los
/// separa el zócalo y a los Intel, el `stepping`.
pub fn codename(model: &Model, stepping: u32, socket: Option<&str>) -> &'static str {
    match model.vendor {
        Vendor::Amd => amd_codename(model.codename, socket),
        Vendor::Intel => intel_codename(model.codename, stepping),
    }
}

fn amd_codename(codename: &'static str, socket: Option<&str>) -> &'static str {
    match (codename, socket) {
        ("Summit Ridge", Some("SP3")) => "Naples",
        ("Summit Ridge", Some("sTR4")) => "Whitehaven",
        ("Pinnacle Ridge", Some("sTR4")) => "Colfax",
        ("Castle Peak", Some("SP3")) => "Rome",
        ("Raphael", Some("FL1")) => "Dragon Range",
        ("Bergamo", Some("SP6")) => "Siena",
        ("Granite Ridge", Some("FL1")) => "Fire Range",
        _ => codename,
    }
}

/// Intel usó los mismos números de modelo durante tres generaciones.
fn intel_codename(codename: &'static str, stepping: u32) -> &'static str {
    match (codename, stepping) {
        ("Skylake-X", 5..=7) => "Cascade Lake-X",
        ("Kaby Lake", 10..=13) => "Coffee Lake",
        ("Kaby Lake-U", 10) => "Kaby Lake-R",
        ("Kaby Lake-U", 11 | 13) => "Whiskey Lake-U",
        ("Kaby Lake-U", 12) => "Comet Lake-U",
        _ => codename,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signature(family: u32, model: u32) -> Signature {
        Signature {
            family,
            model,
            stepping: 0,
        }
    }

    #[test]
    fn no_row_is_hidden_by_an_earlier_one() {
        for row in MODELS {
            let reachable = row.models.clone().any(|model| {
                find(row.vendor, signature(row.family, model))
                    .is_some_and(|found| std::ptr::eq(found, row))
            });
            assert!(reachable, "{} is hidden", row.codename);
        }
    }

    #[test]
    fn exact_model_wins_over_its_range() {
        let codename = |model| find(Vendor::Amd, signature(0x19, model)).map(|row| row.codename);
        assert_eq!(codename(0x08), Some("Chagall"));
        assert_eq!(codename(0x01), Some("Milan"));
    }

    #[test]
    fn unknown_model_is_none() {
        assert!(find(Vendor::Amd, signature(0x1A, 0x99)).is_none());
        // Los mismos números, pero de otro fabricante.
        assert!(find(Vendor::Intel, signature(0x19, 0x50)).is_none());
    }

    #[test]
    fn socket_separates_amd_products_with_the_same_model() {
        let raphael = find(Vendor::Amd, signature(0x19, 0x61)).unwrap();
        assert_eq!(codename(raphael, 2, Some("AM5")), "Raphael");
        assert_eq!(codename(raphael, 2, Some("FL1")), "Dragon Range");
        assert_eq!(codename(raphael, 2, None), "Raphael");
    }

    #[test]
    fn stepping_separates_intel_generations_with_the_same_model() {
        let kaby_lake = find(Vendor::Intel, signature(6, 0x9E)).unwrap();
        assert_eq!(codename(kaby_lake, 9, None), "Kaby Lake");
        assert_eq!(codename(kaby_lake, 10, None), "Coffee Lake");
    }
}
