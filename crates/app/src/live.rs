//! De una medición a la lista de sensores: qué nombre tiene cada uno, qué mide y a qué equipo
//! pertenece.
//!
//! Es el único lugar donde se juntan los sensores de los distintos crates. Para mostrar uno nuevo
//! alcanza con agregar su línea acá: el mínimo, el máximo y el informe salen solos.

use crate::fl;
use crate::hardware::Hardware;
use crate::sampler::Sample;
use cpuw_hwmon::{Chip, Kind};
use cpuw_sensors::{Quantity, SensorId};

/// Los sensores de una parte del equipo.
#[derive(Clone, Debug)]
pub struct Group {
    /// Sirve para recordar si está desplegado.
    pub device: String,
    pub title: String,
    pub sensors: Vec<Sensor>,
    /// Los que son muchos y parecidos (uno por núcleo): se muestran al desplegar.
    pub details: Vec<Sensor>,
}

impl Group {
    pub fn all(&self) -> impl Iterator<Item = &Sensor> {
        self.sensors.iter().chain(&self.details)
    }
}

#[derive(Clone, Debug)]
pub struct Sensor {
    pub id: SensorId,
    pub label: String,
    pub quantity: Quantity,
    pub value: Option<f64>,
}

/// Los sensores que se muestran también fuera de la página «Sensores».
pub mod ids {
    use cpuw_sensors::SensorId;

    pub const CPU: &str = "cpu";
    pub const MEMORY: &str = "memory";
    pub const USAGE: &str = "usage";
    pub const TEMPERATURE: &str = "temperature";

    pub fn cpu_usage() -> SensorId {
        SensorId::new(CPU, USAGE)
    }

    pub fn cpu_temperature() -> SensorId {
        SensorId::new(CPU, TEMPERATURE)
    }

    pub fn memory_usage() -> SensorId {
        SensorId::new(MEMORY, USAGE)
    }

    pub fn gpu_usage(address: &str) -> SensorId {
        SensorId::new(address, USAGE)
    }

    pub fn gpu_temperature(address: &str) -> SensorId {
        SensorId::new(address, TEMPERATURE)
    }
}

/// Todos los sensores de una medición.
pub fn groups(hardware: &Hardware, sample: &Sample) -> Vec<Group> {
    let mut groups = vec![cpu(hardware, sample), memory(sample)];
    groups.extend(sample.gpus.iter().map(|gpu| graphics(hardware, gpu)));
    let cpu_chip = cpuw_hwmon::cpu_chip(&sample.chips).map(|chip| chip.id.as_str());
    let others = sample
        .chips
        .iter()
        .filter(|chip| Some(chip.id.as_str()) != cpu_chip);
    groups.extend(others.map(|chip| other_chip(hardware, chip)));
    groups
}

/// Arma los sensores de un equipo sin repetir su nombre en cada línea.
struct Builder<'a> {
    device: &'a str,
    sensors: Vec<Sensor>,
}

impl<'a> Builder<'a> {
    fn new(device: &'a str) -> Self {
        Self {
            device,
            sensors: Vec::new(),
        }
    }

    fn add(&mut self, key: &str, label: String, quantity: Quantity, value: Option<f64>) {
        self.sensors.push(Sensor {
            id: SensorId::new(self.device, key),
            label,
            quantity,
            value,
        });
    }
}

