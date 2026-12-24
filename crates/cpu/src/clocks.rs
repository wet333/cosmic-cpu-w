//! Las frecuencias de los núcleos y el reloj base.
//!
//! El kernel las da en kHz. Este crate usa siempre MHz.

use crate::Topology;
use crate::identity::{Identity, Vendor};
use std::collections::HashMap;
use std::path::Path;

/// La frecuencia actual de cada CPU, en MHz.
pub fn read(root: &Path, topology: &Topology) -> HashMap<usize, f64> {
    let mut clocks = HashMap::new();
    for cpu in topology.cpus() {
        if let Some(clock) = current(root, cpu) {
            clocks.insert(cpu, clock);
        }
    }
    if clocks.is_empty() {
        // Sin un controlador de frecuencia no existe la carpeta `cpufreq`.
        let cpuinfo = cpuw_sysfs::text(root.join("proc/cpuinfo")).unwrap_or_default();
        return parse_cpuinfo(&cpuinfo);
    }
    clocks
}

fn current(root: &Path, cpu: usize) -> Option<f64> {
    // El primero es siempre una medición. El segundo depende de cómo se compiló el kernel, pero es
    // el único que hay en los anteriores a 2025.
    cpufreq(root, cpu, "cpuinfo_avg_freq").or_else(|| cpufreq(root, cpu, "scaling_cur_freq"))
}

fn cpufreq(root: &Path, cpu: usize, file: &str) -> Option<f64> {
    let path = root.join(format!("sys/devices/system/cpu/cpu{cpu}/cpufreq/{file}"));
    let khz: u32 = cpuw_sysfs::number(path)?;
    // Un 0 es un controlador que no sabe la frecuencia, no un núcleo detenido.
    (khz > 0).then(|| f64::from(khz) / 1000.0)
}

/// El `cpu MHz` de cada bloque. La línea `processor` abre el bloque y dice de qué CPU es.
fn parse_cpuinfo(cpuinfo: &str) -> HashMap<usize, f64> {
    let mut clocks = HashMap::new();
    let mut cpu = None;
    for line in cpuinfo.lines() {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        match name.trim() {
            "processor" => cpu = value.trim().parse().ok(),
            "cpu MHz" => {
                if let (Some(cpu), Ok(clock)) = (cpu, value.trim().parse()) {
                    clocks.insert(cpu, clock);
                }
            }
            _ => {}
        }
    }
    clocks
}

/// La frecuencia mínima y la máxima entre todas las CPUs: no todos los núcleos llegan a la misma.
pub fn range(root: &Path, topology: &Topology) -> Option<(f64, f64)> {
    let all = |file| {
        topology
            .cpus()
            .filter_map(move |cpu| cpufreq(root, cpu, file))
    };
    let min = all("cpuinfo_min_freq").reduce(f64::min)?;
    let max = all("cpuinfo_max_freq").reduce(f64::max)?;
    Some((min, max))
}

/// Quién maneja la frecuencia: `amd-pstate-epp`.
pub fn driver(root: &Path) -> Option<String> {
    cpuw_sysfs::text(root.join("sys/devices/system/cpu/cpu0/cpufreq/scaling_driver"))
}

/// La preferencia entre energía y velocidad. Los controladores que no la tienen usan el `governor`,
/// que en los otros engaña: ahí `powersave` es lo normal y no quiere decir lento.
pub fn policy(root: &Path) -> Option<String> {
    let dir = root.join("sys/devices/system/cpu/cpu0/cpufreq");
    cpuw_sysfs::text(dir.join("energy_performance_preference"))
        .or_else(|| cpuw_sysfs::text(dir.join("scaling_governor")))
}

/// El reloj base real, en MHz. No cambia mientras la máquina está encendida.
///
/// Solo en AMD. En los Intel, el contador de tiempo sale de otro cristal y la cuenta de abajo da
/// 100,2 donde hay 100.
pub fn read_bus(root: &Path, identity: &Identity) -> Option<f64> {
    if identity.vendor != Some(Vendor::Amd) {
        return None;
    }
    let nominal =
        cpuw_sysfs::number(root.join("sys/devices/system/cpu/cpu0/acpi_cppc/nominal_freq"))?;
    bus(identity.bogomips?, nominal)
}

/// El contador de tiempo del procesador (TSC) avanza a «multiplicador nominal × reloj base», y
/// `bogomips` es el doble de su frecuencia. `nominal` es la frecuencia nominal en MHz (`3901`), que
/// solo sirve para saber el multiplicador: 39. Va de a cuartos: un 4500U tiene 23,75.
fn bus(bogomips: f64, nominal: f64) -> Option<f64> {
    let time_counter = bogomips / 2.0;
    let multiplier = round_to_quarter(nominal / 100.0);
    let bus = time_counter / multiplier;
    // Hay placas que informan mal la frecuencia nominal, o informan 0.
    (90.0..=110.0).contains(&bus).then_some(bus)
}

fn round_to_quarter(multiplier: f64) -> f64 {
    (multiplier * 4.0).round() / 4.0
}

/// Los AMD cambian de a cuartos y los Intel de a enteros. Redondear quita el ruido de la medición.
pub fn multiplier(vendor: Option<Vendor>, clock: f64, bus: Option<f64>) -> Option<f64> {
    match vendor? {
        Vendor::Amd => Some(round_to_quarter(clock / bus?)),
        // El reloj base de todos los Intel de la tabla es de 100 MHz.
        Vendor::Intel => Some((clock / 100.0).round()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bus_of_a_5600g_is_a_little_under_100() {
        let bus = bus(7785.58, 3901.0).unwrap();
        assert!((bus - 99.815).abs() < 0.001, "{bus}");
    }

    #[test]
    fn nominal_multiplier_can_have_quarters() {
        // Un 4500U: 2375 MHz de base, o sea 23,75 × 99,8.
        let bus = bus(4740.5, 2375.0).unwrap();
        assert!((bus - 99.8).abs() < 0.01, "{bus}");
    }

    #[test]
    fn bus_is_unknown_when_the_board_reports_a_wrong_nominal_clock() {
        assert_eq!(bus(7785.58, 0.0), None);
        assert_eq!(bus(7785.58, 2000.0), None);
    }

    #[test]
    fn amd_multiplier_moves_in_quarters_and_intel_in_units() {
        let amd = |clock| multiplier(Some(Vendor::Amd), clock, Some(99.81));
        assert_eq!(amd(4341.8), Some(43.5));
        assert_eq!(amd(4416.7), Some(44.25));
        assert_eq!(multiplier(Some(Vendor::Intel), 4988.0, None), Some(50.0));
    }

    #[test]
    fn multiplier_is_unknown_without_a_bus_or_a_known_vendor() {
        assert_eq!(multiplier(Some(Vendor::Amd), 4400.0, None), None);
        assert_eq!(multiplier(None, 4400.0, Some(100.0)), None);
    }

    #[test]
    fn cpuinfo_clocks_belong_to_the_block_they_are_in() {
        let clocks = parse_cpuinfo(
            "processor\t: 0\ncpu MHz\t\t: 4400.5\n\nprocessor\t: 7\ncpu MHz\t\t: 800.0\n",
        );
        assert_eq!(clocks, HashMap::from([(0, 4400.5), (7, 800.0)]));
    }
}
