//! Sensores que el equipo tiene pero no se ven, porque nadie cargó su driver.
//!
//! La app solo lo cuenta y muestra el comando. Nunca carga un driver por su cuenta.

use crate::Chip;
use std::fs;
use std::path::Path;

/// El fabricante, escrito como lo compara el driver nct6775.
const ASUS: &str = "ASUSTeK COMPUTER INC.";

/// Las interfaces del firmware de ASUS por las que nct6775 llega al chip de sensores. Sin una de
/// ellas, el kernel no lo deja usar los puertos y cargarlo no sirve.
const ASUS_INTERFACES: [&str; 2] = ["ASUSWMI", "AsusMbSwInterface"];

/// Los drivers de placas de video. Sus ventiladores no son los de la placa madre.
const GRAPHICS_DRIVERS: [&str; 5] = ["amdgpu", "radeon", "nouveau", "i915", "xe"];

/// Un driver del kernel que está instalado, serviría en este equipo y no está cargado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingDriver {
    /// Ventiladores y voltajes de las placas madre ASUS con chip Nuvoton.
    Nct6775,
    /// La temperatura de los discos SATA.
    Drivetemp,
}

impl MissingDriver {
    /// Cómo se llama el módulo del kernel.
    pub fn module(self) -> &'static str {
        match self {
            Self::Nct6775 => "nct6775",
            Self::Drivetemp => "drivetemp",
        }
    }

    /// Alguien lo cargó con la app abierta: sus sensores ya están entre los que se leyeron.
    pub fn is_working(self, chips: &[Chip]) -> bool {
        let name = match self {
            // Pone el nombre del chip que encontró: `nct6798`, `nct6775`…
            Self::Nct6775 => "nct",
            Self::Drivetemp => "drivetemp",
        };
        chips.iter().any(|chip| chip.name.starts_with(name))
    }
}

/// Los drivers que faltan en este equipo. `kernel` es la versión que está corriendo (`uname -r`).
pub fn drivers(root: &Path, kernel: &str) -> Vec<MissingDriver> {
    let mut missing = Vec::new();
    if has_asus_interface(root) && !has_board_fans(root) {
        missing.push(MissingDriver::Nct6775);
    }
    if has_sata_disk(root) {
        missing.push(MissingDriver::Drivetemp);
    }
    missing.retain(|driver| {
        !is_loaded(root, driver.module()) && is_installed(root, kernel, driver.module())
    });
    missing
}

fn has_asus_interface(root: &Path) -> bool {
    let vendor = cpuw_sysfs::text(root.join("sys/class/dmi/id/board_vendor"));
    if vendor.as_deref() != Some(ASUS) {
        return false;
    }
    cpuw_sysfs::entries(root.join("sys/bus/acpi/devices"))
        .iter()
        // Las interfaces WMI, de cualquier fabricante, se llaman `PNP0C14:00`, `PNP0C14:01`…
        .filter(|device| cpuw_sysfs::name(device).starts_with("PNP0C14"))
        .filter_map(|device| cpuw_sysfs::text(device.join("uid")))
        .any(|uid| ASUS_INTERFACES.contains(&uid.as_str()))
}

/// Si ya se ve algún ventilador, otro driver se ocupa de la placa. No lee ningún sensor, así no
/// despierta a ningún dispositivo.
fn has_board_fans(root: &Path) -> bool {
    cpuw_sysfs::entries(root.join("sys/class/hwmon"))
        .iter()
        .filter(|chip| !is_graphics_card(chip))
        .flat_map(cpuw_sysfs::entries)
        .any(|file| is_fan(cpuw_sysfs::name(&file)))
}

fn is_graphics_card(chip: &Path) -> bool {
    let driver = cpuw_sysfs::text(chip.join("name"));
    driver.is_some_and(|driver| GRAPHICS_DRIVERS.contains(&driver.as_str()))
}

fn is_fan(file: &str) -> bool {
    file.starts_with("fan") && file.ends_with("_input")
}

fn has_sata_disk(root: &Path) -> bool {
    cpuw_sysfs::entries(root.join("sys/block"))
        .iter()
        .filter(|disk| cpuw_sysfs::name(disk).starts_with("sd"))
        .filter_map(|disk| fs::read_link(disk).ok())
        .any(|device| goes_through_ata(&device))
}

/// Los discos USB también se llaman `sda`. Los SATA cuelgan de un puerto `ata3`.
fn goes_through_ata(device: &Path) -> bool {
    device
        .iter()
        .filter_map(|part| part.to_str()?.strip_prefix("ata"))
        .any(|port| port.parse::<u32>().is_ok())
}

