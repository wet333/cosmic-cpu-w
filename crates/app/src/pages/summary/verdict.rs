//! Lo primero que se busca al abrir la app: si está todo bien.

use crate::fl;
use crate::format::Units;
use crate::pages::Context;
use crate::parts::{NearLimit, Reading, Spot, Verdict};
use crate::ui::TitleBlock;

pub fn title_block<'a>(context: Context<'a>, verdict: Verdict) -> TitleBlock<'a> {
    let (title, detail) = words(&verdict, context.units);
    let icon = match verdict {
        Verdict::Fine(..) => Some("object-select-symbolic"),
        Verdict::NearLimit(..) => Some("dialog-warning-symbolic"),
        // Sin un límite para comparar, no hay nada que aprobar ni que advertir.
        Verdict::NoLimits(..) | Verdict::NoReadings => None,
    };
    TitleBlock {
        icon,
        ..context.title_block(title, detail)
    }
}

/// El título y la frase de abajo.
fn words(verdict: &Verdict, units: Units) -> (String, String) {
    match verdict {
        Verdict::NearLimit(part, near) => near_limit(&part.name, near, units),
        Verdict::Fine(part, reading) => (fl!("verdict-fine"), hottest(&part.name, reading, units)),
        Verdict::NoLimits(part, reading) => {
            (fl!("page-summary"), hottest(&part.name, reading, units))
        }
        Verdict::NoReadings => (fl!("page-summary"), fl!("verdict-no-readings")),
    }
}

fn hottest(part: &str, reading: &Reading, units: Units) -> String {
    let hottest = fl!(
        "verdict-hottest",
        part = part,
        temperature = units.temperature(reading.celsius),
        spot = selector(reading.spot)
    );
    if reading.sensor.limit.is_some() {
        hottest
    } else {
        format!("{hottest}. {}", fl!("verdict-unknown-limit"))
    }
}

fn near_limit(part: &str, near: &NearLimit, units: Units) -> (String, String) {
    let title = if units.is_at_limit(near.celsius, near.limit) {
        fl!("verdict-at-limit", part = part)
    } else {
        fl!("verdict-near-limit", part = part)
    };
    let detail = fl!(
        "verdict-near-limit-detail",
        temperature = units.temperature(near.celsius),
        spot = selector(near.spot),
        limit = units.temperature(near.limit)
    );
    (title, detail)
}

/// Con qué nombre se elige en los archivos de idioma la frase de cada lugar.
fn selector(spot: Spot) -> &'static str {
    match spot {
        Spot::Main => "main",
        Spot::Hotspot => "hotspot",
        Spot::Memory => "memory",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::test_language;
    use crate::machine::Machine;
    use crate::parts::{self, tests};

    fn words_about(machine: &Machine) -> (String, String) {
        let parts = parts::all(machine);
        words(&parts::verdict(&parts), Units::default())
    }

    #[test]
    fn a_machine_without_sensors_says_so() {
        let _language = test_language("es");
        let (_, detail) = words(&Verdict::NoReadings, Units::default());
        assert_eq!(detail, "Ninguna de estas partes informa su temperatura");
    }

    #[test]
    fn the_first_sentence_names_the_hottest_part() {
        let _language = test_language("es");
        let (title, detail) = words_about(&tests::example(|_| {}));
        assert_eq!(title, "Nada está cerca de su límite");
        assert_eq!(detail, "Lo más caliente: CPU, 75 °C");
    }

    #[test]
    fn a_limit_that_is_not_known_is_said() {
        let _language = test_language("es");
        let (title, detail) = words_about(&tests::example(|chips| {
            tests::chip(chips, "iwlwifi_1").sensors[0].value = Some(80.0);
        }));
        assert_eq!(title, "Nada está cerca de su límite");
        assert_eq!(
            detail,
            "Lo más caliente: Placa Wi-Fi, 80 °C. No hay un límite publicado para esa temperatura."
        );
    }

    #[test]
    fn being_near_a_limit_is_not_reaching_it() {
        let _language = test_language("es");
        let at = |celsius| {
            words_about(&tests::example(|chips| {
                tests::chip(chips, "k10temp").sensors[0].value = Some(celsius);
            }))
        };
        assert_eq!(at(92.0).0, "CPU está cerca de su límite");
        // En pantalla dice «95 °C», que es el límite.
        assert_eq!(at(94.6).0, "CPU llegó a su límite");
        assert_eq!(
            at(99.0).1,
            "Está a 99 °C, y su fabricante admite hasta 95 °C."
        );
    }
}
