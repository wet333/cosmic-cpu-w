//! La memoria de los sensores: el valor de ahora, el mínimo, el máximo, el promedio y el último rato.
//!
//! No sabe de dónde salen los valores ni cómo se muestran. Cada medición empieza con
//! [`Sensors::next_reading`], anota sus lecturas con [`Sensors::record`] y se consulta con
//! [`Sensors::get`].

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
    /// Un lugar por medición, aunque no se haya podido leer: así cada uno es siempre el mismo rato.
    history: VecDeque<Option<f64>>,
}

impl Track {
    /// Cuántas mediciones guarda [`Track::history`].
    pub const HISTORY: usize = 60;

    fn new(quantity: Quantity, value: f64) -> Self {
        Self {
            quantity,
            now: None,
            min: value,
            max: value,
            sum: 0.0,
            count: 0,
            history: VecDeque::from([None]),
        }
    }

    /// Un lugar vacío para la próxima lectura.
    fn leave_gap(&mut self) {
        if self.history.len() == Self::HISTORY {
            self.history.pop_front();
        }
        self.history.push_back(None);
    }

    /// Ocupa el último lugar.
    fn push(&mut self, value: f64) {
        self.now = Some(value);
        self.min = self.min.min(value);
        self.max = self.max.max(value);
        self.sum += value;
        self.count += 1;
        if let Some(last) = self.history.back_mut() {
            *last = Some(value);
        }
    }

    pub fn average(&self) -> f64 {
        self.sum / f64::from(self.count.max(1))
    }

    /// Las últimas mediciones, la más nueva al final. `None` son las que no se pudieron leer.
    pub fn history(&self) -> &VecDeque<Option<f64>> {
        &self.history
    }
}

/// Todos los sensores que se leyeron alguna vez.
#[derive(Clone, Debug, Default)]
pub struct Sensors {
    tracks: HashMap<SensorId, Track>,
}

impl Sensors {
    /// Empieza una medición. El sensor que no se anote queda sin valor actual, pero conserva su
    /// mínimo, su máximo y su promedio.
    pub fn next_reading(&mut self) {
        for track in self.tracks.values_mut() {
            track.now = None;
            track.leave_gap();
        }
    }

    /// Pasó un rato sin medir: lo de antes y lo de después no van seguidos en la historia.
    pub fn leave_gap(&mut self) {
        self.tracks.values_mut().for_each(Track::leave_gap);
    }

    /// Vacía la historia, y conserva lo demás. Hace falta si cambia cada cuánto se mide: cada lugar de la
    /// historia es siempre el mismo rato.
    pub fn forget_history(&mut self) {
        for track in self.tracks.values_mut() {
            track.history.clear();
        }
    }

    /// Anota una lectura. Con `None` no hace nada.
    pub fn record(&mut self, id: SensorId, quantity: Quantity, value: Option<f64>) {
        if let Some(value) = value.filter(|value| value.is_finite()) {
            let track = self.tracks.entry(id);
            track
                .or_insert_with(|| Track::new(quantity, value))
                .push(value);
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
            sensors.next_reading();
            sensors.record(id(), Quantity::Temperature, *value);
        }
        sensors
    }

    #[test]
    fn forgetting_the_history_keeps_min_max_and_average() {
        let mut sensors = sensors(&[Some(50.0), Some(70.0)]);
        sensors.forget_history();
        let track = sensors.get(&id()).unwrap();
        assert!(track.history().is_empty());
        assert_eq!((track.min, track.max, track.average()), (50.0, 70.0, 60.0));
        sensors.next_reading();
        sensors.record(id(), Quantity::Temperature, Some(60.0));
        assert_eq!(sensors.get(&id()).unwrap().history(), &[Some(60.0)]);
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
        assert_eq!(track.history(), &[Some(50.0), None]);
    }

    #[test]
    fn a_pause_leaves_a_gap_in_the_history() {
        let mut sensors = sensors(&[Some(50.0)]);
        sensors.leave_gap();
        assert_eq!(sensors.get(&id()).unwrap().now, Some(50.0));
        sensors.next_reading();
        sensors.record(id(), Quantity::Temperature, Some(60.0));
        let track = sensors.get(&id()).unwrap();
        assert_eq!(track.history(), &[Some(50.0), None, Some(60.0)]);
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
        assert_eq!(history.front(), Some(&Some(1.0)));
    }

    #[test]
    fn reset_starts_again() {
        let mut sensors = sensors(&[Some(90.0)]);
        sensors.reset();
        sensors.record(id(), Quantity::Temperature, Some(40.0));
        assert_eq!(sensors.get(&id()).unwrap().max, 40.0);
    }
}
