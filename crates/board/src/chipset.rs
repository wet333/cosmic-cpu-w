//! El chipset: su nombre comercial (`X570`) y cuál de los dispositivos PCI es.
//!
//! Ningún archivo dice el nombre comercial. Se busca en el nombre de la placa, que casi siempre
//! lo incluye.

use cpuw_pci::Device;
use std::path::Path;

/// Los chipsets conocidos, por generación. Uno que no está acá no se muestra: en el nombre de una
/// placa hay otras palabras con la misma forma.
#[rustfmt::skip]
const CHIPSETS: &[&str] = &[
    // AMD AM4.
    "A300", "X300", "A320", "B350", "X370",
    "B450", "X470",
    "A520", "B550", "X570", "X570S",
    // AMD AM5.
    "A620", "B650", "B650E", "X670", "X670E",
    "B840", "B850", "X870", "X870E",
    // AMD Threadripper.
    "X399", "TRX40", "WRX80", "TRX50", "WRX90",
    // Intel, de la serie 6 a la 9.
    "H61", "B65", "Q65", "H67", "P67", "Q67", "Z68",
    "B75", "Q75", "Z75", "H77", "Q77", "Z77",
    "H81", "B85", "Q85", "H87", "Q87", "Z87",
    "H97", "Z97",
    // Intel, de la serie 100 a la 800.
    "H110", "B150", "Q150", "H170", "Q170", "Z170",
    "B250", "Q250", "H270", "Q270", "Z270",
    "H310", "H310C", "B360", "B365", "H370", "Q370", "Z370", "Z390",
    "H410", "B460", "H470", "Q470", "W480", "Z490",
    "H510", "B560", "H570", "Q570", "W580", "Z590",
    "H610", "B660", "H670", "Q670", "W680", "Z690",
    "B760", "H770", "Z790",
    "H810", "B860", "Q870", "W880", "Z890",
    // Intel para estaciones de trabajo.
    "X79", "X99", "X299", "W790",
    // Intel para notebooks. No están en el nombre de ninguna placa, pero sí en el del puente LPC.
    "HM65", "HM67", "QM67", "HM70", "HM75", "HM76", "HM77", "QM77",
    "HM86", "HM87", "QM87", "HM97", "QM97",
    "HM170", "QM170", "HM175", "QM175", "HM370", "QM370",
    "HM470", "HM570", "QM580", "HM670", "HM770",
];

/// El chipset que nombra un texto: `X570` en `TUF GAMING X570-PLUS (WI-FI)`.
pub fn named_in(text: &str) -> Option<&'static str> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .find_map(named_by_word)
}

fn named_by_word(word: &str) -> Option<&'static str> {
    // ASRock y Gigabyte pusieron una «A» de AMD adelante en las primeras placas Ryzen: `AB350M`.
    let word = match word.strip_prefix('A') {
        Some(rest) if rest.starts_with(['B', 'X']) => rest,
        _ => word,
    };
    CHIPSETS
        .iter()
        .copied()
        .filter(|chipset| word.strip_prefix(chipset).is_some_and(is_board_variant))
        // `X670E` empieza con `X670`, que también está en la lista: vale el más largo.
        .max_by_key(|chipset| chipset.len())
}

/// Lo que va pegado al chipset es una variante de la placa: nada, una letra (`Z170A`) o lo que sigue
/// a la «M» de las placas chicas (`B450MH`). Con otras letras no es un chipset: la `X570UD` es una
/// notebook de ASUS.
fn is_board_variant(suffix: &str) -> bool {
    let is_one_letter = suffix.len() == 1 && suffix.chars().all(|c| c.is_ascii_alphabetic());
    suffix.is_empty() || is_one_letter || suffix.starts_with('M')
}

const AMD: u16 = 0x1022;
const INTEL: u16 = 0x8086;

/// Las dos primeras partes de la clase PCI. La tercera no importa acá.
const ISA_BRIDGE: u32 = 0x0601;
const PCI_BRIDGE: u32 = 0x0604;

