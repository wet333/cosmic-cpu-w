//! Los sensores que publica el kernel: un disco, la placa Wi-Fi, la placa madre…

use super::{Group, Kind, Sensor};
use crate::fl;
use crate::hardware::Hardware;
use cpuw_hwmon::Chip;
use cpuw_sensors::{Quantity, SensorId};

/// Con qué empieza el nombre del driver de cada tipo de chip.
const DRIVERS: [(Kind, &[&str]); 6] = [
    (Kind::Ssd, &["nvme"]),
    (Kind::Disk, &["drivetemp"]),
    // Los sensores de los módulos DDR5, y los que traen algunos DDR4.
    (Kind::Memory, &["spd5118", "jc42"]),
    (Kind::Wifi, &["iwlwifi", "mt7", "ath1"]),
    (
        Kind::Graphics,
        &["amdgpu", "radeon", "nouveau", "i915", "xe"],
    ),
    // Nuvoton, ITE, Fintek, Winbond, y el controlador de las placas de ASUS.
    (Kind::Board, &["nct", "it8", "f71", "w83", "asusec"]),
];

/// Un grupo por chip. Si hay dos con el mismo título, como dos SSD del mismo modelo, cada uno dice
/// también en qué dispositivo está: `nvme0`, como en `lsblk`. Va adelante para que se lea aunque el
/// título no entre entero.
pub fn groups(hardware: &Hardware, chips: &[&Chip]) -> Vec<Group> {
    let groups = chips.iter().map(|chip| group(hardware, chip));
    let mut groups: Vec<Group> = groups.collect();
    let titles: Vec<String> = groups.iter().map(|group| group.title.clone()).collect();
    for (group, chip) in groups.iter_mut().zip(chips) {
        let same = titles.iter().filter(|title| **title == group.title);
        if same.count() > 1
            && let Some(device) = chip.device()
        {
            group.title = format!("{device} · {}", group.title);
        }
    }
    groups
}

fn group(hardware: &Hardware, chip: &Chip) -> Group {
    let kind = kind(chip);
    // Las placas madre tienen más de diez voltajes, y su driver no sabe qué es cada uno.
    let is_detail = |sensor: &&cpuw_hwmon::Sensor| {
        kind == Kind::Board && sensor.kind == cpuw_hwmon::Kind::Voltage
    };
    let (details, sensors): (Vec<_>, Vec<_>) = chip.sensors.iter().partition(is_detail);
    let show = |list: Vec<&cpuw_hwmon::Sensor>| {
        list.into_iter()
            .map(|reading| {
                let mut sensor = sensor(&chip.id, reading);
                // En el estándar NVMe, así se llama la temperatura del SSD entero.
                let is_whole_ssd = kind == Kind::Ssd && sensor.label == "Composite";
                if is_whole_ssd || is_the_only_one(chip, reading) {
                    sensor.label = name(reading.kind);
                }
                sensor
            })
            .collect()
    };
    Group {
        kind,
        device: chip.id.clone(),
        title: title(hardware, chip, kind),
        sensors: show(sensors),
        details: show(details),
    }
}

/// No hace falta decir cuál es: no tiene nombre y no hay otro que mida lo mismo.
fn is_the_only_one(chip: &Chip, sensor: &cpuw_hwmon::Sensor) -> bool {
    let same = chip
        .sensors
        .iter()
        .filter(|other| other.kind == sensor.kind);
    sensor.label.is_none() && same.count() == 1
}

fn kind(chip: &Chip) -> Kind {
    let is_from = |prefixes: &[&str]| prefixes.iter().any(|p| chip.name.starts_with(p));
    let found = DRIVERS.iter().find(|(_, prefixes)| is_from(prefixes));
    found.map_or(Kind::Other, |(kind, _)| *kind)
}

fn title(hardware: &Hardware, chip: &Chip, kind: Kind) -> String {
    if let Some(model) = &chip.model {
        return model.clone();
    }
    let gpus = &hardware.gpus;
    if let Some(gpu) = gpus.iter().find(|gpu| chip.id.ends_with(&gpu.address)) {
        return gpu.name.clone();
    }
    match kind {
        Kind::Wifi => fl!("part-wifi"),
        // Se dice igual en todos los idiomas, y es corto: entra en el gráfico aunque lleve el dispositivo.
        Kind::Memory => "RAM".into(),
        Kind::Board => fl!("chip-board", name = chip.name.as_str()),
        _ => chip.id.clone(),
    }
}

