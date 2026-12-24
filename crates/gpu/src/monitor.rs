//! Lo que cambia todo el tiempo.

use crate::{Link, displays, main_display, nvidia};
use cpuw_pci::Device;
use std::path::Path;

/// Mide las placas de video.
pub struct Monitor {
    /// No cambian mientras la app está abierta.
    displays: Vec<Device>,
    /// La dirección de la principal.
    main: Option<String>,
    nvidia: nvidia::Session,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// Medir también las placas secundarias. En las notebooks, medirlas puede impedir que se duerman:
    /// conviene solo mientras se están mirando.
    pub secondary: bool,
    /// Usar también los sensores no oficiales de NVIDIA (`nvapi.rs`).
    pub unofficial: bool,
}

/// Una medición. Lo que la placa no informa es `None`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample {
    /// De qué placa es: `Gpu::address`.
    pub address: String,
    /// La placa está dormida para ahorrar energía: no se le pregunta nada para no despertarla.
    pub asleep: bool,
    /// En MHz.
    pub core_clock: Option<f64>,
    pub memory_clock: Option<f64>,
    /// De 0 a 100.
    pub usage: Option<f64>,
    /// Cuánto tiempo está ocupado el controlador de memoria, de 0 a 100.
    pub memory_controller: Option<f64>,
    pub encoder: Option<f64>,
    pub decoder: Option<f64>,
    /// En bytes.
    pub memory_used: Option<f64>,
    /// En °C.
    pub temperature: Option<f64>,
    /// El punto más caliente del chip.
    pub hotspot: Option<f64>,
    pub memory_temperature: Option<f64>,
    /// En vatios.
    pub power: Option<f64>,
    /// En voltios.
    pub voltage: Option<f64>,
    /// De 0 a 100. En reposo puede ser 0: hay placas que apagan los ventiladores.
    pub fan: Option<f64>,
    /// `P0` es el máximo rendimiento y `P8` el reposo.
    pub performance_state: Option<u8>,
    /// Qué le impide ir más rápido.
    pub limit: Option<Limit>,
    pub link: Option<Link>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// Nada la limita.
    None,
    /// No necesita más velocidad.
    Idle,
    /// Llegó a su límite de potencia.
    Power,
    /// Llegó a su límite de temperatura.
    Temperature,
    /// La fuente o la placa le bajaron la velocidad.
    Hardware,
    /// Alguien le fijó la velocidad.
    Settings,
}

impl Monitor {
    pub fn new(root: &Path) -> Self {
        let displays = displays(root);
        Self {
            main: main_display(&displays).map(|display| display.address.clone()),
            displays,
            nvidia: nvidia::Session::new(root),
        }
    }

    /// Las direcciones de las placas que no son la principal.
    pub fn secondary(&self) -> Vec<String> {
        let addresses = self.displays.iter().map(|display| &display.address);
        addresses
            .filter(|address| self.main.as_ref() != Some(address))
            .cloned()
            .collect()
    }

    /// Una medición por placa. Con `secondary` apagado solo mide la principal.
    pub fn sample(&mut self, options: Options) -> Vec<Sample> {
        let mut samples = Vec::new();
        let mut uses_nvidia = false;
        for display in &self.displays {
            if !options.secondary && self.main.as_ref() != Some(&display.address) {
                continue;
            }
            if !display.is_awake() {
                samples.push(Sample::asleep(display));
                continue;
            }
            let details = match display.vendor {
                nvidia::VENDOR => {
                    uses_nvidia = true;
                    self.nvidia.sample(display, options.unofficial)
                }
                _ => Sample::default(),
            };
            samples.push(Sample {
                address: display.address.clone(),
                link: display.link(),
                ..details
            });
        }
        if !uses_nvidia {
            self.nvidia.close();
        }
        samples
    }
}

impl Sample {
    fn asleep(display: &Device) -> Self {
        Self {
            address: display.address.clone(),
            asleep: true,
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_root::TestRoot;

    const EVERYTHING: Options = Options {
        secondary: true,
        unofficial: true,
    };
    const ONLY_PRIMARY: Options = Options {
        secondary: false,
        unofficial: true,
    };

    /// Una notebook: la placa integrada maneja la pantalla y la NVIDIA está dormida.
    fn laptop(test: &str) -> TestRoot {
        let root = TestRoot::new(test);
        let nvidia = [
            ("vendor", "0x10de"),
            ("device", "0x2204"),
            ("power/runtime_status", "suspended"),
            ("current_link_speed", "2.5 GT/s PCIe"),
            ("current_link_width", "8"),
        ];
        let integrated = [
            ("vendor", "0x8086"),
            ("device", "0x46a6"),
            ("boot_vga", "1"),
        ];
        root.add_card("0000:01:00.0", &nvidia);
        root.add_card("0000:00:02.0", &integrated);
        root
    }

    #[test]
    fn a_sleeping_card_only_says_that_it_sleeps() {
        let root = laptop("asleep");
        let samples = Monitor::new(root.path()).sample(EVERYTHING);
        let asleep = Sample {
            address: "0000:01:00.0".to_string(),
            asleep: true,
            ..Sample::default()
        };
        assert_eq!(samples[1], asleep);
        assert!(!samples[0].asleep);
    }

    #[test]
    fn secondary_cards_are_optional() {
        let root = laptop("secondary");
        let mut monitor = Monitor::new(root.path());
        let samples = monitor.sample(ONLY_PRIMARY);
        assert_eq!(samples.len(), 1);
        assert_eq!(samples[0].address, "0000:00:02.0");
        assert_eq!(monitor.sample(EVERYTHING).len(), 2);
        assert_eq!(monitor.secondary(), ["0000:01:00.0"]);
    }
}