/// El dispositivo que es el chipset. `None` si está dentro del procesador, como en las notebooks AMD.
/// `devices` tiene que estar ordenado por dirección.
pub fn device<'a>(root: &Path, devices: &'a [Device]) -> Option<&'a Device> {
    devices
        .iter()
        .find(|device| is_intel_chipset(device) || is_amd_chipset(root, device))
}

/// En Intel el chipset son muchos dispositivos sueltos. El puente LPC es el que lleva su nombre.
fn is_intel_chipset(device: &Device) -> bool {
    device.vendor == INTEL && device.class >> 8 == ISA_BRIDGE
}

/// En AMD es un puente PCI que cuelga de un puerto del procesador. Sus puertos de salida también son
/// puentes, pero tienen una dirección más alta: el primero es la entrada. Los puentes de las placas
/// de video Radeon no se confunden, porque usan el número de fabricante de ATI.
fn is_amd_chipset(root: &Path, device: &Device) -> bool {
    device.vendor == AMD && device.class >> 8 == PCI_BRIDGE && device.root_port(root).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn the_name_of_the_board_has_the_chipset() {
        let boards = [
            ("TUF GAMING X570-PLUS (WI-FI)", "X570"),
            ("ROG STRIX B650E-E GAMING WIFI", "B650E"),
            ("ROG MAXIMUS Z790 HERO", "Z790"),
            ("PRIME H610M-K D4", "H610"),
            ("Pro WS WRX80E-SAGE SE WIFI", "WRX80"),
            ("TRX50 AERO D", "TRX50"),
            ("PRO B650M-A WIFI (MS-7D77)", "B650"),
            ("Z170A GAMING M5 (MS-7977)", "Z170"),
            ("AB350M Pro4", "B350"),
            ("B450MH", "B450"),
            ("H810M-E", "H810"),
            ("H81M-K", "H81"),
        ];
        for (board, chipset) in boards {
            assert_eq!(named_in(board), Some(chipset), "{board}");
        }
    }

    #[test]
    fn other_names_have_no_chipset() {
        let boards = [
            "",
            "ROG CROSSHAIR VIII HERO",
            "LNVNB161216",
            // Una notebook.
            "X570UD",
            "B6500",
        ];
        for board in boards {
            assert_eq!(named_in(board), None, "{board}");
        }
    }

    #[test]
    fn the_name_of_the_intel_bridge_may_have_the_chipset() {
        let bridges = [
            ("Z690 Chipset LPC/eSPI Controller", Some("Z690")),
            ("200 Series PCH LPC Controller (Z270)", Some("Z270")),
            ("C610/X99 series chipset LPC Controller", Some("X99")),
            ("HM570 LPC/eSPI Controller", Some("HM570")),
            ("Alder Lake PCH-P LPC/eSPI Controller", None),
        ];
        for (bridge, chipset) in bridges {
            assert_eq!(named_in(bridge), chipset, "{bridge}");
        }
    }

    fn device_with(vendor: u16, class: u32) -> Device {
        Device {
            path: PathBuf::new(),
            address: "0000:00:1f.0".to_string(),
            class,
            vendor,
            device: 0x7a84,
            subsystem_vendor: 0,
            subsystem_device: 0,
            revision: 0,
            driver: None,
            boot_vga: false,
        }
    }

    #[test]
    fn the_intel_chipset_is_the_isa_bridge() {
        let sound = device_with(INTEL, 0x040300);
        let isa_bridge = device_with(INTEL, 0x060100);
        let devices = [sound, isa_bridge.clone()];
        assert_eq!(device(Path::new("/"), &devices), Some(&isa_bridge));
    }

    #[test]
    fn the_isa_bridge_of_amd_is_not_the_chipset() {
        // Está dentro del procesador.
        let devices = [device_with(AMD, 0x060100)];
        assert_eq!(device(Path::new("/"), &devices), None);
    }
}
