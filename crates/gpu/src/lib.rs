//! Las placas de video: qué son ([`Gpu`]) y qué están haciendo ([`Monitor`]).
//!
//! La lista sale de los dispositivos PCI, así que aparece cualquier placa de cualquier marca. Los
//! detalles dependen de su driver:
//!
//! | Archivo | De qué se ocupa |
//! |---|---|
//! | `nvidia.rs` | NVIDIA, con NVML: la biblioteca oficial del driver, la misma de `nvidia-smi`. |
//! | `nvapi.rs` | Los tres sensores de NVIDIA que NVML no da. No es oficial; ver el archivo. |
//! | `rebar.rs` | Resizable BAR. |
//! | `naming.rs` | Los nombres para mostrar. |
//! | `findings.rs` | Lo que conviene revisar. |
//!
//! Para agregar AMD o Intel: un archivo que llene [`Details`] y [`Sample`], y su línea en `read_one`
//! (acá) y en `Monitor::sample`.

mod findings;
mod monitor;
mod naming;
mod nvapi;
mod nvidia;
mod rebar;
#[cfg(test)]
mod test_root;

pub use cpuw_pci::Link;
pub use findings::Finding;
pub use monitor::{Limit, Monitor, Options, Sample};
pub use rebar::ResizableBar;

use cpuw_pci::{Device, Names};
use std::path::Path;

/// Lo que no cambia de una placa de video.
#[derive(Clone, Debug, PartialEq)]
pub struct Gpu {
    /// Dónde está conectada: `0000:01:00.0`. Sirve para saber cuál es cuál.
    pub address: String,
    /// `NVIDIA GeForce RTX 3090`
    pub name: String,
    /// El chip: `GA102`.
    pub chip: Option<String>,
    /// Quién armó la placa: `MSI`.
    pub board_maker: Option<String>,
    /// `10DE:2204`
    pub device_id: String,
    pub revision: u8,
    /// El driver del kernel: `nvidia`, `amdgpu`, `i915`, `xe`…
    pub driver: Option<String>,
    /// Con la que arranca el equipo. Si ninguna lo dice, la primera.
    pub primary: bool,
    /// Está dentro del procesador: no usa ningún puerto del equipo.
    pub is_integrated: bool,
    /// Lo mejor que admite la placa.
    pub card_link: Option<Link>,
    /// Lo mejor que admite el puerto del equipo donde está puesta. No se sabe mientras el puerto duerme.
    pub system_link: Option<Link>,
    pub resizable_bar: Option<ResizableBar>,
    pub details: Details,
    pub status: Status,
}

/// Lo que solo sabe el driver de cada marca.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Details {
    /// `Ampere`
    pub architecture: Option<String>,
    /// Las unidades de cálculo (CUDA cores, stream processors…).
    pub shaders: Option<u32>,
    /// La versión del driver: `620.85.02`.
    pub driver_version: Option<String>,
    /// La versión de la BIOS de la placa.
    pub vbios: Option<String>,
    /// En bytes.
    pub memory: Option<u64>,
    /// En bits.
    pub bus_width: Option<u32>,
    /// En GB/s.
    pub bandwidth: Option<f64>,
    /// En vatios.
    pub power_limit: Option<f64>,
    /// En °C: a partir de acá la placa se frena sola.
    pub max_temperature: Option<f64>,
    /// En MHz.
    pub max_core_clock: Option<u32>,
    pub max_memory_clock: Option<u32>,
}

/// Si se pudo hablar con el driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ready,
    /// Estaba dormida cuando se leyó: hay que volver a llamar a [`read`] cuando despierte.
    Asleep,
    /// Todavía no hay código para los detalles de esta marca.
    Basic,
    /// Es NVIDIA, pero no se pudo usar su driver: no está, no abre, o la maneja otro (`nouveau`).
    NoDriver,
    /// El driver se actualizó y falta reiniciar.
    NeedsRestart,
}

/// Todas las placas de video. `root` es `/`, o una carpeta de prueba (sin los datos de NVML, que no
/// salen de un archivo).
pub fn read(root: &Path) -> Vec<Gpu> {
    let displays = displays(root);
    let names = Names::load(root, &displays);
    let main = main_display(&displays);
    displays
        .iter()
        .map(|display| read_one(root, display, &names, main == Some(display)))
        .collect()
}

fn displays(root: &Path) -> Vec<Device> {
    let mut devices = cpuw_pci::devices(root);
    devices.retain(Device::is_display);
    devices
}

fn main_display(displays: &[Device]) -> Option<&Device> {
    let boots = displays.iter().find(|display| display.boot_vga);
    boots.or(displays.first())
}