pub fn sensor(device: &str, sensor: &cpuw_hwmon::Sensor) -> Sensor {
    let quantity = match sensor.kind {
        cpuw_hwmon::Kind::Temperature => Quantity::Temperature,
        cpuw_hwmon::Kind::Fan => Quantity::Fan,
        cpuw_hwmon::Kind::Voltage => Quantity::Voltage,
        cpuw_hwmon::Kind::Power => Quantity::Power,
        cpuw_hwmon::Kind::Current => Quantity::Current,
    };
    Sensor {
        id: SensorId::new(device, &sensor.key),
        // El nombre que le puso el driver va tal cual: traducirlo sería adivinar.
        label: match &sensor.label {
            Some(label) => label.clone(),
            None => format!("{} ({})", name(sensor.kind), sensor.key),
        },
        quantity,
        value: sensor.value,
        limit: sensor.limit,
    }
}

fn name(kind: cpuw_hwmon::Kind) -> String {
    match kind {
        cpuw_hwmon::Kind::Temperature => fl!("temperature"),
        cpuw_hwmon::Kind::Fan => fl!("sensor-fan"),
        cpuw_hwmon::Kind::Voltage => fl!("sensor-voltage"),
        cpuw_hwmon::Kind::Power => fl!("power"),
        cpuw_hwmon::Kind::Current => fl!("sensor-current"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::test_language;
    use std::path::Path;

    fn chip(name: &str, device: &str, sensors: &[(cpuw_hwmon::Kind, &str)]) -> Chip {
        let sensor = |(kind, key): &(cpuw_hwmon::Kind, &str)| cpuw_hwmon::Sensor {
            key: key.to_string(),
            label: None,
            kind: *kind,
            value: Some(1.0),
            limit: None,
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
    fn the_driver_tells_what_part_it_is() {
        for (driver, expected) in [
            ("nvme", Kind::Ssd),
            ("iwlwifi_1", Kind::Wifi),
            ("spd5118", Kind::Memory),
            ("nct6798", Kind::Board),
            ("r8169_0_500:00", Kind::Other),
        ] {
            assert_eq!(kind(&chip(driver, "x", &[])), expected, "{driver}");
        }
    }

    #[test]
    fn the_voltages_of_a_motherboard_are_details() {
        use cpuw_hwmon::Kind::{Fan, Voltage};
        let _language = test_language("en");
        let inputs = [(Fan, "fan1"), (Voltage, "in0")];
        let board = group(&no_hardware(), &chip("nct6798", "nct6775.656", &inputs));
        assert_eq!((board.sensors.len(), board.details.len()), (1, 1));
        let card = group(&no_hardware(), &chip("amdgpu", "0000:03:00.0", &inputs));
        assert_eq!((card.sensors.len(), card.details.len()), (2, 0));
    }

    #[test]
    fn a_sensor_says_which_one_it_is_only_if_there_are_more() {
        use cpuw_hwmon::Kind::Temperature;
        let _language = test_language("en");
        let labels = |sensors| {
            let group = group(&no_hardware(), &chip("iwlwifi_1", "x", sensors));
            let labels = group.sensors.into_iter().map(|sensor| sensor.label);
            labels.collect::<Vec<_>>()
        };
        assert_eq!(labels(&[(Temperature, "temp1")]), ["Temperature"]);
        assert_eq!(
            labels(&[(Temperature, "temp1"), (Temperature, "temp2")]),
            ["Temperature (temp1)", "Temperature (temp2)"]
        );
    }

    #[test]
    fn two_equal_chips_do_not_share_a_title() {
        let _language = test_language("en");
        let ssd = |device| Chip {
            model: Some("Disk 1 TB".into()),
            ..chip("nvme", device, &[])
        };
        let ram = |device| chip("spd5118", device, &[]);
        let titles = |chips: &[&Chip]| -> Vec<String> {
            let groups = groups(&no_hardware(), chips).into_iter();
            groups.map(|group| group.title).collect()
        };
        assert_eq!(
            titles(&[&ssd("nvme0"), &ssd("nvme1"), &ram("0-0051")]),
            ["nvme0 · Disk 1 TB", "nvme1 · Disk 1 TB", "RAM"]
        );
        assert_eq!(
            titles(&[&ram("0-0051"), &ram("0-0053")]),
            ["0-0051 · RAM", "0-0053 · RAM"]
        );
    }
}
