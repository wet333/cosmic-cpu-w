//! La placa madre: quién la hizo, su chipset y su BIOS.
//!
//! Sale de `/sys/class/dmi/id` (lo que la BIOS dice de sí misma) y de los dispositivos PCI. Los
//! números de serie necesitan root y son datos privados: no se leen.

mod chipset;
mod dmi;

use cpuw_pci::{Device, Names};
use std::path::Path;

/// El primer dispositivo PCI de todos es siempre este puente.
const HOST_BRIDGE: &str = "0000:00:00.0";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    /// `ASUSTeK COMPUTER INC.`
    pub maker: Option<String>,
    /// `TUF GAMING X570-PLUS (WI-FI)`. En las notebooks, el modelo del equipo.
    pub model: Option<String>,
    /// `Rev X.0x`
    pub version: Option<String>,
    /// `X570`, si el nombre de la placa lo dice.
    pub chipset: Option<String>,
    /// El nombre del chipset en la lista PCI: `Matisse Switch Upstream`.
    pub chipset_device: Option<String>,
    /// El puente entre el procesador y el resto: `Renoir/Cezanne Root Complex`.
    pub host_bridge: Option<String>,
    pub bios: Bios,
    /// Es una notebook, una tablet o algo parecido.
    pub is_portable: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bios {
    /// `American Megatrends Inc.`
    pub maker: Option<String>,
    pub version: Option<String>,
    pub date: Option<Date>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

/// Lee la placa madre. `root` es `/`, o una carpeta de prueba.
pub fn read(root: &Path) -> Board {
    let (maker, model) = dmi::maker_and_model(root);
    let devices = cpuw_pci::devices(root);
    let names = Names::load(root, &devices);
    let chipset_device = chipset::device(root, &devices)
        .and_then(|device| names.device(device.vendor, device.device));
    // En Intel, el nombre PCI suele decir el chipset aunque la placa no lo diga.
    let chipset = model
        .as_deref()
        .and_then(chipset::named_in)
        .or_else(|| chipset_device.and_then(chipset::named_in));

    Board {
        maker,
        model,
        version: dmi::field(root, "board_version"),
        chipset: chipset.map(str::to_string),
        chipset_device: chipset_device.map(str::to_string),
        host_bridge: host_bridge(&devices, &names),
        bios: dmi::bios(root),
        is_portable: dmi::is_portable(root),
    }
}

fn host_bridge(devices: &[Device], names: &Names) -> Option<String> {
    let bridge = devices
        .iter()
        .find(|device| device.address == HOST_BRIDGE)?;
    match names.device(bridge.vendor, bridge.device) {
        Some(name) => Some(name.to_string()),
        // El procesador es más nuevo que la lista de nombres. Con los números se lo puede buscar.
        None => Some(format!("{:04x}:{:04x}", bridge.vendor, bridge.device)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_root_is_an_empty_board() {
        assert_eq!(read(Path::new("/no/existe")), Board::default());
    }
}
