//! Las partes del equipo, cada una con sus temperaturas o con el motivo por el que no se ven.
//!
//! Es lo que muestra el resumen: de esta lista salen el mapa, las filas que tiene al lado y la frase con
//! la que abre la página. Así los tres dicen siempre lo mismo.

mod verdict;

use crate::fl;
use crate::live::{Kind, Sensor, ids};
use crate::machine::Machine;
use cpuw_gpu::{Gpu, Status};
use cpuw_hwmon::missing::MissingDriver;
use cpuw_sensors::Quantity;

pub use verdict::{NearLimit, Verdict, verdict};

pub struct Part<'a> {
    /// No cambia entre mediciones. El de una placa de video es su dirección.
    pub id: &'a str,
    pub kind: Kind,
    /// `Placa de video`
    pub name: String,
    /// `NVIDIA GeForce RTX 3090`
    pub model: Option<&'a str>,
    /// La primera es la que la representa.
    pub readings: Vec<Reading<'a>>,
    /// Por qué no hay ninguna temperatura.
    pub missing: Option<Missing>,
    /// Una placa de video integrada: no es una parte separada que se pueda dibujar.
    pub is_inside_cpu: bool,
}

/// Una temperatura que se pudo leer.
#[derive(Clone, Copy)]
pub struct Reading<'a> {
    pub sensor: &'a Sensor,
    pub spot: Spot,
    pub celsius: f64,
}

/// En qué lugar de la parte está el sensor. Solo las placas de video tienen más de uno.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Main,
    Hotspot,
    Memory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// Ningún sensor dice su temperatura.
    NoSensor,
    /// Tiene sensor, pero falta cargar su driver. En «Sensores» dice cómo.
    NoDriver,
    /// Está dormida para ahorrar energía. Preguntarle la despertaría.
    Asleep,
    /// Una placa de video secundaria: se mide solo mientras se ve su página o «Sensores».
    NotNow,
}

impl<'a> Part<'a> {
    /// La temperatura que la representa.
    pub fn main(&self) -> Option<Reading<'a>> {
        self.readings.first().copied()
    }

    pub fn at(&self, spot: Spot) -> Option<Reading<'a>> {
        let mut readings = self.readings.iter().copied();
        readings.find(|reading| reading.spot == spot)
    }
}

/// Todas las partes, siempre en el mismo orden.
pub fn all(machine: &Machine) -> Vec<Part<'_>> {
    let mut parts = vec![cpu(machine)];
    // La placa de video principal primero: es la que se mide siempre.
    let mut gpus: Vec<&Gpu> = machine.hardware.gpus.iter().collect();
    gpus.sort_by_key(|gpu| !gpu.primary);
    parts.extend(gpus.into_iter().map(|gpu| graphics(machine, gpu)));
    parts.extend(each(machine, Kind::Ssd, fl!("part-ssd")));
    parts.push(memory(machine));
    parts.extend(each(machine, Kind::Wifi, fl!("part-wifi")));
    parts.push(board(machine));
    parts.extend(each(machine, Kind::Disk, fl!("part-disk")));
    if is_missing(machine, MissingDriver::Drivetemp) {
        let name = fl!("part-disks");
        let missing = Missing::NoDriver;
        parts.push(part("disks", Kind::Disk, name, None, Vec::new(), missing));
    }
    tell_apart(&mut parts);
    parts
}

/// Con dos SSD, o dos placas de video, el nombre no alcanza: cada una lleva el de su modelo.
fn tell_apart(parts: &mut [Part]) {
    let names: Vec<String> = parts.iter().map(|part| part.name.clone()).collect();
    for part in parts {
        let same = names.iter().filter(|name| **name == part.name);
        if same.count() > 1
            && let Some(model) = part.model.take()
        {
            part.name = model.to_string();
        }
    }
}

fn cpu(machine: &Machine) -> Part<'_> {
    part(
        ids::CPU,
        Kind::Cpu,
        fl!("page-cpu"),
        machine.hardware.cpu_name(),
        readings(machine, |kind, _| kind == Kind::Cpu),
        Missing::NoSensor,
    )
}

