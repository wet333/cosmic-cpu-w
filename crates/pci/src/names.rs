//! Los nombres de fabricantes y dispositivos, de `/usr/share/misc/pci.ids`.

use crate::Device;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Dónde está la lista: Debian y Ubuntu usan la primera; Fedora y Arch, la segunda.
const FILES: [&str; 2] = ["usr/share/misc/pci.ids", "usr/share/hwdata/pci.ids"];

/// Los nombres que hacen falta, ya buscados: el archivo tiene decenas de miles.
#[derive(Clone, Debug, Default)]
pub struct Names {
    vendors: HashMap<u16, String>,
    /// Por fabricante y dispositivo: dos fabricantes pueden usar el mismo número.
    devices: HashMap<(u16, u16), String>,
}

impl Names {
    /// Busca en `pci.ids` los nombres de `devices`. Si el archivo no está, no hay nombres.
    pub fn load(root: &Path, devices: &[Device]) -> Self {
        for file in FILES {
            if let Some(text) = cpuw_sysfs::text(root.join(file)) {
                return parse(&text, devices);
            }
        }
        Self::default()
    }

    /// `Micro-Star International Co., Ltd. [MSI]`.
    pub fn vendor(&self, vendor: u16) -> Option<&str> {
        self.vendors.get(&vendor).map(String::as_str)
    }

    /// `GA102 [GeForce RTX 3090]`.
    pub fn device(&self, vendor: u16, device: u16) -> Option<&str> {
        self.devices.get(&(vendor, device)).map(String::as_str)
    }
}

/// Recorre la lista una sola vez y guarda solo los nombres de `devices`.
///
/// Los dispositivos van debajo de su fabricante, con una tabulación. Con dos van las placas
/// armadas por otros, que no se usan:
///
/// ```text
/// 10de  NVIDIA Corporation
///     2204  GA102 [GeForce RTX 3090]
///         1462 3881  MSI RTX 3090 VENTUS 3X OC
/// ```
fn parse(text: &str, devices: &[Device]) -> Names {
    let wanted_vendors: HashSet<u16> = devices
        .iter()
        .flat_map(|device| [device.vendor, device.subsystem_vendor])
        .collect();
    let wanted_devices: HashSet<(u16, u16)> = devices
        .iter()
        .map(|device| (device.vendor, device.device))
        .collect();

    let mut names = Names::default();
    // El fabricante de los dispositivos que se están leyendo.
    let mut vendor = None;
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') || line.starts_with("\t\t") {
            continue;
        }
        if let Some(line) = line.strip_prefix('\t') {
            if let (Some(vendor), Some((device, name))) = (vendor, entry(line))
                && wanted_devices.contains(&(vendor, device))
            {
                names.devices.insert((vendor, device), name.to_string());
            }
            continue;
        }
        // Al final hay una lista de clases (`C 03  Display controller`). No tiene un número de
        // fabricante, así que `vendor` queda vacío y se ignora entera.
        vendor = None;
        if let Some((id, name)) = entry(line)
            && wanted_vendors.contains(&id)
        {
            names.vendors.insert(id, name.to_string());
            vendor = Some(id);
        }
    }
    names
}

/// Un renglón: el número en hexadecimal, dos espacios y el nombre.
fn entry(line: &str) -> Option<(u16, &str)> {
    let (id, name) = line.split_once("  ")?;
    Some((u16::from_str_radix(id, 16).ok()?, name.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const LIST: &str = "\
# List of PCI ID's

1002  Advanced Micro Devices, Inc. [AMD/ATI]
\t2204  Same number as the NVIDIA one
10de  NVIDIA Corporation
# A comment does not end the list of a vendor
\t2203  GA102 [GeForce RTX 3090 Ti]
\t2204  GA102 [GeForce RTX 3090]
\t\t1462 3881  MSI RTX 3090 VENTUS 3X OC
1462  Micro-Star International Co., Ltd. [MSI]
\t2204  Same number, listed under MSI

C 03  Display controller
\t00  VGA compatible controller
";

    fn rtx_3090() -> Device {
        Device {
            path: PathBuf::new(),
            address: "0000:01:00.0".to_string(),
            class: 0x030000,
            vendor: 0x10de,
            device: 0x2204,
            subsystem_vendor: 0x1462,
            subsystem_device: 0x3881,
            revision: 0xa1,
            driver: None,
            boot_vga: true,
        }
    }

    #[test]
    fn chip_and_board_maker_have_names() {
        let names = parse(LIST, &[rtx_3090()]);
        assert_eq!(names.vendor(0x10de), Some("NVIDIA Corporation"));
        assert_eq!(
            names.vendor(0x1462),
            Some("Micro-Star International Co., Ltd. [MSI]")
        );
        assert_eq!(
            names.device(0x10de, 0x2204),
            Some("GA102 [GeForce RTX 3090]")
        );
    }

    #[test]
    fn only_the_wanted_names_are_kept() {
        let names = parse(LIST, &[rtx_3090()]);
        assert_eq!(names.vendor(0x1002), None);
        assert_eq!(names.vendors.len(), 2);
        assert_eq!(names.devices.len(), 1);
    }

    #[test]
    fn the_list_of_classes_is_not_a_vendor() {
        let mut device = rtx_3090();
        (device.vendor, device.device) = (0x1462, 0x0000);
        let names = parse(LIST, &[device]);
        assert!(names.devices.is_empty());
    }

    #[test]
    fn without_the_file_there_are_no_names() {
        let names = Names::load(Path::new("/no/existe"), &[rtx_3090()]);
        assert_eq!(names.vendor(0x10de), None);
        assert_eq!(names.device(0x10de, 0x2204), None);
    }
}
