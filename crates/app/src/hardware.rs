//! Lo que no cambia mientras la app está abierta: junta lo que informa cada crate de hardware.

use cpuw_board::Board;
use cpuw_cpu::Cpu;
use cpuw_gpu::Gpu;
use cpuw_hwmon::missing::{self, MissingDriver};
use cpuw_memory::Memory;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Hardware {
    pub cpu: Cpu,
    pub board: Board,
    pub memory: Memory,
    pub gpus: Vec<Gpu>,
    /// Los drivers de sensores que faltan cargar.
    pub missing_drivers: Vec<MissingDriver>,
    pub system: System,
}

#[derive(Clone, Debug, Default)]
pub struct System {
    /// `Pop!_OS 24.04 LTS`
    pub name: Option<String>,
    /// `7.3.9-76070309-generic`
    pub kernel: Option<String>,
}

impl Hardware {
    /// Lee todo menos el SPD de la memoria, que es lento: ver [`Memory::read_spd`].
    pub fn read(root: &Path) -> Self {
        let system = System::read(root);
        let kernel = system.kernel.as_deref().unwrap_or_default();
        Self {
            cpu: cpuw_cpu::read(root),
            board: cpuw_board::read(root),
            memory: cpuw_memory::read(root),
            gpus: cpuw_gpu::read(root),
            missing_drivers: missing::drivers(root, kernel),
            system,
        }
    }

    /// `None` en los sistemas que no dicen cuál es, como algunos contenedores.
    pub fn cpu_name(&self) -> Option<&str> {
        Some(self.cpu.name.as_str()).filter(|name| !name.is_empty())
    }

    /// La principal: ver [`Gpu::primary`].
    pub fn main_gpu(&self) -> Option<&Gpu> {
        self.gpus.iter().find(|gpu| gpu.primary)
    }
}

impl System {
    fn read(root: &Path) -> Self {
        Self {
            name: cpuw_sysfs::text(root.join("etc/os-release"))
                .and_then(|text| parse_pretty_name(&text)),
            kernel: cpuw_sysfs::text(root.join("proc/sys/kernel/osrelease")),
        }
    }
}

fn parse_pretty_name(os_release: &str) -> Option<String> {
    let value = os_release
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))?;
    Some(value.trim_matches('"').to_string())
}

/// De dónde se lee el equipo: `/`, o la carpeta que diga `CPUW_SYSROOT`.
///
/// Sirve para abrir la app con los datos de otra máquina (`CPUW_SYSROOT=fixtures/ryzen-5600g`).
pub fn root() -> PathBuf {
    std::env::var_os("CPUW_SYSROOT").map_or_else(|| PathBuf::from("/"), PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distribution_name_has_no_quotes() {
        let text = "NAME=\"Pop!_OS\"\nPRETTY_NAME=\"Pop!_OS 24.04 LTS\"\nID=pop";
        assert_eq!(parse_pretty_name(text).unwrap(), "Pop!_OS 24.04 LTS");
        assert_eq!(parse_pretty_name("NAME=x"), None);
    }
}