/// Su temperatura la da la biblioteca de su fabricante (NVIDIA) o un chip del kernel (las demás).
fn graphics<'a>(machine: &'a Machine, gpu: &'a Gpu) -> Part<'a> {
    let is_its = |kind, device: &str| kind == Kind::Graphics && device.ends_with(&gpu.address);
    let mut readings = readings(machine, is_its);
    // De las que no dicen de qué lugar son vale la primera, que es la del chip.
    let mut has_main = false;
    readings
        .retain(|reading| reading.spot != Spot::Main || !std::mem::replace(&mut has_main, true));
    let missing = match machine.gpu_sample(&gpu.address) {
        Some(sample) if sample.asleep => Missing::Asleep,
        Some(_) => Missing::NoSensor,
        None if gpu.status == Status::Asleep => Missing::Asleep,
        None => Missing::NotNow,
    };
    let name = fl!("page-graphics");
    Part {
        is_inside_cpu: gpu.is_integrated,
        ..part(
            &gpu.address,
            Kind::Graphics,
            name,
            Some(&gpu.name),
            readings,
            missing,
        )
    }
}

/// La memoria es una sola parte: la representa su módulo más caliente.
fn memory(machine: &Machine) -> Part<'_> {
    let mut readings = readings(machine, |kind, _| kind == Kind::Memory);
    readings.sort_by(|a, b| b.celsius.total_cmp(&a.celsius));
    part(
        ids::MEMORY,
        Kind::Memory,
        fl!("part-memory"),
        machine.hardware.memory.kind(),
        readings,
        Missing::NoSensor,
    )
}

fn board(machine: &Machine) -> Part<'_> {
    // Sus chips traen muchas temperaturas, y casi ninguna dice de qué es. Estas dos sí.
    let mut readings = readings(machine, |kind, _| kind == Kind::Board);
    readings.retain(|reading| ["SYSTIN", "Motherboard"].contains(&reading.sensor.label.as_str()));
    let missing = if is_missing(machine, MissingDriver::Nct6775) {
        Missing::NoDriver
    } else {
        Missing::NoSensor
    };
    part(
        "board",
        Kind::Board,
        fl!("part-board"),
        machine.hardware.board.model.as_deref(),
        readings,
        missing,
    )
}

/// Una parte por cada dispositivo de un tipo. De varios sensores vale el primero: el que el fabricante
/// usa para decir su límite.
fn each<'a>(machine: &'a Machine, kind: Kind, name: String) -> impl Iterator<Item = Part<'a>> {
    let groups = machine
        .groups
        .iter()
        .filter(move |group| group.kind == kind);
    groups.map(move |group| {
        let mut readings = readings(machine, |_, device| device == group.device);
        readings.truncate(1);
        part(
            &group.device,
            kind,
            name.clone(),
            Some(group.title.as_str()).filter(|title| *title != name),
            readings,
            Missing::NoSensor,
        )
    })
}

fn part<'a>(
    id: &'a str,
    kind: Kind,
    name: String,
    model: Option<&'a str>,
    readings: Vec<Reading<'a>>,
    missing: Missing,
) -> Part<'a> {
    Part {
        id,
        kind,
        name,
        model,
        missing: readings.is_empty().then_some(missing),
        readings,
        is_inside_cpu: false,
    }
}

/// Las temperaturas de los equipos que elige `belongs`, según su tipo y su identificador.
fn readings<'a>(machine: &'a Machine, belongs: impl Fn(Kind, &str) -> bool) -> Vec<Reading<'a>> {
    machine
        .groups
        .iter()
        .filter(|group| belongs(group.kind, &group.device))
        .flat_map(|group| &group.sensors)
        .filter(|sensor| sensor.quantity == Quantity::Temperature)
        .filter_map(|sensor| {
            Some(Reading {
                sensor,
                spot: spot(sensor),
                celsius: sensor.value?,
            })
        })
        .collect()
}

/// `junction` y `mem` son los nombres que usa el driver de AMD, y `vram` el de Intel.
fn spot(sensor: &Sensor) -> Spot {
    match (sensor.id.key.as_str(), sensor.label.as_str()) {
        (ids::HOTSPOT, _) | (_, "junction") => Spot::Hotspot,
        (ids::MEMORY_TEMPERATURE, _) | (_, "mem" | "vram") => Spot::Memory,
        _ => Spot::Main,
    }
}

