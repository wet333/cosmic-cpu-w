//! El consumo del procesador, del contador de energía RAPL.
//!
//! Desde 2020 el kernel solo se lo muestra a root: leído muy rápido permite robar claves (PLATYPUS).
//! La app no pide permisos ni los cambia. Si alguien ya se los dio, muestra los vatios.

use std::fs;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Power {
    /// Este equipo no tiene el contador.
    #[default]
    Unsupported,
    /// Existe, pero hace falta ser root.
    NeedsRoot,
    /// Se puede leer, pero todavía no hay dos lecturas para comparar.
    Measuring,
    Watts(f64),
}

/// Las carpetas con el contador de cada procesador físico. La carpeta se llama `intel-rapl` también
/// en los AMD. `intel-rapl-mmio` es otra forma de leer el mismo contador: sumarla daría el doble.
pub fn package_zones(root: &Path) -> Vec<PathBuf> {
    let mut zones = cpuw_sysfs::entries(root.join("sys/class/powercap"));
    zones.retain(|zone| cpuw_sysfs::name(zone).starts_with("intel-rapl:") && is_package(zone));
    zones
}

/// `package-0` es todo el procesador. Las otras son partes de él: `core`, `uncore`, `dram`.
fn is_package(zone: &Path) -> bool {
    cpuw_sysfs::text(zone.join("name")).is_some_and(|name| name.starts_with("package-"))
}

/// Mide el consumo de todos los procesadores físicos.
pub struct PowerMeter {
    counters: Vec<Counter>,
}

impl PowerMeter {
    pub fn new(root: &Path) -> Self {
        let zones = package_zones(root);
        Self {
            counters: zones.into_iter().map(Counter::new).collect(),
        }
    }

    pub fn sample(&mut self) -> Power {
        let powers: Vec<Power> = self.counters.iter_mut().map(Counter::sample).collect();
        sum(&powers)
    }
}

/// La suma, o lo que impide sumar: con un procesador sin leer, el total sería falso.
fn sum(powers: &[Power]) -> Power {
    let mut total = 0.0;
    for power in powers {
        match power {
            Power::Watts(watts) => total += watts,
            missing => return *missing,
        }
    }
    if powers.is_empty() {
        return Power::Unsupported;
    }
    Power::Watts(total)
}

/// Un contador que suma microjoules y, al llegar a `max_energy`, vuelve a empezar de cero.
struct Counter {
    file: PathBuf,
    max_energy: Option<u64>,
    before: Option<(Instant, u64)>,
}

impl Counter {
    fn new(zone: PathBuf) -> Self {
        Self {
            file: zone.join("energy_uj"),
            max_energy: cpuw_sysfs::number(zone.join("max_energy_range_uj")),
            before: None,
        }
    }

    fn sample(&mut self) -> Power {
        // No usa `cpuw_sysfs`: aquí importa por qué falló la lectura.
        let text = match fs::read_to_string(&self.file) {
            Ok(text) => text,
            Err(error) => return why_not(&error),
        };
        let Ok(energy) = text.trim().parse() else {
            return Power::Unsupported;
        };
        let now = Instant::now();
        let Some((then, before)) = self.before.replace((now, energy)) else {
            return Power::Measuring;
        };
        let seconds = now.duration_since(then).as_secs_f64();
        match spent(before, energy, self.max_energy) {
            Some(microjoules) if seconds > 0.0 => {
                Power::Watts(microjoules as f64 / 1_000_000.0 / seconds)
            }
            _ => Power::Measuring,
        }
    }
}

fn why_not(error: &Error) -> Power {
    match error.kind() {
        ErrorKind::PermissionDenied => Power::NeedsRoot,
        _ => Power::Unsupported,
    }
}

/// La energía gastada entre dos lecturas, contando la vuelta a cero.
fn spent(before: u64, now: u64, max_energy: Option<u64>) -> Option<u64> {
    if now >= before {
        return Some(now - before);
    }
    Some(max_energy?.checked_sub(before)? + now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn energy_survives_the_counter_going_back_to_zero() {
        assert_eq!(spent(100, 350, Some(1000)), Some(250));
        assert_eq!(spent(900, 50, Some(1000)), Some(150));
    }

    #[test]
    fn energy_is_unknown_if_the_counter_went_back_and_its_maximum_is_not_known() {
        assert_eq!(spent(900, 50, None), None);
        assert_eq!(spent(900, 50, Some(500)), None);
    }

    #[test]
    fn permission_denied_means_root_is_needed() {
        assert_eq!(
            why_not(&ErrorKind::PermissionDenied.into()),
            Power::NeedsRoot
        );
        assert_eq!(why_not(&ErrorKind::NotFound.into()), Power::Unsupported);
    }

    #[test]
    fn several_processors_are_added() {
        assert_eq!(
            sum(&[Power::Watts(40.0), Power::Watts(2.5)]),
            Power::Watts(42.5)
        );
        assert_eq!(
            sum(&[Power::Watts(40.0), Power::NeedsRoot]),
            Power::NeedsRoot
        );
        assert_eq!(sum(&[]), Power::Unsupported);
    }
}
