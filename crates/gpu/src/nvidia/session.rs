//! Lo que cambia en una placa NVIDIA: la mide con las bibliotecas del driver.

use super::{has_driver, is_this_machine, to_watts};
use crate::nvapi::Nvapi;
use crate::{Limit, Sample};
use cpuw_pci::Device;
use nvml_wrapper::Nvml;
use nvml_wrapper::bitmasks::device::ThrottleReasons;
use nvml_wrapper::enum_wrappers::device::{Clock, TemperatureSensor};
use std::path::Path;

/// Las bibliotecas del driver, abiertas entre una medición y la siguiente: abrirlas tarda más que
/// medir.
pub struct Session {
    /// Falso al leer una carpeta de prueba.
    enabled: bool,
    nvml: Option<Nvml>,
    nvapi: Option<Nvapi>,
    /// NVAPI no abrió: no se vuelve a intentar.
    nvapi_failed: bool,
}

impl Session {
    pub fn new(root: &Path) -> Self {
        Self {
            enabled: is_this_machine(root),
            nvml: None,
            nvapi: None,
            nvapi_failed: false,
        }
    }

    /// Mide una placa que está despierta. Abre lo que haga falta.
    pub fn sample(&mut self, device: &Device, unofficial: bool) -> Sample {
        if !self.enabled || !has_driver(device) {
            return Sample::default();
        }
        let Some(mut sample) = self.sample_nvml(&device.address) else {
            return Sample::default();
        };
        if unofficial {
            self.add_unofficial(&device.address, &mut sample);
        }
        sample
    }

    /// Si la placa no contesta, NVML queda cerrada y la próxima vez se abre de nuevo.
    fn sample_nvml(&mut self, address: &str) -> Option<Sample> {
        let nvml = self.nvml.take().or_else(|| Nvml::init().ok())?;
        let sample = measure(&nvml, address)?;
        self.nvml = Some(nvml);
        Some(sample)
    }

    fn add_unofficial(&mut self, address: &str, sample: &mut Sample) {
        if self.nvapi.is_none() && !self.nvapi_failed {
            self.nvapi = Nvapi::load();
            self.nvapi_failed = self.nvapi.is_none();
        }
        let Some(nvapi) = &self.nvapi else {
            return;
        };
        let readings = nvapi.read(address);
        sample.hotspot = readings.hotspot;
        sample.memory_temperature = readings.memory_temperature;
        sample.voltage = readings.voltage;
    }

    /// Suelta las placas, para que se puedan dormir.
    pub fn close(&mut self) {
        self.nvapi = None;
        self.nvml = None;
    }
}

/// Todo lo que da NVML. Falta a propósito el tráfico de PCI Express: esa sola pregunta tarda 44 ms.
fn measure(nvml: &Nvml, address: &str) -> Option<Sample> {
    let card = nvml.device_by_pci_bus_id(address).ok()?;
    let clock = |which: Clock| card.clock_info(which).ok().map(f64::from);
    let utilization = card.utilization_rates().ok();
    let encoder = card.encoder_utilization().ok();
    let decoder = card.decoder_utilization().ok();
    let temperature = card.temperature(TemperatureSensor::Gpu);
    let state = card.performance_state().ok();
    // La versión `strict` falla si aparece un motivo nuevo. La otra lo ignora y parecería que nada la
    // limita.
    let reasons = card.current_throttle_reasons_strict();
    Some(Sample {
        core_clock: clock(Clock::Graphics),
        memory_clock: clock(Clock::Memory),
        usage: utilization.as_ref().map(|usage| f64::from(usage.gpu)),
        memory_controller: utilization.as_ref().map(|usage| f64::from(usage.memory)),
        encoder: encoder.map(|encoder| f64::from(encoder.utilization)),
        decoder: decoder.map(|decoder| f64::from(decoder.utilization)),
        memory_used: card.memory_info().ok().map(|memory| memory.used as f64),
        temperature: temperature.ok().map(f64::from),
        power: card.power_usage().ok().map(to_watts),
        // Solo el primer ventilador: cada uno tarda más de 2 ms, y suelen girar juntos.
        fan: card.fan_speed(0).ok().map(f64::from),
        performance_state: state.and_then(|state| performance_state(state.as_c())),
        limit: reasons.ok().map(limit),
        ..Sample::default()
    })
}

/// Van de 0 a 15. NVML dice 32 cuando no lo sabe.
fn performance_state(number: u32) -> Option<u8> {
    let number = u8::try_from(number).ok()?;
    (number <= 15).then_some(number)
}

/// Puede haber varios motivos a la vez. Se elige el que más conviene saber.
fn limit(reasons: ThrottleReasons) -> Limit {
    use ThrottleReasons as Reason;
    let temperature = Reason::HW_THERMAL_SLOWDOWN | Reason::SW_THERMAL_SLOWDOWN;
    let hardware = Reason::HW_SLOWDOWN | Reason::HW_POWER_BRAKE_SLOWDOWN;
    let settings =
        Reason::APPLICATIONS_CLOCKS_SETTING | Reason::SYNC_BOOST | Reason::DISPLAY_CLOCK_SETTING;

    if reasons.intersects(temperature) {
        Limit::Temperature
    } else if reasons.intersects(hardware) {
        Limit::Hardware
    } else if reasons.intersects(Reason::SW_POWER_CAP) {
        Limit::Power
    } else if reasons.intersects(settings) {
        Limit::Settings
    } else if reasons.intersects(Reason::GPU_IDLE) {
        Limit::Idle
    } else {
        Limit::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_performance_state_is_none() {
        assert_eq!(performance_state(8), Some(8));
        assert_eq!(performance_state(32), None);
    }

    #[test]
    fn the_most_important_reason_wins() {
        use ThrottleReasons as Reason;
        assert_eq!(limit(Reason::NONE), Limit::None);
        assert_eq!(limit(Reason::GPU_IDLE), Limit::Idle);
        assert_eq!(
            limit(Reason::GPU_IDLE | Reason::SYNC_BOOST),
            Limit::Settings
        );
        assert_eq!(limit(Reason::SW_POWER_CAP), Limit::Power);
        let hot = Reason::SW_POWER_CAP | Reason::HW_SLOWDOWN | Reason::HW_THERMAL_SLOWDOWN;
        assert_eq!(limit(hot), Limit::Temperature);
    }
}
