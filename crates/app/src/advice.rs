//! «Para revisar»: lo que encontró cada crate de hardware, explicado con palabras.
//!
//! Las reglas viven en cada crate (`findings.rs`). Acá solo se escribe el texto.

use crate::fl;
use crate::format::{self, channels_text, profile_name};
use crate::hardware::Hardware;

#[derive(Clone, Debug, PartialEq)]
pub struct Advice {
    pub level: Level,
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Algo puede estar fallando.
    Problem,
    /// Todo funciona, pero podría ir más rápido.
    Tip,
}

impl Advice {
    fn new(title: String, detail: String) -> Self {
        Self {
            level: Level::Tip,
            title,
            detail,
        }
    }
}

pub fn all(hardware: &Hardware) -> Vec<Advice> {
    let memory = hardware.memory.findings().into_iter().map(about_memory);
    let gpus = hardware.gpus.iter().flat_map(|gpu| gpu.findings());
    memory.chain(gpus.map(about_gpu)).collect()
}

fn about_memory(finding: cpuw_memory::Finding) -> Advice {
    use cpuw_memory::Finding;
    match finding {
        Finding::ProfileOff {
            kind,
            current,
            rated,
        } => Advice::new(
            fl!("advice-profile-off", profile = profile_name(kind)),
            fl!(
                "advice-profile-off-detail",
                current = current.to_string(),
                rated = rated.to_string()
            ),
        ),
        Finding::BelowProfile {
            kind,
            current,
            rated,
        } => Advice::new(
            fl!("advice-below-profile", profile = profile_name(kind)),
            fl!(
                "advice-below-profile-detail",
                current = current.to_string(),
                rated = rated.to_string()
            ),
        ),
        Finding::UnlistedModule { address, size_mib } => Advice {
            level: Level::Problem,
            title: fl!("advice-unlisted-module"),
            detail: fl!(
                "advice-unlisted-module-detail",
                size = format::size(f64::from(size_mib) * 1024.0 * 1024.0),
                address = format!("{address:#04x}")
            ),
        },
        Finding::Channels(channels) => Advice::new(
            fl!("advice-channels"),
            fl!("advice-channels-detail", channels = channels_text(channels)),
        ),
    }
}

fn about_gpu(finding: cpuw_gpu::Finding) -> Advice {
    use cpuw_gpu::Finding;
    match finding {
        Finding::ResizableBarOff(bar) => Advice::new(
            fl!("advice-rebar"),
            fl!(
                "advice-rebar-detail",
                current = format::size(bar.current as f64)
            ),
        ),
        Finding::LinkLimited { card, system } => Advice::new(
            fl!("advice-link"),
            fl!(
                "advice-link-detail",
                card = format::link(card),
                system = format::link(system)
            ),
        ),
    }
}
