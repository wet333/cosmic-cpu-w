//! «Resumen»: cómo está el equipo ahora, qué conviene revisar y qué tiene.

mod map;
mod temperatures;
mod verdict;
mod view;

use crate::app::Message;
use crate::fl;
use crate::live::Kind;
use crate::machine::Machine;
use crate::pages::Page;
use crate::pages::board::board_text;
use crate::pages::memory::memory_text;
use crate::parts::{Missing, Part};
use crate::sheet::Section;

pub use view::view;

pub fn sections(machine: &Machine) -> Vec<Section> {
    let hardware = &machine.hardware;
    let mut parts = Section::new(fl!("this-computer"))
        .or_unknown(fl!("page-cpu"), hardware.cpu_name())
        .or_unknown(fl!("page-board"), board_text(&hardware.board))
        .row(fl!("page-memory"), memory_text(machine));
    for gpu in &hardware.gpus {
        parts = parts.row(fl!("page-graphics"), &gpu.name);
    }
    let system = &hardware.system;
    vec![
        parts
            .maybe(fl!("system"), system.name.as_ref())
            .maybe(fl!("kernel"), system.kernel.as_ref()),
    ]
}

/// Lo que hace una parte cuando se la señala o se la toca, en el mapa y en la lista. Al tocarla se abre
/// la página que cuenta más de ella.
fn messages(part: &Part) -> [Message; 3] {
    let open = match part.kind {
        Kind::Cpu => Message::SelectPage(Page::Cpu),
        Kind::Memory => Message::SelectPage(Page::Memory),
        // La que no se mide ahora se mide en «Sensores», y eso dice su fila.
        Kind::Graphics if part.missing != Some(Missing::NotNow) => Message::ShowGpu(part.id.into()),
        // En «Sensores» está el comando para cargar el driver que falta.
        Kind::Board if part.missing != Some(Missing::NoDriver) => Message::SelectPage(Page::Board),
        _ => Message::SelectPage(Page::Sensors),
    };
    Message::touching(part.id, open)
}
