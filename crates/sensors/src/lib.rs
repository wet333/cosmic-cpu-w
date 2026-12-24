//! La memoria de los sensores: el valor de ahora, el mínimo, el máximo, el promedio y el último rato.
//!
//! No sabe de dónde salen los valores ni cómo se muestran. Cada lectura se anota con
//! [`Sensors::record`] y se consulta con [`Sensors::get`].

use std::collections::{HashMap, VecDeque};

/// Qué mide un sensor. Alcanza para saber con qué unidad mostrarlo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Quantity {
    /// Grados Celsius.
    Temperature,
    /// De 0 a 100.
    Percent,
    /// Megahercios.
    Clock,
    /// Vatios.
    Power,
    /// Voltios.
    Voltage,
    /// Amperios.
    Current,
    /// Vueltas por minuto.
    Fan,
    /// Bytes.
    Size,
}

/// Qué sensor es. No cambia entre lecturas ni con el idioma.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SensorId {
    /// De qué parte del equipo: `cpu`, `memory`, `0000:01:00.0`…
    pub device: String,
    /// Cuál de sus sensores: `usage`, `temp1`…
    pub key: String,
}

impl SensorId {
    pub fn new(device: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            device: device.into(),
            key: key.into(),
        }
    }
}

/// Todo lo que se sabe de un sensor desde que se abrió la app (o desde [`Sensors::reset`]).
#[derive(Clone, Debug)]
pub struct Track {
    pub quantity: Quantity,
    /// La última lectura. `None` si esta vez no se pudo leer.
    pub now: Option<f64>,
    pub min: f64,
    pub max: f64,
    sum: f64,
    count: u32,
    history: VecDeque<f64>,
}

impl Track {
    /// Cuántas lecturas guarda [`Track::history`].
    pub const HISTORY: usize = 60;

    fn new(quantity: Quantity, value: f64) -> Self {
        Self {
            quantity,
            now: None,
            min: value,
            max: value,
            sum: 0.0,
            count: 0,
            history: VecDeque::with_capacity(Self::HISTORY),
        }
    }

    fn push(&mut self, value: f64) {
        self.now = Some(value);
        self.min = self.min.min(value);
        self.max = self.max.max(value);
        self.sum += value;
        self.count += 1;
        if self.history.len() == Self::HISTORY {
            self.history.pop_front();
        }
        self.history.push_back(value);
    }

    pub fn average(&self) -> f64 {
        self.sum / f64::from(self.count.max(1))
    }

    /// Las últimas lecturas, la más nueva al final.
    pub fn history(&self) -> &VecDeque<f64> {
        &self.history
    }
}

/// Todos los sensores que se leyeron alguna vez.
#[derive(Clone, Debug, Default)]
pub struct Sensors {
    tracks: HashMap<SensorId, Track>,
}

impl Sensors {
    /// Anota una lectura. Con `None` el sensor queda sin valor actual, pero conserva su mínimo, su
    /// máximo y su promedio.
    pub fn record(&mut self, id: SensorId, quantity: Quantity, value: Option<f64>) {
        match value.filter(|v| v.is_finite()) {
            Some(value) => self
                .tracks
                .entry(id)
                .or_insert_with(|| Track::new(quantity, value))
                .push(value),
            None => {
                if let Some(track) = self.tracks.get_mut(&id) {
                    track.now = None;
                }
            }
        }
    }

    /// Lo que se sabe de un sensor. `None` si nunca se pudo leer.
    pub fn get(&self, id: &SensorId) -> Option<&Track> {
        self.tracks.get(id)
    }

    /// Olvida mínimos, máximos, promedios e historia: la próxima lectura empieza de cero.
    pub fn reset(&mut self) {
        self.tracks.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id() -> SensorId {
        SensorId::new("cpu", "temperature")
    }

    fn sensors(values: &[Option<f64>]) -> Sensors {
        let mut sensors = Sensors::default();
        for value in values {
            sensors.record(id(), Quantity::Temperature, *value);
        }
        sensors
    }

    #[test]
    fn keeps_min_max_and_average() {
        let sensors = sensors(&[Some(50.0), Some(70.0), Some(60.0)]);
        let track = sensors.get(&id()).unwrap();
        assert_eq!(track.now, Some(60.0));
        assert_eq!((track.min, track.max, track.average()), (50.0, 70.0, 60.0));
    }

    #[test]
    fn a_failed_reading_only_clears_the_current_value() {
        let sensors = sensors(&[Some(50.0), None]);
        let track = sensors.get(&id()).unwrap();
        assert_eq!(track.now, None);
        assert_eq!((track.min, track.max, track.average()), (50.0, 50.0, 50.0));
    }

    #[test]
    fn a_sensor_never_read_does_not_exist() {
        assert!(sensors(&[None, Some(f64::NAN)]).get(&id()).is_none());
    }

    #[test]
    fn history_drops_the_oldest() {
        let values: Vec<_> = (0..=Track::HISTORY).map(|i| Some(i as f64)).collect();
        let sensors = sensors(&values);
        let history = sensors.get(&id()).unwrap().history();
        assert_eq!(history.len(), Track::HISTORY);
        assert_eq!(history.front(), Some(&1.0));
    }

    #[test]
    fn reset_starts_again() {
        let mut sensors = sensors(&[Some(90.0)]);
        sensors.reset();
        sensors.record(id(), Quantity::Temperature, Some(40.0));
        assert_eq!(sensors.get(&id()).unwrap().max, 40.0);
    }
}
