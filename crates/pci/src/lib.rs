//! Los dispositivos PCI del equipo: cuáles hay, a qué velocidad están conectados y cómo se llaman.
//!
//! Todo sale de `/sys/bus/pci/devices` y nada necesita root. Los nombres salen de `pci.ids`, la lista
//! pública que ya trae el sistema ([`Names`]).

mod link;
mod names;

pub use link::Link;
pub use names::Names;

use std::fs;
use std::path::{Path, PathBuf};

const DEVICES: &str = "sys/bus/pci/devices";

/// Un dispositivo PCI.
#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    /// Su carpeta en `/sys`.
    pub path: PathBuf,
    /// Dónde está conectado: `0000:01:00.0`.
    pub address: String,
    /// Qué es, según el estándar PCI: `0x030000` es una placa de video.
    pub class: u32,
    pub vendor: u16,
    pub device: u16,
    /// Quién armó la placa (MSI, ASUS…), que no suele ser quien hizo el chip. 0 si no lo dice: pasa
    /// en los puentes internos.
    pub subsystem_vendor: u16,
    pub subsystem_device: u16,
    pub revision: u8,
    /// El driver del kernel que lo maneja.
    pub driver: Option<String>,
    /// Es la placa de video con la que arranca el equipo.
    pub boot_vga: bool,
}

/// Todos los dispositivos PCI, ordenados por dirección. `root` es `/`, o una carpeta de prueba.
pub fn devices(root: &Path) -> Vec<Device> {
    cpuw_sysfs::entries(root.join(DEVICES))
        .into_iter()
        .filter_map(read_device)
        .collect()
}

/// `None` si no dice qué es: sin eso no hay nada para mostrar.
fn read_device(path: PathBuf) -> Option<Device> {
    let number = |file: &str| cpuw_sysfs::hex(path.join(file));
    let id = |file: &str| u16::try_from(number(file)?).ok();
    Some(Device {
        address: cpuw_sysfs::name(&path).to_string(),
        class: number("class")?,
        vendor: id("vendor")?,
        device: id("device")?,
        // El kernel siempre publica estos tres, y él mismo escribe 0 cuando el dispositivo no los da.
        subsystem_vendor: id("subsystem_vendor").unwrap_or(0),
        subsystem_device: id("subsystem_device").unwrap_or(0),
        revision: number("revision")
            .and_then(|n| u8::try_from(n).ok())
            .unwrap_or(0),
        driver: driver(&path),
        boot_vga: number("boot_vga") == Some(1),
        path,
    })
}

/// `driver` es un enlace a la carpeta del driver, que lleva su nombre.
fn driver(device: &Path) -> Option<String> {
    let folder = fs::read_link(device.join("driver")).ok()?;
    Some(cpuw_sysfs::name(&folder).to_string())
}

impl Device {
    /// Es una placa de video (también las «3D controller» de las notebooks, que no tienen salida de
    /// video propia).
    pub fn is_display(&self) -> bool {
        self.class >> 16 == 0x03
    }

    /// Está despierto. Leer ciertos archivos de una placa de video dormida la despierta y gasta
    /// batería: hay que preguntar esto antes. No despierta nada.
    pub fn is_awake(&self) -> bool {
        let status = cpuw_sysfs::text(self.path.join("power/runtime_status"));
        // `unsupported` es un dispositivo que nunca se duerme.
        matches!(status.as_deref(), None | Some("active" | "unsupported"))
    }

    /// La conexión de ahora. En reposo baja sola para ahorrar energía. `None` si está dormido, o si es
    /// la placa de video integrada en el procesador.
    pub fn link(&self) -> Option<Link> {
        self.link_from("current_link_speed", "current_link_width")
    }

    /// La mejor conexión que admite este dispositivo. `None` si está dormido: no cambia nunca, pero
    /// en los kernels nuevos leerla también lo despierta.
    pub fn max_link(&self) -> Option<Link> {
        self.link_from("max_link_speed", "max_link_width")
    }

    fn link_from(&self, speed: &str, width: &str) -> Option<Link> {
        if !self.is_awake() || link::is_inside_processor(self) {
            return None;
        }
        let folder = link::folder(self);
        let speed = cpuw_sysfs::text(folder.join(speed))?;
        let width = cpuw_sysfs::text(folder.join(width))?;
        Link::parse(&speed, &width)
    }

    /// El puerto del procesador (o del chipset) del que cuelga este dispositivo.
    /// `None` si no cuelga de ninguno, como los puertos mismos o una placa de video integrada.
    pub fn root_port(&self, root: &Path) -> Option<Device> {
        if link::is_inside_processor(self) {
            return None;
        }
        // En `bus/pci/devices` están todos juntos. La carpeta verdadera está dentro de la del puerto.
        let folder = fs::canonicalize(&self.path).ok()?;
        let address = root_port_address(&folder)?;
        read_device(root.join(DEVICES).join(address))
    }
}

/// La dirección del puerto en `…/pci0000:00/0000:00:01.1/0000:01:00.0`: la primera después de
/// `pci0000:00`. `None` si es el mismo dispositivo.
fn root_port_address(device: &Path) -> Option<&str> {
    let port = device
        .ancestors()
        .find(|folder| folder.parent().is_some_and(is_root_bus))?;
    (port != device).then(|| cpuw_sysfs::name(port))
}

/// `pci0000:00`, la carpeta de todo lo que está conectado directo al procesador.
fn is_root_bus(folder: &Path) -> bool {
    let name = cpuw_sysfs::name(folder);
    name.starts_with("pci") && name.contains(':')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_port_is_the_first_device_after_the_root_bus() {
        let gpu = Path::new("/sys/devices/pci0000:00/0000:00:01.1/0000:01:00.0");
        assert_eq!(root_port_address(gpu), Some("0000:00:01.1"));

        // Un disco que cuelga del chipset pasa por varios puentes.
        let disk = "/sys/devices/pci0000:00/0000:00:01.2/0000:02:00.0/0000:03:01.0/0000:04:00.0";
        assert_eq!(root_port_address(Path::new(disk)), Some("0000:00:01.2"));
    }

    #[test]
    fn a_device_on_the_root_bus_has_no_root_port() {
        let bridge = Path::new("/sys/devices/pci0000:00/0000:00:00.0");
        assert_eq!(root_port_address(bridge), None);
        assert_eq!(root_port_address(Path::new("/sys/bus/pci/devices")), None);
    }

    #[test]
    fn a_missing_folder_has_no_devices() {
        assert!(devices(Path::new("/no/existe")).is_empty());
    }
}
