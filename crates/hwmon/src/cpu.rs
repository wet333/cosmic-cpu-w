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
    // Con el número del procesador: «Package id 0».
    ("coretemp", "Package id"),
    ("cpu_thermal", "temp1"),
];

/// Los chips que tienen el mejor de esos sensores. Son varios si el equipo tiene más de un procesador.
pub fn find(chips: &[Chip]) -> Vec<(&Chip, &Sensor)> {
    let all = CPU_SENSORS.iter().map(|(driver, wanted)| {
        let chips = chips.iter().filter(|chip| chip.name == *driver);
        let found = chips.filter_map(|chip| {
            let sensor = chip.sensors.iter().find(|s| is_called(s, wanted))?;
            Some((chip, sensor))
        });
        found.collect::<Vec<_>>()
    });
    all.into_iter()
        .find(|found| !found.is_empty())
        .unwrap_or_default()
}

/// Algunos drivers no le ponen nombre a su sensor: ahí vale el del archivo.
fn is_called(sensor: &Sensor, wanted: &str) -> bool {
    let label = sensor.label.as_deref().unwrap_or_default();
    label.starts_with(wanted) || sensor.key == wanted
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
            limit: None,
        });
        Chip {
            id: name.to_string(),
            name: name.to_string(),
            model: None,
            sensors: sensors.collect(),
        }
    }

    fn found_label(chips: &[Chip]) -> Option<&str> {
        find(chips).first()?.1.label.as_deref()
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
        assert!(find(std::slice::from_ref(&wifi)).is_empty());
        assert_eq!(found_label(&[wifi, intel]), Some("Package id 0"));
    }

    #[test]
    fn with_two_processors_the_hottest_one_is_used() {
        let first = chip("coretemp", &[Some("Package id 0")]);
        let mut second = chip("coretemp", &[Some("Package id 1")]);
        second.sensors[0].value = Some(98.0);
        let chips = [first, second];
        let hottest = crate::cpu_temperature(&chips).unwrap();
        assert_eq!(hottest.label.as_deref(), Some("Package id 1"));
    }

    /// El `Tctl` de un segundo chip lleva un número sumado: no es que esté más caliente.
    #[test]
    fn a_worse_sensor_never_wins_for_being_hotter() {
        let mut other = chip("k10temp", &[Some("Tctl")]);
        other.sensors[0].value = Some(80.0);
        let chips = [chip("k10temp", &[Some("Tctl"), Some("Tdie")]), other];
        let temperature = crate::cpu_temperature(&chips).unwrap();
        assert_eq!(temperature.label.as_deref(), Some("Tdie"));
    }

    #[test]
    fn some_drivers_have_no_label() {
        let arm = [chip("cpu_thermal", &[None])];
        assert!(!find(&arm).is_empty());
        let before_ryzen = [chip("k10temp", &[None])];
        assert!(!find(&before_ryzen).is_empty());
    }
}