fn cpu(hardware: &Hardware, sample: &Sample) -> Group {
    use Quantity::*;
    let mut main = Builder::new(ids::CPU);
    let temperature = cpuw_hwmon::cpu_temperature(&sample.chips);
    let value = temperature.and_then(|sensor| sensor.value);
    main.add(ids::TEMPERATURE, fl!("temperature"), Temperature, value);
    main.add(ids::USAGE, fl!("usage"), Percent, sample.cpu.usage);
    main.add("clock", fl!("cpu-clock"), Clock, sample.cpu.clock);
    if let cpuw_cpu::Power::Watts(watts) = sample.cpu.power {
        main.add("power", fl!("power"), Power, Some(watts));
    }

    let mut details = Builder::new(ids::CPU);
    // Lo demás que trae el chip: la temperatura de cada núcleo (Intel) o de cada chiplet (AMD).
    if let Some(chip) = cpuw_hwmon::cpu_chip(&sample.chips) {
        for sensor in &chip.sensors {
            if temperature.is_none_or(|main| main.key != sensor.key) {
                details.sensors.push(chip_sensor(ids::CPU, sensor));
            }
        }
    }
    let cores = hardware.cpu.topology.cores.iter().zip(&sample.cpu.cores);
    for (core, reading) in cores {
        let label = fl!("sensor-core-clock", number = core.number);
        let key = format!("core{}-clock", core.number);
        details.add(&key, label, Clock, reading.clock);
    }
    for thread in sample.cpu.cores.iter().flat_map(|core| &core.threads) {
        let label = fl!("sensor-thread-usage", number = thread.cpu);
        let key = format!("thread{}-usage", thread.cpu);
        details.add(&key, label, Percent, thread.usage);
    }
    Group {
        device: ids::CPU.into(),
        title: hardware
            .cpu_name()
            .map_or_else(|| fl!("page-cpu"), Into::into),
        sensors: main.sensors,
        details: details.sensors,
    }
}

fn memory(sample: &Sample) -> Group {
    use Quantity::*;
    let usage = sample.memory;
    let bytes = |get: fn(cpuw_memory::Usage) -> u64| usage.map(|usage| get(usage) as f64);
    let percent = usage
        .filter(|usage| usage.total > 0)
        .map(|usage| 100.0 * usage.used as f64 / usage.total as f64);

    let mut list = Builder::new(ids::MEMORY);
    list.add(ids::USAGE, fl!("usage"), Percent, percent);
    list.add("used", fl!("memory-used"), Size, bytes(|u| u.used));
    list.add(
        "available",
        fl!("memory-available"),
        Size,
        bytes(|u| u.available),
    );
    if usage.is_some_and(|usage| usage.swap_total > 0) {
        list.add(
            "swap",
            fl!("sensor-swap-used"),
            Size,
            bytes(|u| u.swap_used),
        );
    }
    Group {
        device: ids::MEMORY.into(),
        title: fl!("page-memory"),
        sensors: list.sensors,
        details: Vec::new(),
    }
}

fn graphics(hardware: &Hardware, sample: &cpuw_gpu::Sample) -> Group {
    use Quantity::*;
    let mut list = Builder::new(&sample.address);
    let mut add = |key, label, quantity, value| list.add(key, label, quantity, value);
    add(
        ids::TEMPERATURE,
        fl!("temperature"),
        Temperature,
        sample.temperature,
    );
    add(
        "hotspot",
        fl!("sensor-hotspot"),
        Temperature,
        sample.hotspot,
    );
    add(
        "memory-temperature",
        fl!("sensor-memory-temperature"),
        Temperature,
        sample.memory_temperature,
    );
    add(ids::USAGE, fl!("usage"), Percent, sample.usage);
    add("clock", fl!("gpu-core-clock"), Clock, sample.core_clock);
    add(
        "memory-clock",
        fl!("gpu-memory-clock"),
        Clock,
        sample.memory_clock,
    );
    add(
        "memory-used",
        fl!("gpu-memory-used"),
        Size,
        sample.memory_used,
    );
    add(
        "memory-controller",
        fl!("sensor-memory-controller"),
        Percent,
        sample.memory_controller,
    );
    add("encoder", fl!("sensor-encoder"), Percent, sample.encoder);
    add("decoder", fl!("sensor-decoder"), Percent, sample.decoder);
    add("power", fl!("power"), Power, sample.power);
    add("voltage", fl!("sensor-voltage"), Voltage, sample.voltage);
    add("fan", fl!("sensor-fan"), Percent, sample.fan);

    let gpu = hardware
        .gpus
        .iter()
        .find(|gpu| gpu.address == sample.address);
    Group {
        device: sample.address.clone(),
        title: gpu.map_or_else(|| sample.address.clone(), |gpu| gpu.name.clone()),
        sensors: list.sensors,
        details: Vec::new(),
    }
}

