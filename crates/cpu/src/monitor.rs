//! Lo que cambia todo el tiempo: uso, frecuencias y consumo.

use crate::identity::{self, Vendor};
use crate::power::PowerMeter;
use crate::usage::{self, Stat};
use crate::{Core, Power, Topology, clocks, topology};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Mide el procesador. Guarda la lectura anterior, porque el uso es una diferencia entre dos.
pub struct Monitor {
    root: PathBuf,
    vendor: Option<Vendor>,
    topology: Topology,
    /// No cambia mientras la app está abierta: se calcula una sola vez.
    bus: Option<f64>,
    power: PowerMeter,
    /// Vacía hasta la primera medición.
    previous: Stat,
}

/// Una medición. Un dato que no se pudo leer es `None`, y nunca un cero de mentira.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample {
    /// El uso total, de 0 a 100. `None` en la primera medición.
    pub usage: Option<f64>,
    /// La frecuencia del núcleo más rápido, en MHz. No es un promedio: un núcleo en reposo informa su
    /// mínimo configurado, no su frecuencia real.
    pub clock: Option<f64>,
    /// El reloj base real, en MHz (cerca de 100). `clock / bus` es el multiplicador.
    pub bus: Option<f64>,
    pub multiplier: Option<f64>,
    pub power: Power,
    /// En el mismo orden que `Topology::cores`.
    pub cores: Vec<CoreSample>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CoreSample {
    /// En MHz: la del hilo más rápido del núcleo.
    pub clock: Option<f64>,
    /// En el mismo orden que `Core::threads`.
    pub threads: Vec<ThreadSample>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThreadSample {
    /// El número de CPU que usa Linux.
    pub cpu: usize,
    /// De 0 a 100.
    pub usage: Option<f64>,
}

impl Monitor {
    pub fn new(root: &Path) -> Self {
        let identity = identity::read(root);
        Self {
            root: root.to_path_buf(),
            vendor: identity.vendor,
            topology: topology::read(root),
            bus: clocks::read_bus(root, &identity),
            power: PowerMeter::new(root),
            previous: Stat::new(),
        }
    }

    pub fn sample(&mut self) -> Sample {
        let clocks = clocks::read(&self.root, &self.topology);
        let stat = usage::read(&self.root);

        let mut cores = Vec::new();
        for core in &self.topology.cores {
            cores.push(core_sample(core, &clocks, &self.previous, &stat));
        }
        let clock = fastest(cores.iter().map(|core| core.clock));
        let sample = Sample {
            usage: usage::percent("cpu", &self.previous, &stat),
            clock,
            bus: self.bus,
            multiplier: clock.and_then(|mhz| clocks::multiplier(self.vendor, mhz, self.bus)),
            power: self.power.sample(),
            cores,
        };
        self.previous = stat;
        sample
    }
}

fn core_sample(core: &Core, clocks: &HashMap<usize, f64>, before: &Stat, now: &Stat) -> CoreSample {
    let mut threads = Vec::new();
    for &cpu in &core.threads {
        let usage = usage::percent(&format!("cpu{cpu}"), before, now);
        threads.push(ThreadSample { cpu, usage });
    }
    CoreSample {
        clock: fastest(core.threads.iter().map(|cpu| clocks.get(cpu).copied())),
        threads,
    }
}

/// La mayor de las que se pudieron leer.
fn fastest(clocks: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    clocks.flatten().reduce(f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CoreKind;

    #[test]
    fn each_thread_gets_its_own_usage_and_the_core_gets_the_fastest_clock() {
        let core = Core {
            number: 0,
            kind: CoreKind::Standard,
            threads: vec![0, 6],
        };
        let clocks = HashMap::from([(0, 800.0), (1, 4400.0), (6, 3600.0)]);
        let before = usage::parse("cpu0 0 0 0 0 0\ncpu6 0 0 0 0 0");
        let now = usage::parse("cpu0 25 0 0 75 0\ncpu6 75 0 0 25 0");

        let sample = core_sample(&core, &clocks, &before, &now);

        assert_eq!(sample.clock, Some(3600.0));
        let threads: Vec<_> = sample.threads.iter().map(|t| (t.cpu, t.usage)).collect();
        assert_eq!(threads, [(0, Some(25.0)), (6, Some(75.0))]);
    }

    #[test]
    fn a_core_without_readings_has_no_numbers_instead_of_zeros() {
        let core = Core {
            number: 0,
            kind: CoreKind::Standard,
            threads: vec![3],
        };
        let sample = core_sample(&core, &HashMap::new(), &Stat::new(), &Stat::new());
        assert_eq!(sample.clock, None);
        assert_eq!(sample.threads[0].usage, None);
    }
}
