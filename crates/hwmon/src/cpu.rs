//! Encuentra la temperatura del procesador entre todos los sensores.

use crate::{Chip, Sensor};

/// El driver y el sensor, en orden de preferencia.
///
/// En algunos Ryzen, `Tctl` es la temperatura real más un número fijo que usa el control de los
/// ventiladores. `Tdie` es la real, pero no todos la tienen.
const CPU_SENSORS: [(&str, &str); 7] = [
    ("k10temp", "Tdie"),
    ("k10temp", "Tctl"),
    // En los AMD anteriores a Ryzen, el driver no le pone nombre.
    ("k10temp", "temp1"),
    ("zenpower", "Tdie"),
    ("zenpower", "Tctl"),
    ("coretemp", "Package id 0"),
    ("cpu_thermal", "temp1"),
];

pub fn find(chips: &[Chip]) -> Option<(&Chip, &Sensor)> {
    for (driver, wanted) in CPU_SENSORS {
        for chip in chips.iter().filter(|chip| chip.name == driver) {
            if let Some(sensor) = chip.sensors.iter().find(|s| is_called(s, wanted)) {
                return Some((chip, sensor));
            }
        }
    }
    None
}

/// Algunos drivers no le ponen nombre a su sensor: ahí vale el del archivo.
fn is_called(sensor: &Sensor, wanted: &str) -> bool {
    sensor.label.as_deref() == Some(wanted) || sensor.key == wanted
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Kind;

    fn chip(name: &str, labels: &[Option<&str>]) -> Chip {
        let sensors = labels.iter().enumerate().map(|(index, label)| Sensor {
            key: format!("temp{}", index + 1),
            label: label.map(str::to_string),
            kind: Kind::Temperature,
            value: Some(50.0),
        });
        Chip {
            id: name.to_string(),
            name: name.to_string(),
            model: None,
            sensors: sensors.collect(),
        }
    }

    fn found_label(chips: &[Chip]) -> Option<&str> {
        find(chips)?.1.label.as_deref()
    }

    #[test]
    fn tdie_wins_over_tctl() {
        let ryzen = [chip("k10temp", &[Some("Tctl"), Some("Tdie")])];
        assert_eq!(found_label(&ryzen), Some("Tdie"));

        let ryzen_apu = [chip("k10temp", &[Some("Tctl")])];
        assert_eq!(found_label(&ryzen_apu), Some("Tctl"));
    }

    #[test]
    fn the_wifi_card_is_never_the_processor() {
        let wifi = chip("iwlwifi_1", &[None]);
        let intel = chip("coretemp", &[Some("Package id 0"), Some("Core 0")]);
        assert_eq!(find(std::slice::from_ref(&wifi)), None);
        assert_eq!(found_label(&[wifi, intel]), Some("Package id 0"));
    }

    #[test]
    fn with_two_processors_the_first_one_is_used() {
        let second = chip("coretemp", &[Some("Package id 1")]);
        let first = chip("coretemp", &[Some("Package id 0")]);
        assert_eq!(found_label(&[second, first]), Some("Package id 0"));
    }

    #[test]
    fn some_drivers_have_no_label() {
        let arm = [chip("cpu_thermal", &[None])];
        assert!(find(&arm).is_some());
        let before_ryzen = [chip("k10temp", &[None])];
        assert!(find(&before_ryzen).is_some());
    }
}
