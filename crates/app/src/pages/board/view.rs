//! El dibujo de la placa madre, con un número en cada lugar que este equipo ocupa.

use super::{board_text, sections};
use crate::app::Message;
use crate::fl;
use crate::format::{self, NOTHING};
use crate::live::Kind;
use crate::machine::Machine;
use crate::pages::memory::memory_text;
use crate::pages::{Context, Page};
use crate::ui::{self, Balloon, Callout, Drawing, Heat, Item, svg};
use cosmic::Element;
use cosmic::widget::text;

/// Un lugar de la placa madre y lo que hay puesto en él.
struct Place {
    /// Dónde va su número en el dibujo, que mide 360 × 400.
    center: (f32, f32),
    name: String,
    content: String,
    /// Dónde se cuenta más.
    page: Page,
}

pub fn view<'a>(context: Context<'a>) -> Element<'a, Message> {
    let machine = context.machine;
    let board = &machine.hardware.board;
    let name = board_text(board).unwrap_or_else(|| fl!("unknown"));
    // Las placas de las notebooks tienen formas muy distintas: ese dibujo sería inventado.
    let map = (!board.is_portable).then(|| view_map(context));
    let title = context.title_block(fl!("page-board"), name);
    context.sheet(title, map, context.facts(sections(machine)))
}

/// Solo los lugares que se sabe que están ocupados, de arriba abajo.
fn places(machine: &Machine) -> Vec<Place> {
    let hardware = &machine.hardware;
    let mut places = vec![Place {
        center: (151.0, 101.0),
        name: fl!("cpu-processor"),
        content: match (hardware.cpu_name(), hardware.cpu.socket) {
            (Some(name), Some(socket)) => format!("{name} · {socket}"),
            (name, _) => name.unwrap_or(NOTHING).to_string(),
        },
        page: Page::Cpu,
    }];
    if hardware.memory.installed() > 0 && !hardware.memory.is_soldered() {
        places.push(Place {
            center: (249.0, 104.0),
            name: fl!("page-memory"),
            content: memory_text(machine),
            page: Page::Memory,
        });
    }
    if let Some(ssd) = machine.groups.iter().find(|group| group.kind == Kind::Ssd) {
        places.push(Place {
            center: (149.0, 178.0),
            name: fl!("part-ssd"),
            content: ssd.title.clone(),
            page: Page::Sensors,
        });
    }
    if let Some(gpu) = hardware.gpus.iter().find(|gpu| !gpu.is_integrated) {
        places.push(Place {
            center: (149.0, 216.0),
            name: fl!("page-graphics"),
            content: match gpu.system_link {
                Some(port) => format!("{} · {}", gpu.name, format::link(port)),
                None => gpu.name.clone(),
            },
            page: Page::Graphics,
        });
    }
    if let Some(chipset) = &hardware.board.chipset {
        places.push(Place {
            center: (271.0, 288.0),
            name: fl!("board-chipset"),
            content: chipset.clone(),
            page: Page::Board,
        });
    }
    places
}

fn view_map(context: Context<'_>) -> Element<'_, Message> {
    let places = places(context.machine);
    let pointed = context.app.pointed.as_deref();
    let whole = [0.0, 0.0, 360.0, 400.0];
    let mut drawing = Drawing::new(360.0, 400.0).picture(svg!("board"), whole, Heat::Never);
    let mut list = vec![ui::band(fl!("map-parts"), None)];
    for (i, place) in places.into_iter().enumerate() {
        let number = i + 1;
        let id = format!("place-{number}");
        let balloon = Balloon {
            number,
            heat: Heat::Never,
            is_pointed: pointed == Some(id.as_str()),
        };
        let messages = Message::touching(&id, Message::SelectPage(place.page));
        drawing = drawing.callout(Callout {
            balloon,
            center: place.center,
            targets: Vec::new(),
            value: None,
            shapes: Vec::new(),
            messages: messages.clone(),
        });
        let item = Item {
            balloon,
            name: place.name,
            detail: Some(place.content),
            value: None,
            messages,
        };
        list.push(item.view());
    }
    list.push(ui::field(ui::muted(text::caption(fl!("board-note")))));
    let draw = |room: f32| drawing.view(room.min(400.0));
    let note = Some(fl!("not-to-scale"));
    context.beside(0.4, fl!("board-plan"), note, draw, ui::stacked(list))
}
