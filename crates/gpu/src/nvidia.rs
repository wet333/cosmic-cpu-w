//! NVIDIA, con NVML: la biblioteca oficial del driver. Acá está lo que no cambia; las mediciones, en
//! `nvidia/session.rs`.
//!
//! Abrir NVML ya despierta a la placa, antes de preguntarle nada: por eso quien llama comprueba
//! primero que tenga el driver y que ya esté despierta.
//!
//! Cada placa contesta lo que puede: es normal que varias preguntas fallen, y cada una falla sola.

mod session;

pub use session::Session;

use crate::{Answer, Details, Status};
use cpuw_pci::Device;
use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::{Clock, TemperatureThreshold};
use nvml_wrapper::enums::device::DeviceArchitecture;
use nvml_wrapper::error::NvmlError;
use std::path::Path;

pub const VENDOR: u16 = 0x10de;

/// Los chips que en las GeForce siempre llevan memoria GDDR6X. Las placas profesionales, como la
/// RTX A6000, usan los mismos con otra memoria.
const GDDR6X_CHIPS: [&str; 2] = ["GA102", "AD102"];

/// Lo que no cambia. `chip` es el de `pci.ids`: NVML no lo dice.
pub fn read(root: &Path, device: &Device, chip: Option<&str>) -> Answer {
    if !is_this_machine(root) {
        return Answer::empty(Status::Ready);
    }
    let nvml = match Nvml::init() {
        Ok(nvml) => nvml,
        Err(error) => {
            tracing::warn!("no se pudo abrir NVML: {error}");
            return Answer::empty(status(&error));
        }
    };
    describe(&nvml, &device.address, chip).unwrap_or_else(|error| {
        tracing::warn!("NVML no encuentra la placa {}: {error}", device.address);
        Answer::empty(Status::Ready)
    })
}

/// Con otro driver (`nouveau`) o sin ninguno, NVML no funciona.
pub fn has_driver(device: &Device) -> bool {
    device.driver.as_deref() == Some("nvidia")
}

/// NVML no lee archivos: siempre habla de este equipo, no del de la carpeta de prueba.
fn is_this_machine(root: &Path) -> bool {
    root == Path::new("/")
}

fn status(error: &NvmlError) -> Status {
    match error {
        NvmlError::LibRmVersionMismatch => Status::NeedsRestart,
        _ => Status::NoDriver,
    }
}

fn describe(nvml: &Nvml, address: &str, chip: Option<&str>) -> Result<Answer, NvmlError> {
    let card = nvml.device_by_pci_bus_id(address)?;
    let name = card.name().ok();
    let bus_width = card.memory_bus_width().ok();
    let max_memory_clock = card.max_clock_info(Clock::Memory).ok();
    let max_temperature = card.temperature_threshold(TemperatureThreshold::GpuMax);
    // Con otra memoria la cuenta no está comprobada, y NVML no dice cuál tiene la placa.
    let bandwidth = if has_gddr6x(name.as_deref(), chip) {
        gddr6x_bandwidth(max_memory_clock, bus_width)
    } else {
        None
    };
    let details = Details {
        architecture: card.architecture().ok().and_then(architecture),
        shaders: card.num_cores().ok(),
        driver_version: nvml.sys_driver_version().ok(),
        vbios: card.vbios_version().ok(),
        memory: card.memory_info().ok().map(|memory| memory.total),
        bus_width,
        bandwidth,
        power_limit: card.enforced_power_limit().ok().map(to_watts),
        max_temperature: max_temperature.ok().map(f64::from),
        max_core_clock: card.max_clock_info(Clock::Graphics).ok(),
        max_memory_clock,
    };
    Ok(Answer {
        name,
        details,
        status: Status::Ready,
    })
}

fn architecture(architecture: DeviceArchitecture) -> Option<String> {
    let name = match architecture {
        DeviceArchitecture::Kepler => "Kepler",
        DeviceArchitecture::Maxwell => "Maxwell",
        DeviceArchitecture::Pascal => "Pascal",
        DeviceArchitecture::Volta => "Volta",
        DeviceArchitecture::Turing => "Turing",
        DeviceArchitecture::Ampere => "Ampere",
        DeviceArchitecture::Ada => "Ada Lovelace",
        DeviceArchitecture::Hopper => "Hopper",
        DeviceArchitecture::Blackwell => "Blackwell",
        DeviceArchitecture::Unknown => return None,
    };
    Some(name.to_string())
}

fn has_gddr6x(name: Option<&str>, chip: Option<&str>) -> bool {
    let is_geforce = name.is_some_and(|name| name.contains("GeForce"));
    is_geforce && chip.is_some_and(|chip| GDDR6X_CHIPS.contains(&chip))
}

/// En GB/s, con el reloj en MHz y el bus en bits. Los datos van al doble del reloj que informa NVML.
fn gddr6x_bandwidth(clock: Option<u32>, bus_width: Option<u32>) -> Option<f64> {
    let megabits_per_bit_of_bus = f64::from(clock?) * 2.0;
    Some(megabits_per_bit_of_bus * f64::from(bus_width?) / 8.0 / 1000.0)
}

/// NVML mide en milivatios.
fn to_watts(milliwatts: u32) -> f64 {
    f64::from(milliwatts) / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_updated_driver_needs_a_restart() {
        let restart = status(&NvmlError::LibRmVersionMismatch);
        assert_eq!(restart, Status::NeedsRestart);
        assert_eq!(status(&NvmlError::DriverNotLoaded), Status::NoDriver);
    }

    #[test]
    fn bandwidth_matches_the_official_numbers() {
        let bandwidth = |clock, bus| gddr6x_bandwidth(Some(clock), Some(bus)).map(f64::round);
        assert_eq!(bandwidth(9751, 384), Some(936.0)); // RTX 3090
        assert_eq!(bandwidth(9501, 320), Some(760.0)); // RTX 3080
    }

    #[test]
    fn only_some_cards_have_gddr6x_for_sure() {
        let geforce = Some("NVIDIA GeForce RTX 3090");
        assert!(has_gddr6x(geforce, Some("GA102")));
        assert!(!has_gddr6x(Some("NVIDIA RTX A6000"), Some("GA102")));
        assert!(!has_gddr6x(Some("NVIDIA GeForce RTX 3060"), Some("GA106")));
        assert!(!has_gddr6x(geforce, None));
    }
}
