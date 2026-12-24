//! Todo lo que se sabe del equipo en este momento. Es lo que miran las páginas y el informe.

use crate::hardware::Hardware;
use crate::live::{self, Group};
use crate::sampler::Sample;
use cpuw_sensors::{SensorId, Sensors, Track};

pub struct Machine {
    /// Lo que no cambia.
    pub hardware: Hardware,
    /// La última medición.
    pub sample: Sample,
    /// Los sensores de la última medición, con su nombre y agrupados por equipo.
    pub groups: Vec<Group>,
    /// El mínimo, el máximo y la historia de cada uno.
    sensors: Sensors,
}

impl Machine {
    pub fn new(hardware: Hardware) -> Self {
        Self {
            hardware,
            sample: Sample::default(),
            groups: Vec::new(),
            sensors: Sensors::default(),
        }
    }

    /// Anota una medición nueva.
    pub fn take(&mut self, sample: Sample) {
        self.groups = live::groups(&self.hardware, &sample);
        self.sample = sample;
        self.record();
    }

    fn record(&mut self) {
        for sensor in self.groups.iter().flat_map(Group::all) {
            self.sensors
                .record(sensor.id.clone(), sensor.quantity, sensor.value);
        }
    }

    /// Vuelve a escribir los nombres de los sensores, en el idioma elegido.
    pub fn translate(&mut self) {
        self.groups = live::groups(&self.hardware, &self.sample);
    }

    /// La memoria de un sensor. `None` si nunca se pudo leer.
    pub fn track(&self, id: &SensorId) -> Option<&Track> {
        self.sensors.get(id)
    }

    pub fn gpu_sample(&self, address: &str) -> Option<&cpuw_gpu::Sample> {
        self.sample.gpus.iter().find(|gpu| gpu.address == address)
    }

    /// Una placa de video dormía cuando se leyó el hardware, y ya despertó: recién ahora se le puede
    /// preguntar qué es.
    pub fn a_gpu_woke_up(&self) -> bool {
        let sleepers = self.hardware.gpus.iter();
        sleepers
            .filter(|gpu| gpu.status == cpuw_gpu::Status::Asleep)
            .filter_map(|gpu| self.gpu_sample(&gpu.address))
            .any(|sample| !sample.asleep)
    }

    /// Los mínimos, máximos y promedios vuelven a empezar, desde la última medición: así la tabla no
    /// queda vacía hasta la próxima, que en pausa no llega nunca.
    pub fn reset_sensors(&mut self) {
        self.sensors.reset();
        self.record();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::ids;
    use std::path::Path;

    fn machine_with_usage(readings: &[f64]) -> Machine {
        let mut machine = Machine::new(Hardware::read(Path::new("/no/existe")));
        for usage in readings {
            let mut sample = Sample::default();
            sample.cpu.usage = Some(*usage);
            machine.take(sample);
        }
        machine
    }

    #[test]
    fn a_reset_starts_from_the_last_reading() {
        let mut machine = machine_with_usage(&[90.0, 10.0]);
        machine.reset_sensors();
        let track = machine.track(&ids::cpu_usage()).unwrap();
        assert_eq!((track.now, track.max), (Some(10.0), 10.0));
    }
}
