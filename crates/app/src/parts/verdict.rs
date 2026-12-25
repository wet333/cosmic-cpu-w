//! Si las temperaturas están bien. Solo se opina sobre un límite que publicó el fabricante.

use super::{Part, Reading, Spot};
use crate::heat;

/// Una temperatura que está cerca del límite que publica su fabricante, o que ya lo pasó.
#[derive(Clone, Copy)]
pub struct NearLimit {
    pub spot: Spot,
    pub celsius: f64,
    pub limit: f64,
}

/// Cómo están las temperaturas, en una sola respuesta.
#[derive(Clone, Copy)]
pub enum Verdict<'a> {
    /// Una parte está cerca de su límite. Si hay varias, la que está peor.
    NearLimit(&'a Part<'a>, NearLimit),
    /// Ninguna está cerca de su límite. Lleva la más caliente, que puede no tener uno publicado.
    Fine(&'a Part<'a>, Reading<'a>),
    /// Hay temperaturas, pero ninguna tiene un límite publicado. Lleva la más caliente.
    NoLimits(&'a Part<'a>, Reading<'a>),
    /// Ninguna parte informa su temperatura, como en una máquina virtual.
    NoReadings,
}

pub fn verdict<'a>(parts: &'a [Part<'a>]) -> Verdict<'a> {
    let near = parts
        .iter()
        .filter_map(|part| Some((part, part.near_limit()?)));
    let worst = near.max_by(|(_, a), (_, b)| a.excess().total_cmp(&b.excess()));
    if let Some((part, near)) = worst {
        return Verdict::NearLimit(part, near);
    }
    let readings = || {
        parts
            .iter()
            .flat_map(|part| part.readings.iter().map(move |reading| (part, *reading)))
    };
    let hottest = readings().max_by(|(_, a), (_, b)| a.celsius.total_cmp(&b.celsius));
    let Some((part, reading)) = hottest else {
        return Verdict::NoReadings;
    };
    if readings().any(|(_, reading)| reading.sensor.limit.is_some()) {
        Verdict::Fine(part, reading)
    } else {
        Verdict::NoLimits(part, reading)
    }
}

impl Part<'_> {
    /// La que está más cerca de su límite, si alguna lo está.
    pub fn near_limit(&self) -> Option<NearLimit> {
        let near = self.readings.iter().filter_map(Reading::near_limit);
        near.max_by(|a, b| a.excess().total_cmp(&b.excess()))
    }
}

impl Reading<'_> {
    fn near_limit(&self) -> Option<NearLimit> {
        let limit = self.sensor.limit?;
        heat::is_near_limit(self.celsius, limit).then_some(NearLimit {
            spot: self.spot,
            celsius: self.celsius,
            limit,
        })
    }
}

impl NearLimit {
    /// Cuánto se pasó. Es negativo si todavía no llegó.
    fn excess(&self) -> f64 {
        self.celsius - self.limit
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{add_amd_card, chip, example, find, machine};
    use super::*;
    use crate::i18n::test_language;
    use crate::live::Kind;
    use crate::parts::all;
    use cpuw_hwmon::Chip;
    use std::path::Path;

    #[test]
    fn the_hottest_part_is_named_while_all_are_fine() {
        let _language = test_language("es");
        let machine = example(|_| {});
        let parts = all(&machine);
        let Verdict::Fine(part, reading) = verdict(&parts) else {
            panic!("tendría que estar todo bien");
        };
        assert_eq!((part.kind, reading.celsius), (Kind::Cpu, 75.0));
    }

    #[test]
    fn without_a_limit_there_is_no_opinion() {
        let _language = test_language("es");
        // La placa Wi-Fi no dice cuál es su límite: a 90 °C no hay nada que advertir.
        let hot_wifi = |chips: &mut Vec<Chip>| {
            chip(chips, "iwlwifi_1").sensors[0].value = Some(90.0);
        };
        let machine = example(hot_wifi);
        let parts = all(&machine);
        let found = verdict(&parts);
        assert!(matches!(found, Verdict::Fine(part, _) if part.kind == Kind::Wifi));

        let machine = example(|chips| {
            hot_wifi(chips);
            chips.retain(|chip| chip.name == "iwlwifi_1");
        });
        let parts = all(&machine);
        assert!(matches!(verdict(&parts), Verdict::NoLimits(..)));
    }

    #[test]
    fn the_warning_is_about_the_worst_part() {
        let _language = test_language("es");
        // A la CPU le faltan 3 °C. El SSD se pasó por 7, aunque esté más frío.
        let machine = example(|chips| {
            chip(chips, "k10temp").sensors[0].value = Some(92.0);
            chip(chips, "nvme").sensors[0].value = Some(91.85);
        });
        let parts = all(&machine);
        assert!(find(&parts, Kind::Cpu).near_limit().is_some());
        let Verdict::NearLimit(part, near) = verdict(&parts) else {
            panic!("tendría que avisar");
        };
        assert_eq!((part.kind, near.limit), (Kind::Ssd, 84.85));
    }

    #[test]
    fn the_warning_says_which_spot_of_the_card_it_is() {
        let _language = test_language("es");
        let machine = example(|chips| {
            let sensors = [
                ("edge", 80.0, Some(100.0)),
                ("junction", 107.0, Some(110.0)),
            ];
            add_amd_card(chips, &sensors);
        });
        let parts = all(&machine);
        let near = find(&parts, Kind::Graphics).near_limit().unwrap();
        assert_eq!((near.spot, near.limit), (Spot::Hotspot, 110.0));
    }

    #[test]
    fn a_machine_without_sensors_gives_no_opinion() {
        let _language = test_language("es");
        let machine = machine(Path::new("/no/existe"), |_| {});
        let parts = all(&machine);
        assert!(matches!(verdict(&parts), Verdict::NoReadings));
    }
}
