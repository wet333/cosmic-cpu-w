//! Los núcleos, y qué hilos tiene cada uno.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Topology {
    /// Cuántos procesadores físicos hay.
    pub sockets: usize,
    /// Los núcleos en orden. El hilo 6 puede ser el hermano del 0: por eso se agrupa por núcleo.
    pub cores: Vec<Core>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Core {
    /// Su número para el kernel, sin repetidos. En los Intel híbridos hay saltos (0, 4, 8…), y es el que
    /// usa su chip de sensores para nombrar cada temperatura.
    pub number: usize,
    pub kind: CoreKind,
    /// Los números de CPU que usa Linux para los hilos de este núcleo: `[0, 6]`.
    pub threads: Vec<usize>,
}

/// En los procesadores híbridos no todos los núcleos son iguales.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CoreKind {
    /// Todos los núcleos son iguales.
    #[default]
    Standard,
    /// Los rápidos (P-cores).
    Performance,
    /// Los que ahorran energía (E-cores).
    Efficient,
    /// Los de muy bajo consumo (LP E-cores).
    LowPower,
}

impl Topology {
    pub fn threads(&self) -> usize {
        self.cores.iter().map(|core| core.threads.len()).sum()
    }

    /// Todas las CPUs, núcleo por núcleo: 0, 6, 1, 7…
    pub(crate) fn cpus(&self) -> impl Iterator<Item = usize> {
        self.cores
            .iter()
            .flat_map(|core| core.threads.iter().copied())
    }
}

pub fn read(root: &Path) -> Topology {
    let hybrid = Hybrid::read(root);
    let mut sockets = BTreeSet::new();
    let mut cores = Vec::new();
    for cpu in cpu_list(root.join("sys/devices/system/cpu/online")) {
        let dir = root.join(format!("sys/devices/system/cpu/cpu{cpu}/topology"));
        sockets.extend(cpuw_sysfs::text(dir.join("physical_package_id")));

        let threads = cpu_list(dir.join("core_cpus_list"));
        // Cada hilo repite la lista de su núcleo: solo cuenta la del primero.
        if threads.first() == Some(&cpu) {
            cores.push(Core {
                number: cpuw_sysfs::number(dir.join("core_id")).unwrap_or(cores.len()),
                kind: hybrid.kind(cpu),
                threads,
            });
        }
    }
    make_numbers_unique(&mut cores);
    Topology {
        sockets: sockets.len(),
        cores,
    }
}

/// Con dos procesadores, cada uno empieza a contar de cero. Ahí se usa la posición.
fn make_numbers_unique(cores: &mut [Core]) {
    let numbers: BTreeSet<usize> = cores.iter().map(|core| core.number).collect();
    if numbers.len() < cores.len() {
        for (position, core) in cores.iter_mut().enumerate() {
            core.number = position;
        }
    }
}

fn cpu_list(path: PathBuf) -> Vec<usize> {
    let text = cpuw_sysfs::text(path).unwrap_or_default();
    cpuw_sysfs::parse_list(&text)
}

/// Las CPUs de cada clase en los Intel híbridos. En los demás, el kernel no crea estas carpetas y
/// las tres listas quedan vacías.
struct Hybrid {
    performance: Vec<usize>,
    efficient: Vec<usize>,
    low_power: Vec<usize>,
}

impl Hybrid {
    fn read(root: &Path) -> Self {
        Self {
            performance: cpu_list(root.join("sys/devices/cpu_core/cpus")),
            efficient: cpu_list(root.join("sys/devices/cpu_atom/cpus")),
            low_power: cpu_list(root.join("sys/devices/cpu_lowpower/cpus")),
        }
    }

    fn kind(&self, cpu: usize) -> CoreKind {
        if self.performance.contains(&cpu) {
            CoreKind::Performance
        } else if self.efficient.contains(&cpu) {
            CoreKind::Efficient
        } else if self.low_power.contains(&cpu) {
            CoreKind::LowPower
        } else {
            CoreKind::Standard
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hybrid_cores_are_told_apart_by_the_kernel_lists() {
        let hybrid = Hybrid {
            performance: vec![0, 1],
            efficient: vec![2, 3],
            low_power: vec![4],
        };
        let kinds: Vec<_> = (0..5).map(|cpu| hybrid.kind(cpu)).collect();
        assert_eq!(
            kinds,
            [
                CoreKind::Performance,
                CoreKind::Performance,
                CoreKind::Efficient,
                CoreKind::Efficient,
                CoreKind::LowPower,
            ]
        );
    }

    #[test]
    fn without_kernel_lists_every_core_is_standard() {
        assert_eq!(
            Hybrid::read(Path::new("/no/existe")).kind(0),
            CoreKind::Standard
        );
    }

    #[test]
    fn core_numbers_keep_their_gaps_unless_they_repeat() {
        let fix = |numbers: &[usize]| {
            let core = |number: &usize| Core {
                number: *number,
                kind: CoreKind::Standard,
                threads: Vec::new(),
            };
            let mut cores: Vec<Core> = numbers.iter().map(core).collect();
            make_numbers_unique(&mut cores);
            cores.iter().map(|core| core.number).collect::<Vec<_>>()
        };
        assert_eq!(fix(&[0, 4, 8]), [0, 4, 8]);
        assert_eq!(fix(&[0, 1, 0, 1]), [0, 1, 2, 3]);
    }

    #[test]
    fn a_missing_folder_gives_an_empty_topology() {
        assert_eq!(read(Path::new("/no/existe")), Topology::default());
    }
}
