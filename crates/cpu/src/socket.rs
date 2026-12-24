//! El zócalo: dónde se enchufa el procesador.
//!
//! El mismo modelo se vende para escritorio y para portátil. A los AMD se les
//! puede preguntar. Los Intel no lo dicen, y hay que mirar las letras del nombre.

use crate::Signature;
use crate::identity::Vendor;
use crate::models::Model;
use std::path::Path;

pub fn read(root: &Path, signature: Signature, name: &str, model: &Model) -> Option<&'static str> {
    // La respuesta es del procesador que está corriendo la app, no de una carpeta de prueba.
    let is_this_machine = root == Path::new("/");
    match model.vendor {
        Vendor::Amd if is_this_machine => amd_socket(signature, amd_package_type()?),
        Vendor::Intel if is_laptop_intel(name) || may_be_a_server(name, model) => None,
        _ => model.socket,
    }
}

/// Función `8000_0001`, bits 28 a 31 de `EBX`. Todos los procesadores de 64 bits tienen esa función.
#[cfg(target_arch = "x86_64")]
fn amd_package_type() -> Option<u32> {
    Some(std::arch::x86_64::__cpuid(0x8000_0001).ebx >> 28)
}

#[cfg(not(target_arch = "x86_64"))]
fn amd_package_type() -> Option<u32> {
    None
}

/// El mismo número de zócalo significa algo distinto en cada modelo. Los números salen
/// del código de illumos. Los `FP`, `FT`, `FF` y `FL` van soldados.
fn amd_socket(signature: Signature, package_type: u32) -> Option<&'static str> {
    let socket = match (signature.family, signature.model, package_type) {
        (0x17, 0x00..=0x0F, 2) => "AM4",
        (0x17, 0x00..=0x0F, 4) => "SP3",
        (0x17, 0x00..=0x0F, 7) => "sTR4",
        (0x17, 0x10..=0x2F, 0) => "FP5",
        (0x17, 0x30..=0x3F, 4) => "SP3",
        (0x17, 0x30..=0x3F, 7) => "sTRX4",
        (0x17, 0x60..=0x6F, 0) => "FP6",
        (0x17, 0x10..=0x7F, 2) => "AM4",
        (0x17, 0x90..=0x97, 3) => "FF3",
        (0x17, 0xA0..=0xAF, 1) => "FT6",

        (0x19, 0x00..=0x0F, 4) => "SP3",
        (0x19, 0x00..=0x0F, 7) => "sWRX8",
        (0x19, 0x10..=0x1F, 4) => "SP5",
        (0x19, 0x10..=0x1F, 8) => "sTR5",
        (0x19, 0x20..=0x2F, 2) => "AM4",
        (0x19, 0x40..=0x4F, 1) => "FP7",
        (0x19, 0x40..=0x4F, 2) => "FP7r2",
        (0x19, 0x50..=0x5F, 0) => "FP6",
        (0x19, 0x50..=0x5F, 2) => "AM4",
        (0x19, 0x60..=0x6F, 0) => "AM5",
        (0x19, 0x60..=0x6F, 1) => "FL1",
        (0x19, 0x70..=0x7F, 0) => "AM5",
        (0x19, 0x70..=0x7F, 1) => "FP8",
        (0x19, 0x70..=0x7F, 4) => "FP7",
        (0x19, 0x70..=0x7F, 5) => "FP7r2",
        (0x19, 0xA0..=0xAF, 4) => "SP5",
        (0x19, 0xA0..=0xAF, 8) => "SP6",

        (0x1A, 0x08, 7) => "sTR5",
        (0x1A, 0x00..=0x1F, 4) => "SP5",
        (0x1A, 0x20..=0x2F, 0) => "AM5",
        (0x1A, 0x20..=0x2F, 1) => "FP8",
        (0x1A, 0x40..=0x4F, 0) => "AM5",
        (0x1A, 0x40..=0x4F, 1) => "FL1",
        (0x1A, 0x60..=0x6F, 0) => "AM5",
        (0x1A, 0x60..=0x6F, 1) => "FP8",
        (0x1A, 0x70..=0x77, 1) => "FP11",
        _ => return None,
    };
    Some(socket)
}

/// Las letras después del número dicen si es de portátil: `i7-9750H`, `i9-12900HX`, `i7-4700MQ`.
/// Los de escritorio terminan en número o en otras letras: `i7-8700`, `i9-9900KS`, `i5-10400T`.
fn is_laptop_intel(name: &str) -> bool {
    // Palabra por palabra, porque el número no siempre está al final: `Xeon E3-1505M v5`.
    name.split_whitespace().any(has_laptop_letters)
}

fn has_laptop_letters(word: &str) -> bool {
    let is_digit = |c: char| c.is_ascii_digit();
    let Some((_, letters)) = word.rsplit_once(is_digit) else {
        return false;
    };
    letters.contains(['H', 'M', 'Q', 'U', 'Y'])
}

/// Los Xeon de servidor tienen el mismo número de modelo que los Skylake-X de escritorio, pero otro
/// zócalo. El nombre no alcanza para separarlos a todos.
fn may_be_a_server(name: &str, model: &Model) -> bool {
    model.codename == "Skylake-X" && name.contains("Xeon")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models;

    fn cezanne() -> Signature {
        Signature {
            family: 0x19,
            model: 0x50,
            stepping: 0,
        }
    }

    #[test]
    fn same_amd_model_has_a_desktop_and_a_laptop_socket() {
        assert_eq!(amd_socket(cezanne(), 2), Some("AM4"));
        assert_eq!(amd_socket(cezanne(), 0), Some("FP6"));
        assert_eq!(amd_socket(cezanne(), 9), None);
    }

    #[test]
    fn a_test_folder_uses_the_table_instead_of_the_running_processor() {
        let model = models::find(Vendor::Amd, cezanne()).unwrap();
        let socket = read(Path::new("/fixture"), cezanne(), "AMD Ryzen 5 5600G", model);
        assert_eq!(socket, Some("AM4"));
    }

    #[test]
    fn intel_laptop_names_are_recognized() {
        for name in [
            "Intel Core i7-9750H",
            "Intel Core i9-12900HX",
            "Intel Core i7-4700MQ",
            "Intel Xeon E3-1505M v5",
        ] {
            assert!(is_laptop_intel(name), "{name}");
        }
    }

    #[test]
    fn xeons_that_share_the_skylake_x_model_have_no_socket() {
        let signature = Signature {
            family: 6,
            model: 0x55,
            stepping: 4,
        };
        let model = models::find(Vendor::Intel, signature).unwrap();
        let socket = |name| read(Path::new("/fixture"), signature, name, model);
        assert_eq!(socket("Intel Core i9-7900X"), Some("LGA 2066"));
        assert_eq!(socket("Intel Xeon Gold 6130"), None);
    }

    #[test]
    fn intel_desktop_names_are_not_laptop_names() {
        for name in [
            "Intel Core i7-8700",
            "Intel Core i9-9900KS",
            "Intel Core i5-10400T",
            "Intel Xeon E3-1230 v3",
            "Intel Core Ultra 9 285K",
        ] {
            assert!(!is_laptop_intel(name), "{name}");
        }
    }
}