fn is_loaded(root: &Path, module: &str) -> bool {
    root.join("sys/module").join(module).exists()
}

fn is_installed(root: &Path, kernel: &str, module: &str) -> bool {
    let list = root.join("lib/modules").join(kernel).join("modules.dep");
    cpuw_sysfs::text(list).is_some_and(|list| lists_module(&list, module))
}

/// Cada línea es `ruta/del/modulo.ko: los que necesita`. Puede estar comprimido: `.ko.zst`, `.ko.xz`.
fn lists_module(modules_dep: &str, module: &str) -> bool {
    modules_dep.lines().any(|line| {
        let path = line.split(':').next().unwrap_or("");
        let file = path.rsplit('/').next().unwrap_or("");
        file.strip_prefix(module)
            .is_some_and(|extension| extension.starts_with(".ko"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_root::TestRoot;

    const KERNEL: &str = "7.0.0-test";
    const MODULES_DEP: &str = "kernel/drivers/hwmon/drivetemp.ko.zst:\n\
        kernel/drivers/hwmon/nct6775.ko.zst: kernel/drivers/hwmon/nct6775-core.ko.zst\n";

    /// Un equipo al que le faltan los dos drivers.
    fn root_with_both_missing(test: &str) -> TestRoot {
        let root = TestRoot::new(test);
        root.write("sys/class/dmi/id/board_vendor", ASUS);
        root.write("sys/bus/acpi/devices/PNP0C14:01/uid", "ASUSWMI");
        root.link("sys/block/sda", "../devices/ata1/host0/block/sda");
        root.write(&format!("lib/modules/{KERNEL}/modules.dep"), MODULES_DEP);
        root
    }

    #[test]
    fn both_drivers_are_missing() {
        let root = root_with_both_missing("both");
        assert_eq!(
            drivers(root.path(), KERNEL),
            [MissingDriver::Nct6775, MissingDriver::Drivetemp]
        );
    }

    #[test]
    fn a_loaded_driver_is_not_missing() {
        let root = root_with_both_missing("loaded");
        root.write("sys/module/nct6775/refcnt", "0");
        root.write("sys/module/drivetemp/refcnt", "0");
        assert!(drivers(root.path(), KERNEL).is_empty());
    }

    #[test]
    fn a_driver_that_is_not_installed_is_not_suggested() {
        let root = root_with_both_missing("not-installed");
        assert!(drivers(root.path(), "6.0.0-other").is_empty());
    }

    #[test]
    fn nct6775_is_not_suggested_when_there_are_fans() {
        let root = root_with_both_missing("fans");
        root.write("sys/class/hwmon/hwmon0/fan1_input", "900");
        assert_eq!(drivers(root.path(), KERNEL), [MissingDriver::Drivetemp]);
    }

    #[test]
    fn the_fan_of_a_graphics_card_does_not_count() {
        let root = root_with_both_missing("graphics-fan");
        root.write("sys/class/hwmon/hwmon0/name", "amdgpu");
        root.write("sys/class/hwmon/hwmon0/fan1_input", "900");
        assert!(drivers(root.path(), KERNEL).contains(&MissingDriver::Nct6775));
    }

    #[test]
    fn nct6775_is_only_for_asus_boards_with_their_interface() {
        let other_vendor = root_with_both_missing("vendor");
        other_vendor.write("sys/class/dmi/id/board_vendor", "Gigabyte");
        assert_eq!(
            drivers(other_vendor.path(), KERNEL),
            [MissingDriver::Drivetemp]
        );

        let no_interface = root_with_both_missing("interface");
        no_interface.write("sys/bus/acpi/devices/PNP0C14:01/uid", "AWW");
        assert_eq!(
            drivers(no_interface.path(), KERNEL),
            [MissingDriver::Drivetemp]
        );
    }

    #[test]
    fn usb_disks_are_not_sata() {
        let sata = "../devices/pci0000:00/0000:08:00.0/ata3/host2/target2:0:0/2:0:0:0/block/sda";
        let usb = "../devices/pci0000:00/0000:0a:00.3/usb6/6-1/6-1:1.0/host6/block/sdc";
        assert!(goes_through_ata(Path::new(sata)));
        assert!(!goes_through_ata(Path::new(usb)));
    }

    #[test]
    fn modules_are_found_by_their_exact_name() {
        assert!(lists_module(MODULES_DEP, "drivetemp"));
        assert!(lists_module("kernel/drivers/hwmon/nct6775.ko:", "nct6775"));
        // Aparece solo como dependencia de otro, o con otro nombre parecido.
        assert!(!lists_module(MODULES_DEP, "nct6775-core"));
        assert!(!lists_module("a/nct6775-core.ko.zst:", "nct6775"));
    }
}
