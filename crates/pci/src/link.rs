//! La conexión PCI Express: cuántas líneas y a qué velocidad.

use crate::{Device, is_root_bus};
use std::fs;
use std::path::PathBuf;

/// Una conexión PCI Express.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    /// La velocidad de cada línea, en GT/s: 2.5, 5, 8, 16, 32 o 64.
    pub speed: f32,
    /// Cuántas líneas usa: 16 es «x16».
    pub width: u8,
}

/// Lo que escribe el kernel cuando no sabe cuántas líneas hay (`PCIE_LNK_WIDTH_UNKNOWN`).
const UNKNOWN_WIDTH: u8 = 255;

/// El fabricante de las placas Radeon.
const ATI: u16 = 0x1002;
/// El fabricante de los procesadores AMD.
const AMD: u32 = 0x1022;

impl Link {
    /// La generación de PCI Express de esa velocidad: 8 GT/s es la 3.
    pub fn generation(self) -> Option<u8> {
        match self.speed {
            2.5 => Some(1),
            5.0 => Some(2),
            8.0 => Some(3),
            16.0 => Some(4),
            32.0 => Some(5),
            64.0 => Some(6),
            _ => None,
        }
    }

    /// Entiende los textos de `/sys`: `16.0 GT/s PCIe` y `16`. Un puerto sin nada conectado dice
    /// `Unknown` o 0 líneas.
    pub(crate) fn parse(speed: &str, width: &str) -> Option<Self> {
        let speed = speed.split_whitespace().next()?.parse().ok()?;
        let width = width.trim().parse().ok()?;
        if width == 0 || width == UNKNOWN_WIDTH {
            return None;
        }
        Some(Self { speed, width })
    }
}

/// Es la Radeon que viene adentro de un procesador AMD.
///
/// Cuelga de un puente interno que dice ser un PCI Express x16, pero no hay ninguna ranura. Se la
/// reconoce porque comparte ese puente con otras partes del procesador, como sus puertos USB.
pub(crate) fn is_inside_processor(device: &Device) -> bool {
    if device.vendor != ATI {
        return false;
    }
    let Ok(folder) = fs::canonicalize(&device.path) else {
        return false;
    };
    let siblings = folder.parent().map(cpuw_sysfs::entries).unwrap_or_default();
    siblings
        .iter()
        .any(|sibling| cpuw_sysfs::hex(sibling.join("vendor")) == Some(AMD))
}

/// La carpeta que tiene la conexión de un dispositivo con el equipo. Casi siempre es la suya.
///
/// Las Radeon nuevas traen un switch propio, y el chip cuelga de él: lo que dice el chip es la conexión
/// de adentro de la placa. La de la ranura es la del puente de más afuera.
pub(crate) fn folder(device: &Device) -> PathBuf {
    if device.vendor != ATI {
        return device.path.clone();
    }
    let Ok(mut folder) = fs::canonicalize(&device.path) else {
        return device.path.clone();
    };
    while let Some(parent) = folder.parent() {
        let is_inside_the_card = cpuw_sysfs::hex(parent.join("vendor")) == Some(u32::from(ATI));
        // Los puertos de algunas placas madre viejas también son de ATI.
        let is_root_port = parent.parent().is_some_and(is_root_bus);
        if !is_inside_the_card || is_root_port {
            break;
        }
        folder = parent.to_path_buf();
    }
    folder
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn link(speed: f32, width: u8) -> Option<Link> {
        Some(Link { speed, width })
    }

    #[test]
    fn speed_and_width_come_from_the_kernel_text() {
        assert_eq!(Link::parse("16.0 GT/s PCIe\n", "16\n"), link(16.0, 16));
        // Los kernels viejos lo escriben sin decimales.
        assert_eq!(Link::parse("8 GT/s", "4"), link(8.0, 4));
    }

    #[test]
    fn a_port_with_nothing_connected_has_no_link() {
        assert_eq!(Link::parse("Unknown", "16"), None);
        assert_eq!(Link::parse("2.5 GT/s PCIe", "0"), None);
        assert_eq!(Link::parse("2.5 GT/s PCIe", "255"), None);
        assert_eq!(Link::parse("", ""), None);
    }

    fn write_device(folder: &Path, vendor: &str, width: &str) {
        fs::create_dir_all(folder).unwrap();
        let files = [
            ("class", "0x030000"),
            ("vendor", vendor),
            ("device", "0x73ff"),
            ("max_link_speed", "16.0 GT/s PCIe"),
            ("max_link_width", width),
        ];
        for (name, text) in files {
            fs::write(folder.join(name), text).unwrap();
        }
    }

    /// La lista de `/sys/bus/pci/devices` son enlaces a las carpetas verdaderas.
    fn list_device(root: &Path, folder: &str) {
        let list = root.join("sys/bus/pci/devices");
        fs::create_dir_all(&list).unwrap();
        let address = folder.rsplit('/').next().unwrap();
        let target = format!("../../../devices/pci0000:00/{folder}");
        std::os::unix::fs::symlink(target, list.join(address)).unwrap();
    }

    fn test_folder(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("cpuw-pci-{name}-{}", std::process::id()))
    }

    #[test]
    fn a_radeon_inside_the_processor_has_no_link() {
        let root = test_folder("integrated");
        let bridge = root.join("sys/devices/pci0000:00/0000:00:08.1");
        write_device(&bridge, "0x1022", "16");
        write_device(&bridge.join("0000:0a:00.0"), "0x1002", "16");
        list_device(&root, "0000:00:08.1");
        list_device(&root, "0000:00:08.1/0000:0a:00.0");
        // Sola parece una placa puesta en una ranura.
        let radeon = || crate::devices(&root).pop().unwrap();
        assert!(radeon().max_link().is_some() && radeon().root_port(&root).is_some());

        write_device(&bridge.join("0000:0a:00.3"), "0x1022", "16");
        let integrated = radeon();
        let answers = (integrated.max_link(), integrated.root_port(&root));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(answers, (None, None));
    }

    #[test]
    fn the_link_of_a_radeon_is_the_one_of_its_own_switch() {
        let root = test_folder("switch");
        let port = root.join("sys/devices/pci0000:00/0000:00:01.1");
        let upstream = port.join("0000:01:00.0");
        let downstream = upstream.join("0000:02:00.0");
        write_device(&port, "0x1022", "16");
        write_device(&upstream, "0x1002", "8");
        write_device(&downstream, "0x1002", "16");
        write_device(&downstream.join("0000:03:00.0"), "0x1002", "16");
        list_device(&root, "0000:00:01.1/0000:01:00.0/0000:02:00.0/0000:03:00.0");

        let max_link = crate::devices(&root)[0].max_link();
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(max_link, link(16.0, 8));
    }

    #[test]
    fn each_speed_has_its_generation() {
        let generation = |speed| Link { speed, width: 1 }.generation();
        let known = [2.5, 5.0, 8.0, 16.0, 32.0, 64.0].map(generation);
        assert_eq!(known, [1, 2, 3, 4, 5, 6].map(Some));
        assert_eq!(generation(3.0), None);
    }
}