fn is_missing(machine: &Machine, driver: MissingDriver) -> bool {
    machine.hardware.missing_drivers.contains(&driver) && !driver.is_working(&machine.sample.chips)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::hardware::Hardware;
    use crate::i18n::test_language;
    use crate::sampler::Sample;
    use cpuw_hwmon::Chip;
    use std::path::Path;

    const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/ryzen-5600g");

    /// El equipo de ejemplo, con los sensores que deje `change`. Su CPU está a 75 °C y admite hasta 95,
    /// y su SSD está a 47,85 °C y admite hasta 84,85.
    pub fn example(change: impl FnOnce(&mut Vec<Chip>)) -> Machine {
        machine(Path::new(EXAMPLE), change)
    }

    pub fn machine(root: &Path, change: impl FnOnce(&mut Vec<Chip>)) -> Machine {
        let mut chips = cpuw_hwmon::read(root, &[]);
        change(&mut chips);
        let mut machine = Machine::new(Hardware::read(root));
        machine.take(Sample {
            chips,
            ..Sample::default()
        });
        machine
    }

    pub fn chip<'a>(chips: &'a mut [Chip], name: &str) -> &'a mut Chip {
        chips.iter_mut().find(|chip| chip.name == name).unwrap()
    }

    /// Un segundo SSD del mismo modelo, a la temperatura pedida.
    pub fn add_ssd(chips: &mut Vec<Chip>, celsius: f64) {
        let mut second = chip(chips, "nvme").clone();
        second.id = "nvme-nvme1".into();
        second.sensors[0].value = Some(celsius);
        chips.push(second);
    }

    /// Los sensores que publica el driver de una placa AMD, en la placa de video del ejemplo.
    pub fn add_amd_card(chips: &mut Vec<Chip>, sensors: &[(&str, f64, Option<f64>)]) {
        let sensors = sensors
            .iter()
            .enumerate()
            .map(|(i, (label, celsius, limit))| cpuw_hwmon::Sensor {
                key: format!("temp{}", i + 1),
                label: Some(label.to_string()),
                kind: cpuw_hwmon::Kind::Temperature,
                value: Some(*celsius),
                limit: *limit,
            });
        let address = &Hardware::read(Path::new(EXAMPLE)).gpus[0].address;
        chips.push(Chip {
            id: format!("amdgpu-{address}"),
            name: "amdgpu".into(),
            model: None,
            sensors: sensors.collect(),
        });
    }

    pub fn find<'a>(parts: &'a [Part<'a>], kind: Kind) -> &'a Part<'a> {
        parts.iter().find(|part| part.kind == kind).unwrap()
    }

    #[test]
    fn each_part_has_a_temperature_or_a_reason() {
        let _language = test_language("es");
        let machine = example(|_| {});
        let parts = all(&machine);
        for part in &parts {
            assert_eq!(part.readings.is_empty(), part.missing.is_some());
        }
        assert_eq!(find(&parts, Kind::Cpu).main().unwrap().celsius, 75.0);
        assert_eq!(find(&parts, Kind::Ssd).main().unwrap().celsius, 47.85);
        let reason = |kind| find(&parts, kind).missing.unwrap();
        assert_eq!(reason(Kind::Graphics), Missing::NotNow);
        assert_eq!(reason(Kind::Memory), Missing::NoSensor);
        assert_eq!(reason(Kind::Board), Missing::NoDriver);
        assert_eq!(reason(Kind::Disk), Missing::NoDriver);
    }

    #[test]
    fn two_equal_ssds_have_different_names() {
        let _language = test_language("es");
        let machine = example(|chips| add_ssd(chips, 40.0));
        let parts = all(&machine);
        let ssds = parts.iter().filter(|part| part.kind == Kind::Ssd);
        let names: Vec<&str> = ssds.map(|part| part.name.as_str()).collect();
        assert_eq!(names.len(), 2);
        assert!(names[0].starts_with("nvme0") && names[1].starts_with("nvme1"));
    }

    #[test]
    fn a_graphics_card_says_where_each_temperature_is() {
        let _language = test_language("es");
        let machine = example(|chips| {
            let sensors = [
                ("edge", 60.0),
                ("junction", 75.0),
                ("mem", 70.0),
                ("pcie", 90.0),
            ];
            add_amd_card(
                chips,
                &sensors.map(|(label, celsius)| (label, celsius, None)),
            );
        });
        let parts = all(&machine);
        let card = find(&parts, Kind::Graphics);
        let at = |spot| card.at(spot).unwrap().celsius;
        assert_eq!(at(Spot::Main), 60.0);
        assert_eq!(at(Spot::Hotspot), 75.0);
        assert_eq!(at(Spot::Memory), 70.0);
        // La que no dice de qué lugar es no se muestra: tampoco puede ser «lo más caliente».
        assert_eq!(card.readings.len(), 3);
    }
}
