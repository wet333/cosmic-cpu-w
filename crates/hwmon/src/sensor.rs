//! Lee los sensores de un chip: una carpeta con archivos como `temp1_input` y `temp1_label`.

use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use crate::{Kind, Sensor};

/// Cada tipo de sensor, en el orden en que se muestran: cómo empiezan sus archivos y por cuánto hay
/// que dividir. El kernel escribe enteros: milésimas de °C, de V y de A, y millonésimas de W.
const KINDS: [(Kind, &str, f64); 5] = [
    (Kind::Temperature, "temp", 1_000.0),
    (Kind::Fan, "fan", 1.0),
    (Kind::Voltage, "in", 1_000.0),
    (Kind::Power, "power", 1_000_000.0),
    (Kind::Current, "curr", 1_000.0),
];

/// Una entrada sin nada conectado no da error: da 0 °C, 127 °C o un número negativo. Ninguna pieza de
/// una PC trabaja a esas temperaturas.
const BELIEVABLE_TEMPERATURE: RangeInclusive<f64> = 0.1..=125.0;

/// Todos los sensores del chip que está en `dir`.
pub fn read_all(dir: &Path) -> Vec<Sensor> {
    let files = cpuw_sysfs::entries(dir);
    let mut sensors = Vec::new();
    for (kind, prefix, divisor) in KINDS {
        for number in sensor_numbers(&files, prefix) {
            sensors.push(read_one(dir, format!("{prefix}{number}"), kind, divisor));
        }
    }
    sensors
}

/// Los números de los sensores de un tipo, en orden y sin repetir: algunas placas de video tienen
/// `power1_input` y también `power1_average`, y son el mismo sensor.
fn sensor_numbers(files: &[PathBuf], prefix: &str) -> BTreeSet<u32> {
    files
        .iter()
        .filter_map(|file| sensor_number(cpuw_sysfs::name(file), prefix))
        .collect()
}

/// `temp10_input` es el sensor 10 de tipo `temp`. Los demás archivos no son una lectura.
fn sensor_number(file: &str, prefix: &str) -> Option<u32> {
    let (key, attribute) = file.split_once('_')?;
    if attribute != "input" && attribute != "average" {
        return None;
    }
    key.strip_prefix(prefix)?.parse().ok()
}

fn read_one(dir: &Path, key: String, kind: Kind, divisor: f64) -> Sensor {
    let path = |attribute: &str| dir.join(format!("{key}_{attribute}"));
    let read = |attribute: &str| Some(cpuw_sysfs::number::<f64>(path(attribute))? / divisor);
    let is_believable =
        |value: &f64| kind != Kind::Temperature || BELIEVABLE_TEMPERATURE.contains(value);
    // «max» no sirve: es la temperatura a la que el chip avisa, y en los módulos DDR5 viene en 55 °C.
    let limit = || read("crit").filter(is_believable);

    Sensor {
        label: cpuw_sysfs::text(path("label")),
        kind,
        value: read("input")
            .or_else(|| read("average"))
            .filter(is_believable),
        limit: (kind == Kind::Temperature).then(limit).flatten(),
        key,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_root::TestRoot;

    #[test]
    fn only_input_and_average_files_are_sensors() {
        assert_eq!(sensor_number("temp10_input", "temp"), Some(10));
        assert_eq!(sensor_number("power1_average", "power"), Some(1));
        assert_eq!(sensor_number("power1_average_interval", "power"), None);
        assert_eq!(sensor_number("temp1_crit", "temp"), None);
        assert_eq!(sensor_number("intrusion0_input", "in"), None);
        assert_eq!(sensor_number("name", "temp"), None);
    }

    #[test]
    fn sensors_are_in_natural_order_grouped_by_kind() {
        let root = TestRoot::new("order");
        for key in ["curr1", "power1", "in0", "fan2", "temp10", "temp2", "temp1"] {
            root.write(&format!("{key}_input"), "1");
        }

        let sensors = read_all(root.path());
        let keys: Vec<&str> = sensors.iter().map(|sensor| sensor.key.as_str()).collect();
        assert_eq!(
            keys,
            ["temp1", "temp2", "temp10", "fan2", "in0", "power1", "curr1"]
        );
    }

    #[test]
    fn values_are_converted_to_the_unit_of_their_kind() {
        let root = TestRoot::new("units");
        root.write("temp1_input", "45150");
        root.write("fan1_input", "1234");
        root.write("in0_input", "1088");
        root.write("power1_input", "45500000");
        root.write("curr1_input", "2500");

        let sensors = read_all(root.path());
        let values: Vec<Option<f64>> = sensors.iter().map(|sensor| sensor.value).collect();
        assert_eq!(
            values,
            [
                Some(45.15),
                Some(1234.0),
                Some(1.088),
                Some(45.5),
                Some(2.5)
            ]
        );
    }

    #[test]
    fn input_and_average_of_the_same_power_are_one_sensor() {
        let root = TestRoot::new("average");
        root.write("power1_input", "30000000");
        root.write("power1_average", "20000000");
        root.write("power2_average", "10000000");

        let sensors = read_all(root.path());
        assert_eq!(sensors.len(), 2);
        assert_eq!(sensors[0].value, Some(30.0));
        assert_eq!(sensors[1].value, Some(10.0));
    }

    #[test]
    fn a_sensor_that_fails_to_read_stays_in_the_list_without_value() {
        let root = TestRoot::new("unreadable");
        root.write("temp1_input", "");
        root.write("temp2_input", "40000");

        let sensors = read_all(root.path());
        assert_eq!(sensors[0].value, None);
        assert_eq!(sensors[1].value, Some(40.0));
    }

    #[test]
    fn the_critical_temperature_is_the_limit() {
        let root = TestRoot::new("limits");
        root.write("temp1_input", "40000");
        root.write("temp1_max", "55000");
        root.write("temp1_crit", "85000");
        root.write("temp2_input", "40000");
        root.write("temp2_max", "70000");
        // Un número de relleno: no es el límite de nada.
        root.write("temp3_input", "40000");
        root.write("temp3_crit", "65261000");
        root.write("fan1_input", "900");
        root.write("fan1_max", "3000");

        let sensors = read_all(root.path());
        let limits: Vec<Option<f64>> = sensors.iter().map(|sensor| sensor.limit).collect();
        assert_eq!(limits, [Some(85.0), None, None, None]);
    }

    #[test]
    fn inputs_with_nothing_connected_have_no_value() {
        let root = TestRoot::new("unconnected");
        root.write("temp1_input", "0");
        root.write("temp2_input", "127000");
        root.write("temp3_input", "-62000");
        // Un ventilador en 0 sí es un dato: está quieto.
        root.write("fan1_input", "0");

        let sensors = read_all(root.path());
        let values: Vec<Option<f64>> = sensors.iter().map(|sensor| sensor.value).collect();
        assert_eq!(values, [None, None, None, Some(0.0)]);
    }
}
