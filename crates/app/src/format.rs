//! De los datos a texto, con su unidad y en el idioma elegido.
//!
//! Los tamaños se cuentan de a 1024 pero se escriben «GB», como en la caja de un módulo de RAM.

use crate::{fl, i18n};
use cpuw_board::Date;
use cpuw_gpu::Link;
use cpuw_memory::Channels;
use cpuw_memory::spd::ProfileKind;
use cpuw_sensors::{Quantity, Track};

/// Lo que se muestra mientras no hay un valor. Nunca un cero: parecería una medición.
pub const NOTHING: &str = "—";

/// En qué unidades prefiere ver las cosas quien usa la app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Units {
    pub fahrenheit: bool,
}

impl Units {
    pub fn temperature(self, celsius: f64) -> String {
        if self.fahrenheit {
            format!("{:.0} °F", celsius * 1.8 + 32.0)
        } else {
            format!("{celsius:.0} °C")
        }
    }

    pub fn show(self, quantity: Quantity, value: f64) -> String {
        match quantity {
            Quantity::Temperature => self.temperature(value),
            Quantity::Percent => percent(value),
            Quantity::Clock => megahertz(value),
            Quantity::Power => format!("{} W", decimal(value, 1)),
            Quantity::Voltage => format!("{} V", decimal(value, 3)),
            Quantity::Current => format!("{} A", decimal(value, 2)),
            Quantity::Fan => format!("{value:.0} rpm"),
            Quantity::Size => size(value),
        }
    }

    pub fn show_or_nothing(self, quantity: Quantity, value: Option<f64>) -> String {
        value.map_or_else(|| NOTHING.into(), |value| self.show(quantity, value))
    }

    /// Las cuatro columnas de la tabla de sensores: el valor, el mínimo, el máximo y el promedio.
    pub fn columns(self, track: &Track) -> [String; 4] {
        let show = |value| self.show(track.quantity, value);
        [
            self.show_or_nothing(track.quantity, track.now),
            show(track.min),
            show(track.max),
            show(track.average()),
        ]
    }
}

/// Un número con decimales, con coma o punto según el idioma.
pub fn decimal(value: f64, digits: usize) -> String {
    let text = format!("{value:.digits$}");
    if i18n::uses_decimal_comma() {
        text.replace('.', ",")
    } else {
        text
    }
}

/// Como [`decimal`], pero sin decimales si son ceros: `24` y no `24.0`.
fn short_decimal(value: f64) -> String {
    let digits = if (value - value.round()).abs() < 0.05 {
        0
    } else {
        1
    };
    decimal(value, digits)
}

pub fn percent(value: f64) -> String {
    format!("{value:.0} %")
}

pub fn megahertz(value: f64) -> String {
    format!("{value:.0} MHz")
}

/// Un tamaño en bytes: `24 GB`, `256 MB`.
pub fn size(bytes: f64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{} {}", short_decimal(value), UNITS[unit])
}

/// `PCIe 4.0 x16`
pub fn link(link: Link) -> String {
    match link.generation() {
        Some(generation) => format!("PCIe {generation}.0 x{}", link.width),
        None => format!("PCIe x{}", link.width),
    }
}

/// En el orden de cada idioma: `20/03/2021` o `2021-03-20`.
pub fn date(date: Date) -> String {
    let pad = |number: u8| format!("{number:02}");
    fl!(
        "date",
        year = date.year.to_string(),
        month = pad(date.month),
        day = pad(date.day)
    )
}

pub fn profile_name(kind: ProfileKind) -> &'static str {
    match kind {
        ProfileKind::Xmp => "XMP",
        ProfileKind::Expo => "EXPO",
    }
}

pub fn channels_text(channels: Channels) -> String {
    match channels {
        Channels::Unknown => fl!("unknown"),
        Channels::Even(1) => fl!("channels-single"),
        Channels::Even(2) => fl!("channels-dual"),
        Channels::Even(count) => fl!("channels-many", count = count),
        Channels::Uneven { dual, single } => fl!(
            "channels-uneven",
            dual = size(dual as f64),
            single = size(single as f64)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::test_language;

    #[test]
    fn sizes_use_the_largest_unit_that_fits() {
        let _language = test_language("en");
        assert_eq!(size(0.0), "0 B");
        assert_eq!(size(256.0 * 1024.0 * 1024.0), "256 MB");
        assert_eq!(size(24.0 * 1024f64.powi(3)), "24 GB");
        assert_eq!(size(14.32 * 1024f64.powi(3)), "14.3 GB");
        assert_eq!(size(4096.0 * 1024f64.powi(4)), "4096 TB");
    }

    #[test]
    fn spanish_uses_a_decimal_comma() {
        let _language = test_language("es");
        assert_eq!(decimal(1.35, 2), "1,35");
        let units = Units::default();
        assert_eq!(units.show(Quantity::Power, 45.25), "45,2 W");
    }

    #[test]
    fn dates_follow_the_language() {
        let day = Date {
            year: 2021,
            month: 3,
            day: 20,
        };
        {
            let _language = test_language("es");
            assert_eq!(date(day), "20/03/2021");
        }
        let _language = test_language("en");
        assert_eq!(date(day), "2021-03-20");
    }

    #[test]
    fn missing_values_are_not_zeros() {
        let units = Units { fahrenheit: true };
        assert_eq!(units.show_or_nothing(Quantity::Temperature, None), "—");
        assert_eq!(
            units.show_or_nothing(Quantity::Temperature, Some(100.0)),
            "212 °F"
        );
    }
}
