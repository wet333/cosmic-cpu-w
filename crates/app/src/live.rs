//! De una medición a la lista de sensores: qué nombre tiene cada uno, qué mide y a qué equipo
//! pertenece.
//!
//! Es el único lugar donde se juntan los sensores de los distintos crates. Para mostrar uno nuevo
//! alcanza con agregar su línea acá: el mínimo, el máximo y el informe salen solos.

mod chips;

use crate::fl;
use crate::hardware::Hardware;
use crate::sampler::Sample;
use cpuw_sensors::{Quantity, SensorId};

/// De qué parte del equipo son unos sensores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Cpu,
    Memory,
    Graphics,
    Ssd,
    /// Un disco SATA.
    Disk,
    Wifi,
    Board,
    Other,
}

/// Los sensores de una parte del equipo.
#[derive(Clone, Debug)]
pub struct Group {
    pub kind: Kind,
    /// Qué equipo es. No cambia entre mediciones. El de una placa de video es su dirección PCI, o termina
    /// con ella: así la reconoce `parts`.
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
    /// Hasta dónde puede llegar una temperatura, si el fabricante lo dice.
    pub limit: Option<f64>,
}

/// Los sensores que se muestran también fuera de la página «Sensores».
pub mod ids {
    use cpuw_sensors::SensorId;

    pub const CPU: &str = "cpu";
    pub const MEMORY: &str = "memory";
    pub const USAGE: &str = "usage";
    pub const CLOCK: &str = "clock";
    pub const TEMPERATURE: &str = "temperature";
    pub const HOTSPOT: &str = "hotspot";
    pub const MEMORY_TEMPERATURE: &str = "memory-temperature";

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
}

/// Todos los sensores de una medición.
pub fn groups(hardware: &Hardware, sample: &Sample) -> Vec<Group> {
    let mut groups = vec![cpu(hardware, sample), memory(sample)];
    groups.extend(sample.gpus.iter().map(|gpu| graphics(hardware, gpu)));
    let cpu_chip = cpuw_hwmon::cpu_chip(&sample.chips).map(|chip| chip.id.as_str());
    let others: Vec<_> = sample
        .chips
        .iter()
        .filter(|chip| Some(chip.id.as_str()) != cpu_chip)
        .collect();
    groups.extend(chips::groups(hardware, &others));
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
            limit: None,
        });
    }

    fn add_temperature(
        &mut self,
        key: &str,
        label: String,
        value: Option<f64>,
        limit: Option<f64>,
    ) {
        self.add(key, label, Quantity::Temperature, value);
        if let Some(sensor) = self.sensors.last_mut() {
            sensor.limit = limit;
        }
    }
}

fn cpu(hardware: &Hardware, sample: &Sample) -> Group {
    use Quantity::*;
    let mut main = Builder::new(ids::CPU);
    let temperature = cpuw_hwmon::cpu_temperature(&sample.chips);
    let value = temperature.and_then(|sensor| sensor.value);
    let limit = hardware.cpu.max_temperature.map(f64::from);
    let limit = limit.or(temperature.and_then(|sensor| sensor.limit));
    main.add_temperature(ids::TEMPERATURE, fl!("temperature"), value, limit);
    main.add(ids::USAGE, fl!("usage"), Percent, sample.cpu.usage);
    main.add(ids::CLOCK, fl!("cpu-clock"), Clock, sample.cpu.clock);
    if let cpuw_cpu::Power::Watts(watts) = sample.cpu.power {
        main.add("power", fl!("power"), Power, Some(watts));
    }

    let mut details = Builder::new(ids::CPU);
    // Lo demás que trae el chip: la temperatura de cada núcleo (Intel) o de cada chiplet (AMD).
    if let Some(chip) = cpuw_hwmon::cpu_chip(&sample.chips) {
        for sensor in &chip.sensors {
            // La principal ya está arriba. Con dos procesadores puede ser la del otro.
            if temperature.is_none_or(|main| !std::ptr::eq(main, sensor)) {
                details.sensors.push(chips::sensor(ids::CPU, sensor));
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
        kind: Kind::Cpu,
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
        kind: Kind::Memory,
        device: ids::MEMORY.into(),
        title: fl!("page-memory"),
        sensors: list.sensors,
        details: Vec::new(),
    }
}

fn graphics(hardware: &Hardware, sample: &cpuw_gpu::Sample) -> Group {
    use Quantity::*;
    let gpu = hardware
        .gpus
        .iter()
        .find(|gpu| gpu.address == sample.address);
    let mut list = Builder::new(&sample.address);
    list.add_temperature(
        ids::TEMPERATURE,
        fl!("temperature"),
        sample.temperature,
        gpu.and_then(|gpu| gpu.details.max_temperature),
    );
    list.add_temperature(ids::HOTSPOT, fl!("sensor-hotspot"), sample.hotspot, None);
    list.add_temperature(
        ids::MEMORY_TEMPERATURE,
        fl!("sensor-memory-temperature"),
        sample.memory_temperature,
        None,
    );
    let mut add = |key, label, quantity, value| list.add(key, label, quantity, value);
    add(ids::USAGE, fl!("usage"), Percent, sample.usage);
    add(ids::CLOCK, fl!("gpu-core-clock"), Clock, sample.core_clock);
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

    Group {
        kind: Kind::Graphics,
        device: sample.address.clone(),
        title: gpu.map_or_else(|| sample.address.clone(), |gpu| gpu.name.clone()),
        sensors: list.sensors,
        details: Vec::new(),
    }
}
