//! Lo que cambia todo el tiempo: un hilo propio mide cada tanto y manda cada medición a la ventana.

use cosmic::iced::Subscription;
use cosmic::iced::futures::channel::mpsc;
use cosmic::iced::futures::{SinkExt, Stream};
use cosmic::iced::stream;
use cpuw_hwmon::Chip;
use cpuw_memory::Usage;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Una medición de todo el equipo.
#[derive(Clone, Debug, Default)]
pub struct Sample {
    pub cpu: cpuw_cpu::Sample,
    pub memory: Option<Usage>,
    pub gpus: Vec<cpuw_gpu::Sample>,
    pub chips: Vec<Chip>,
}

/// Qué medir y cada cuánto.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Plan {
    pub root: PathBuf,
    pub interval: Duration,
    /// Ver [`cpuw_gpu::Options`].
    pub secondary_gpus: bool,
    pub unofficial_sensors: bool,
}

/// Cuánto se espera entre las dos primeras lecturas. El uso es una diferencia entre dos: sin esto la
/// primera medición saldría sin uso.
const WARM_UP: Duration = Duration::from_millis(250);

pub struct Sampler {
    root: PathBuf,
    cpu: cpuw_cpu::Monitor,
    gpus: cpuw_gpu::Monitor,
    gpu_options: cpuw_gpu::Options,
    /// Las placas de video que no hay que tocar, para que puedan dormirse.
    skipped_gpus: Vec<String>,
}

impl Sampler {
    /// Prepara todo y hace la primera lectura. Tarda [`WARM_UP`].
    pub fn start(plan: &Plan) -> Self {
        let mut cpu = cpuw_cpu::Monitor::new(&plan.root);
        cpu.sample();
        std::thread::sleep(WARM_UP);
        let gpus = cpuw_gpu::Monitor::new(&plan.root);
        let skipped_gpus = if plan.secondary_gpus {
            Vec::new()
        } else {
            gpus.secondary()
        };
        Self {
            root: plan.root.clone(),
            cpu,
            gpus,
            skipped_gpus,
            gpu_options: cpuw_gpu::Options {
                secondary: plan.secondary_gpus,
                unofficial: plan.unofficial_sensors,
            },
        }
    }

    pub fn sample(&mut self) -> Sample {
        let root: &Path = &self.root;
        Sample {
            cpu: self.cpu.sample(),
            memory: cpuw_memory::usage(root),
            gpus: self.gpus.sample(self.gpu_options),
            chips: cpuw_hwmon::read(root, &self.skipped_gpus),
        }
    }
}

/// Mide según `plan` hasta que la ventana deje de escuchar.
///
/// iced reconoce la suscripción por el valor de `plan`: si cambia, corta esta y arranca otra.
pub fn subscription(plan: Plan) -> Subscription<Sample> {
    Subscription::run_with(plan, |plan| samples(plan.clone()))
}

fn samples(plan: Plan) -> impl Stream<Item = Sample> {
    stream::channel(1, async move |mut window: mpsc::Sender<Sample>| {
        let (sender, mut receiver) = tokio::sync::mpsc::channel(1);
        let thread = std::thread::Builder::new()
            .name("sampler".into())
            .spawn(move || {
                let mut sampler = Sampler::start(&plan);
                // `blocking_send` falla cuando ya nadie escucha: así termina el hilo.
                while sender.blocking_send(sampler.sample()).is_ok() {
                    std::thread::sleep(plan.interval);
                }
            });
        if let Err(e) = thread {
            tracing::error!("no se pudo crear el hilo que mide: {e}");
        }
        while let Some(sample) = receiver.recv().await {
            if window.send(sample).await.is_err() {
                break;
            }
        }
    })
}
