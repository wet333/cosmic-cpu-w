//! «Placa madre»: la placa, su BIOS y el puerto de la placa de video.

use crate::app::Message;
use crate::fl;
use crate::format;
use crate::machine::Machine;
use crate::sheet::Section;
use crate::ui;
use cosmic::widget::column;
use cosmic::{Element, theme};
use cpuw_board::{Bios, Board};
use cpuw_gpu::Gpu;

pub fn sections(machine: &Machine) -> Vec<Section> {
    let hardware = &machine.hardware;
    let mut sections = vec![identity(&hardware.board), bios(&hardware.board.bios)];
    let mut ports = hardware
        .gpus
        .iter()
        .filter_map(|gpu| graphics_port(machine, gpu));
    sections.extend(ports.next());
    sections
}

fn identity(board: &Board) -> Section {
    Section::new(fl!("page-board"))
        .or_unknown(fl!("maker"), board.maker.as_ref())
        .or_unknown(fl!("model"), board.model.as_ref())
        .maybe(fl!("board-version"), board.version.as_ref())
        .maybe(fl!("board-chipset"), board.chipset.as_ref())
        .maybe(fl!("board-chipset-device"), board.chipset_device.as_ref())
        .maybe(fl!("board-host-bridge"), board.host_bridge.as_ref())
}

fn bios(bios: &Bios) -> Section {
    Section::new("BIOS")
        .or_unknown(fl!("maker"), bios.maker.as_ref())
        .or_unknown(fl!("version"), bios.version.as_ref())
        .or_unknown(fl!("bios-date"), bios.date.map(format::date))
}

/// `None` si la placa de video está dentro del procesador: no usa ningún puerto.
fn graphics_port(machine: &Machine, gpu: &Gpu) -> Option<Section> {
    let port = gpu.system_link?;
    let now = machine.gpu_sample(&gpu.address).and_then(|gpu| gpu.link);
    Some(
        Section::new(fl!("board-graphics-port"))
            .row(fl!("link-system"), format::link(port))
            .maybe(fl!("link-card"), gpu.card_link.map(format::link))
            .maybe(fl!("link-now"), now.map(format::link))
            .note(fl!("link-note")),
    )
}

pub fn view(machine: &Machine) -> Element<'_, Message> {
    column(sections(machine).into_iter().map(ui::section))
        .spacing(theme::spacing().space_m)
        .into()
}