/// Un chip cualquiera: un disco, la placa Wi-Fi, la placa madre…
fn other_chip(hardware: &Hardware, chip: &Chip) -> Group {
    // Las placas madre tienen más de diez voltajes, y su driver no sabe qué es cada uno.
    let is_detail =
        |sensor: &&cpuw_hwmon::Sensor| is_on_board(chip) && sensor.kind == Kind::Voltage;
    let (details, sensors): (Vec<_>, Vec<_>) = chip.sensors.iter().partition(is_detail);
    let show = |list: Vec<&cpuw_hwmon::Sensor>| {
        list.into_iter()
            .map(|sensor| chip_sensor(&chip.id, sensor))
            .collect()
    };
    Group {
        device: chip.id.clone(),
        title: chip_title(hardware, chip),
        sensors: show(sensors),
        details: show(details),
    }
}

/// Los chips de sensores de las placas madre: Nuvoton, ITE, Fintek y Winbond.
fn is_on_board(chip: &Chip) -> bool {
    let makers = ["nct", "it8", "f71", "w83"];
    makers.iter().any(|prefix| chip.name.starts_with(prefix))
}

fn chip_title(hardware: &Hardware, chip: &Chip) -> String {
    if let Some(model) = &chip.model {
        return model.clone();
    }
    let gpus = &hardware.gpus;
    if let Some(gpu) = gpus.iter().find(|gpu| chip.id.ends_with(&gpu.address)) {
        return gpu.name.clone();
    }
    if chip.name.starts_with("iwlwifi") {
        fl!("chip-wifi")
    } else if is_on_board(chip) {
        fl!("chip-board", name = chip.name.as_str())
    } else {
        // Con el dispositivo: puede haber dos chips iguales, como los de dos módulos DDR5.
        chip.id.clone()
    }
}

fn chip_sensor(device: &str, sensor: &cpuw_hwmon::Sensor) -> Sensor {
    let (quantity, name) = match sensor.kind {
        Kind::Temperature => (Quantity::Temperature, fl!("temperature")),
        Kind::Fan => (Quantity::Fan, fl!("sensor-fan")),
        Kind::Voltage => (Quantity::Voltage, fl!("sensor-voltage")),
        Kind::Power => (Quantity::Power, fl!("power")),
        Kind::Current => (Quantity::Current, fl!("sensor-current")),
    };
    Sensor {
        id: SensorId::new(device, &sensor.key),
        // El nombre que le puso el driver va tal cual: traducirlo sería adivinar.
        label: match &sensor.label {
            Some(label) => label.clone(),
            None => format!("{name} ({})", sensor.key),
        },
        quantity,
        value: sensor.value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::test_language;
    use std::path::Path;

    fn chip(name: &str, device: &str, sensors: &[(Kind, &str)]) -> Chip {
        let sensor = |(kind, key): &(Kind, &str)| cpuw_hwmon::Sensor {
            key: key.to_string(),
            label: None,
            kind: *kind,
            value: Some(1.0),
        };
        Chip {
            id: format!("{name}-{device}"),
            name: name.to_string(),
            model: None,
            sensors: sensors.iter().map(sensor).collect(),
        }
    }

    fn no_hardware() -> Hardware {
        Hardware::read(Path::new("/no/existe"))
    }

    #[test]
    fn the_voltages_of_a_motherboard_are_details() {
        let _language = test_language("en");
        let inputs = [(Kind::Fan, "fan1"), (Kind::Voltage, "in0")];
        let board = other_chip(&no_hardware(), &chip("nct6798", "nct6775.656", &inputs));
        assert_eq!((board.sensors.len(), board.details.len()), (1, 1));
        let card = other_chip(&no_hardware(), &chip("amdgpu", "0000:03:00.0", &inputs));
        assert_eq!((card.sensors.len(), card.details.len()), (2, 0));
    }

    #[test]
    fn two_equal_chips_do_not_share_a_title() {
        let hardware = no_hardware();
        let title = |device| chip_title(&hardware, &chip("spd5118", device, &[]));
        assert_ne!(title("1-0051"), title("1-0053"));
    }
}
