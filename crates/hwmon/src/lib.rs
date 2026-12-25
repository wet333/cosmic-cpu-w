//! Los sensores que el kernel publica en `/sys/class/hwmon`: temperaturas, ventiladores, voltajes,
//! potencias y corrientes.
//!
//! Es genérico a propósito: no hay código por chip. Un driver nuevo (una placa madre, un disco, un
//! módulo de RAM) aparece solo en la lista, con los nombres que le pone el kernel.
//!
//! [`missing`] dice qué sensores tiene el equipo que no se ven porque falta cargar un driver.

mod cpu;
pub mod missing;
mod sensor;
#[cfg(test)]
mod test_root;

use std::fs;
use std::path::Path;

/// Un chip con sensores.
#[derive(Clone, Debug, PartialEq)]
pub struct Chip {
    /// No cambia entre arranques, a diferencia del número de `hwmonN`: `k10temp-0000:00:18.3`.
    pub id: String,
    /// El nombre del driver: `k10temp`, `nvme`, `nct6798`…
    pub name: String,
    /// El modelo del dispositivo, si lo dice: `Samsung SSD 980 1TB`.
    pub model: Option<String>,
    pub sensors: Vec<Sensor>,
}

impl Chip {
    /// El dispositivo en el que está: `nvme0`, `0000:00:18.3`. Los chips virtuales no tienen.
    pub fn device(&self) -> Option<&str> {
        self.id.strip_prefix(&self.name)?.strip_prefix('-')
    }
}

/// Un sensor de un chip, con su lectura.
#[derive(Clone, Debug, PartialEq)]
pub struct Sensor {
    /// El nombre del archivo, sin `_input`: `temp1`, `fan2`, `in0`.
    pub key: String,
    /// El nombre que le pone el driver: `Tctl`, `Composite`. Muchos no tienen.
    pub label: Option<String>,
    pub kind: Kind,
    /// En °C, rpm, V, W o A, según [`Sensor::kind`]. `None` si esta vez no se pudo leer, o si es una
    /// temperatura imposible: una entrada sin nada conectado.
    pub value: Option<f64>,
    /// Hasta dónde puede llegar una temperatura, en °C, según el fabricante. Muchos no lo dicen.
    pub limit: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Temperature,
    Fan,
    Voltage,
    Power,
    Current,
}

/// Lee todos los chips que tienen algún sensor. Los dispositivos dormidos no se tocan.
///
/// `skip` son las direcciones PCI de los que tampoco hay que tocar aunque estén despiertos: leer a
/// cada rato una placa de video que no se usa no la deja dormirse.
pub fn read(root: &Path, skip: &[String]) -> Vec<Chip> {
    cpuw_sysfs::entries(root.join("sys/class/hwmon"))
        .iter()
        .filter(|dir| !is_asleep(dir))
        .filter(|dir| device(dir).is_none_or(|device| !skip.contains(&device)))
        .filter_map(|dir| read_chip(dir))
        .collect()
}

/// Leer un sensor de un dispositivo dormido, como una placa de video sin uso, lo despierta.
fn is_asleep(dir: &Path) -> bool {
    let status = cpuw_sysfs::text(dir.join("device/power/runtime_status"));
    status.as_deref() == Some("suspended")
}

/// El dispositivo del chip: `0000:01:00.0`, `nvme0`. Los chips virtuales no tienen.
fn device(dir: &Path) -> Option<String> {
    let folder = fs::canonicalize(dir.join("device")).ok()?;
    Some(cpuw_sysfs::name(&folder).to_string())
}

/// `None` si el chip no tiene sensores: algunos drivers, como `asus`, publican una carpeta vacía.
fn read_chip(dir: &Path) -> Option<Chip> {
    let sensors = sensor::read_all(dir);
    if sensors.is_empty() {
        return None;
    }
    let name = cpuw_sysfs::text(dir.join("name"))?;
    Some(Chip {
        id: chip_id(&name, dir),
        model: cpuw_sysfs::text(dir.join("device/model")),
        name,
        sensors,
    })
}

/// El nombre más el dispositivo, para distinguir dos chips iguales: `nvme-nvme0` y `nvme-nvme1`.
fn chip_id(name: &str, dir: &Path) -> String {
    match device(dir) {
        Some(device) => format!("{name}-{device}"),
        None => name.to_string(),
    }
}

/// La temperatura del procesador, entre todo lo que se leyó.
///
/// Se elige por el nombre del driver y del sensor. «La primera que aparezca» no sirve: en algunos
/// equipos es la de la placa Wi-Fi. Con dos procesadores, es la del más caliente.
pub fn cpu_temperature(chips: &[Chip]) -> Option<&Sensor> {
    let sensors = cpu::find(chips).into_iter().map(|(_, sensor)| sensor);
    sensors.reduce(|a, b| if b.value > a.value { b } else { a })
}

/// El chip de sensores del procesador. Con dos procesadores, el del primero.
pub fn cpu_chip(chips: &[Chip]) -> Option<&Chip> {
    cpu::find(chips).first().map(|(chip, _)| *chip)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_root::TestRoot;

    #[test]
    fn two_chips_of_the_same_model_have_different_ids() {
        let root = TestRoot::new("same-model");
        for number in 0..2 {
            let hwmon = format!("sys/class/hwmon/hwmon{number}");
            root.write(&format!("sys/devices/nvme{number}/model"), "Disk");
            root.write(&format!("{hwmon}/name"), "nvme");
            root.write(&format!("{hwmon}/temp1_input"), "40000");
            root.link(
                &format!("{hwmon}/device"),
                &format!("../../../devices/nvme{number}"),
            );
        }

        let chips = read(root.path(), &[]);
        let ids: Vec<&str> = chips.iter().map(|chip| chip.id.as_str()).collect();
        assert_eq!(ids, ["nvme-nvme0", "nvme-nvme1"]);
        assert_eq!(chips[1].device(), Some("nvme1"));

        let chips = read(root.path(), &["nvme0".to_string()]);
        assert_eq!(chips.len(), 1);
        assert_eq!(chips[0].id, "nvme-nvme1");
    }

    #[test]
    fn sleeping_devices_are_skipped() {
        let root = TestRoot::new("asleep");
        root.write("sys/class/hwmon/hwmon0/name", "amdgpu");
        root.write("sys/class/hwmon/hwmon0/temp1_input", "40000");
        root.write(
            "sys/class/hwmon/hwmon0/device/power/runtime_status",
            "suspended",
        );
        assert!(read(root.path(), &[]).is_empty());

        root.write(
            "sys/class/hwmon/hwmon0/device/power/runtime_status",
            "active",
        );
        assert_eq!(read(root.path(), &[]).len(), 1);
    }

    #[test]
    fn a_machine_without_sensors_is_an_empty_list() {
        assert!(read(Path::new("/no/existe"), &[]).is_empty());
    }
}
