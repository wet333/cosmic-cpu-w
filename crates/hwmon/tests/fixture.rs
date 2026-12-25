//! Lee el equipo de prueba entero, como lo hace la app.

use std::path::Path;

use cpuw_hwmon::missing::{self, MissingDriver};
use cpuw_hwmon::{Chip, Kind, Sensor};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/ryzen-5600g");

fn temperature(label: Option<&str>, value: f64, limit: Option<f64>) -> Sensor {
    Sensor {
        key: "temp1".to_string(),
        label: label.map(str::to_string),
        kind: Kind::Temperature,
        value: Some(value),
        limit,
    }
}

#[test]
fn reads_every_chip_with_sensors() {
    let chips = cpuw_hwmon::read(Path::new(ROOT), &[]);

    // `asus` también está en el equipo, pero no tiene ningún sensor.
    let expected = [
        Chip {
            id: "nvme-nvme0".to_string(),
            name: "nvme".to_string(),
            model: Some("WDC WDS100T2B0C-00PXH0".to_string()),
            sensors: vec![temperature(Some("Composite"), 47.85, Some(84.85))],
        },
        Chip {
            id: "k10temp-0000:00:18.3".to_string(),
            name: "k10temp".to_string(),
            model: None,
            sensors: vec![temperature(Some("Tctl"), 75.0, None)],
        },
        Chip {
            id: "iwlwifi_1-thermal_zone0".to_string(),
            name: "iwlwifi_1".to_string(),
            model: None,
            sensors: vec![temperature(None, 61.0, None)],
        },
    ];
    assert_eq!(chips, expected);
}

#[test]
fn the_processor_is_the_k10temp_chip() {
    let chips = cpuw_hwmon::read(Path::new(ROOT), &[]);
    let chip = cpuw_hwmon::cpu_chip(&chips).unwrap();
    let sensor = cpuw_hwmon::cpu_temperature(&chips).unwrap();
    assert_eq!(chip.name, "k10temp");
    assert_eq!(sensor.label.as_deref(), Some("Tctl"));
}

#[test]
fn both_optional_drivers_are_missing() {
    let missing = missing::drivers(Path::new(ROOT), "7.3.9-76070309-generic");
    assert_eq!(missing, [MissingDriver::Nct6775, MissingDriver::Drivetemp]);
}
