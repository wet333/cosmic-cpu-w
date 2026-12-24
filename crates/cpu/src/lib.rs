//! El procesador: qué es ([`Cpu`]) y qué está haciendo ([`Monitor`]).
//!
//! | Archivo | De qué se ocupa |
//! |---|---|
//! | `identity.rs` | El nombre, la familia y las instrucciones, de `/proc/cpuinfo`. |
//! | `models.rs` | La tabla que va de familia y modelo a nombre en clave, proceso y zócalo. |
//! | `socket.rs` | El zócalo. |
//! | `limits.rs` | La tabla de potencia (TDP) y temperatura máxima de los AMD de escritorio. |
//! | `instructions.rs` | Las instrucciones, con sus nombres conocidos. |
//! | `caches.rs` | Las cachés. |
//! | `topology.rs` | Los núcleos y qué hilos tiene cada uno. |
//! | `monitor.rs` | Lo que cambia: junta las frecuencias, el uso y el consumo en cada medición. |
//! | `clocks.rs` | Las frecuencias, el multiplicador y el reloj base. |
//! | `usage.rs` | El uso, de `/proc/stat`. |
//! | `power.rs` | El consumo, que el kernel suele reservar para root. |

mod caches;
mod clocks;
mod identity;
mod instructions;
mod limits;
mod models;
mod monitor;
mod power;
mod socket;
mod topology;
mod usage;

pub use caches::{Cache, CacheKind};
pub use monitor::{CoreSample, Monitor, Sample, ThreadSample};
pub use power::Power;
pub use topology::{Core, CoreKind, Topology};

use std::path::Path;

/// Lo que no cambia mientras la app está abierta.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cpu {
    /// Corto: `AMD Ryzen 5 5600G`.
    pub name: String,
    /// Como lo dice el procesador: `AMD Ryzen 5 5600G with Radeon Graphics`.
    pub specification: String,
    /// `Cezanne`. `None` si la tabla no lo conoce: nunca se adivina.
    pub codename: Option<&'static str>,
    /// `Zen 3`.
    pub architecture: Option<&'static str>,
    /// `7 nm`.
    pub process: Option<&'static str>,
    /// `AM4`.
    pub socket: Option<&'static str>,
    /// La potencia de diseño, en vatios.
    pub tdp: Option<u32>,
    /// La temperatura máxima de trabajo, en °C.
    pub max_temperature: Option<u32>,
    pub signature: Signature,
    /// `0xa500012`.
    pub microcode: Option<String>,
    /// Con sus nombres conocidos: `SSE4.2`, `AVX2`…
    pub instructions: Vec<&'static str>,
    pub topology: Topology,
    pub caches: Vec<Cache>,
    /// La frecuencia mínima y la máxima, en MHz.
    pub clock_range: Option<(f64, f64)>,
    /// Quién maneja la frecuencia: `amd-pstate-epp`, y con qué preferencia: `balance_performance`.
    pub clock_driver: Option<String>,
    pub clock_policy: Option<String>,
}

/// Los números que identifican al procesador, ya sumados como los da el kernel (`25` y `80`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Signature {
    pub family: u32,
    pub model: u32,
    pub stepping: u32,
}

impl Signature {
    /// La familia, partida en base y extendida (`F` y `19`, en hexadecimal).
    pub fn split_family(self) -> (u32, u32) {
        (self.family.min(0xF), self.family)
    }

    /// El modelo, partido en base y extendido (`0` y `50`, en hexadecimal).
    pub fn split_model(self) -> (u32, u32) {
        (self.model & 0xF, self.model)
    }
}

/// Lee todo lo que no cambia. `root` es `/`, o una carpeta de prueba.
///
/// El zócalo de los AMD se le pregunta al procesador y no sale de un archivo, así que
/// con una carpeta de prueba se usa el de la tabla.
pub fn read(root: &Path) -> Cpu {
    let identity = identity::read(root);
    let signature = identity.signature;
    let name = identity::short_name(&identity.specification);
    let model = identity
        .vendor
        .and_then(|vendor| models::find(vendor, signature));
    let socket = model.and_then(|model| socket::read(root, signature, &name, model));
    let limits = limits::read(root, identity.vendor, &name);
    let topology = topology::read(root);
    Cpu {
        codename: model.map(|model| models::codename(model, signature.stepping, socket)),
        architecture: model.map(|model| model.architecture),
        process: model.and_then(|model| model.process),
        socket,
        tdp: limits.tdp,
        max_temperature: limits.max_temperature,
        signature,
        microcode: identity.microcode,
        instructions: instructions::parse(&identity.flags),
        caches: caches::read(root, &topology),
        clock_range: clocks::range(root, &topology),
        clock_driver: clocks::driver(root),
        clock_policy: clocks::policy(root),
        topology,
        name,
        specification: identity.specification,
    }
}