fn read_one(root: &Path, device: &Device, names: &Names, primary: bool) -> Gpu {
    let text = names.device(device.vendor, device.device);
    let chip = text.and_then(naming::chip);
    let device_id = format!("{:04X}:{:04X}", device.vendor, device.device);
    let answer = match device.vendor {
        nvidia::VENDOR if !nvidia::has_driver(device) => Answer::empty(Status::NoDriver),
        // Preguntarle algo la despertaría.
        _ if !device.is_awake() => Answer::empty(Status::Asleep),
        nvidia::VENDOR => nvidia::read(root, device, chip),
        _ => Answer::empty(Status::Basic),
    };
    let name = answer
        .name
        .or_else(|| text.map(|text| naming::model(text).to_string()))
        .unwrap_or_else(|| naming::unknown_model(device.vendor, &device_id));
    let port = device.root_port(root);
    Gpu {
        address: device.address.clone(),
        name,
        chip: chip.map(str::to_string),
        board_maker: names.vendor(device.subsystem_vendor).map(naming::company),
        device_id,
        revision: device.revision,
        driver: device.driver.clone(),
        primary,
        is_integrated: port.is_none(),
        card_link: device.max_link(),
        system_link: port.and_then(|port| port.max_link()),
        resizable_bar: rebar::read(device),
        details: answer.details,
        status: answer.status,
    }
}

/// Lo que contesta el driver de una marca.
struct Answer {
    name: Option<String>,
    details: Details,
    status: Status,
}

impl Answer {
    /// Cuando no se pudo preguntar.
    fn empty(status: Status) -> Self {
        Self {
            name: None,
            details: Details::default(),
            status,
        }
    }
}

impl Gpu {
    /// Lo que conviene revisar.
    pub fn findings(&self) -> Vec<Finding> {
        findings::all(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_root::TestRoot;

    const NVIDIA: [(&str, &str); 2] = [("vendor", "0x10de"), ("device", "0x2204")];
    const AMD: [(&str, &str); 2] = [("vendor", "0x1002"), ("device", "0x744c")];

    #[test]
    fn a_card_that_nobody_names_shows_its_numbers() {
        let root = TestRoot::new("no-names");
        root.add_card("0000:01:00.0", &NVIDIA);
        let gpus = read(root.path());
        assert_eq!(gpus[0].name, "NVIDIA GPU (10DE:2204)");
        assert_eq!(gpus[0].chip, None);
        assert_eq!(gpus[0].board_maker, None);
    }

    #[test]
    fn the_status_depends_on_the_brand_and_the_driver() {
        let root = TestRoot::new("status");
        root.add_card("0000:01:00.0", &NVIDIA);
        root.add_card("0000:02:00.0", &AMD);
        let status: Vec<Status> = read(root.path()).iter().map(|gpu| gpu.status).collect();
        assert_eq!(status, [Status::NoDriver, Status::Basic]);
    }

    #[test]
    fn a_sleeping_card_is_not_asked_anything() {
        let root = TestRoot::new("read-asleep");
        for (address, card) in [("0000:01:00.0", &NVIDIA), ("0000:03:00.0", &AMD)] {
            root.add_card(address, card);
            root.add_card(address, &[("power/runtime_status", "suspended")]);
        }
        let status: Vec<Status> = read(root.path()).iter().map(|gpu| gpu.status).collect();
        // Que a la NVIDIA le falta el driver se sabe sin despertarla.
        assert_eq!(status, [Status::NoDriver, Status::Asleep]);
    }

    #[test]
    fn the_primary_is_the_one_that_boots() {
        let root = TestRoot::new("primary");
        root.add_card("0000:01:00.0", &NVIDIA);
        root.add_card("0000:02:00.0", &AMD);
        let primary = || -> Vec<bool> { read(root.path()).iter().map(|gpu| gpu.primary).collect() };
        // Ninguna lo dice.
        assert_eq!(primary(), [true, false]);

        root.add_card("0000:02:00.0", &[("boot_vga", "1")]);
        assert_eq!(primary(), [false, true]);
    }

    #[test]
    fn amd_shows_its_memory_in_the_first_bar() {
        let root = TestRoot::new("amd-bar");
        root.add_card("0000:01:00.0", &AMD);
        let files = [
            ("resource", "0x7c00000000 0x7fffffffff 0x14220c"),
            ("resource0_resize", "0000000000007f00"),
        ];
        root.add_card("0000:01:00.0", &files);
        let bar = read(root.path())[0].resizable_bar.unwrap();
        assert_eq!(bar.current, 16 * 1024 * 1024 * 1024);
        assert!(bar.is_on());
    }

    #[test]
    fn a_machine_without_cards_is_an_empty_list() {
        assert!(read(Path::new("/no/existe")).is_empty());
    }
}
