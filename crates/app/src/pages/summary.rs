//! «Resumen»: cómo está el equipo ahora, qué tiene y qué conviene revisar.

use crate::advice;
use crate::app::Message;
use crate::fl;
use crate::format::{self, Units, channels_text};
use crate::hardware::Hardware;
use crate::live::ids;
use crate::machine::Machine;
use crate::pages::NARROW;
use crate::sheet::Section;
use crate::ui;
use cosmic::iced::Alignment;
use cosmic::widget::{column, row, settings, text};
use cosmic::{Element, theme};

pub fn sections(machine: &Machine) -> Vec<Section> {
    let hardware = &machine.hardware;
    let mut parts = Section::new(fl!("this-computer"))
        .or_unknown(fl!("page-cpu"), hardware.cpu_name())
        .or_unknown(fl!("page-board"), board_text(hardware))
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

fn board_text(hardware: &Hardware) -> Option<String> {
    let board = &hardware.board;
    let parts: Vec<&str> = [&board.maker, &board.model]
        .into_iter()
        .filter_map(|text| text.as_deref())
        .collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// `24 GB DDR4-2400 · Doble canal`
fn memory_text(machine: &Machine) -> String {
    let memory = &machine.hardware.memory;
    if memory.installed() == 0 {
        // La BIOS no dice qué módulos hay, como en una máquina virtual.
        let total = machine.sample.memory.map(|usage| usage.total as f64);
        return total.map_or_else(|| fl!("unknown"), format::size);
    }
    let size = format::size(memory.installed() as f64);
    let kind = memory.kind().unwrap_or_default();
    let name = match memory.speed() {
        Some(speed) => format!("{size} {kind}-{speed}"),
        None => format!("{size} {kind}"),
    };
    match memory.channels() {
        cpuw_memory::Channels::Unknown => name,
        channels => format!("{name} · {}", channels_text(channels)),
    }
}

pub fn view(machine: &Machine, units: Units, width: f32) -> Element<'_, Message> {
    let cards = cards(machine, units);
    let columns = if width < NARROW { 1 } else { cards.len() };
    let cards = ui::grid(cards, columns);
    let facts = sections(machine).into_iter().map(ui::section);
    column![cards]
        .extend(facts)
        .push(view_advice(&machine.hardware))
        .spacing(theme::spacing().space_m)
        .into()
}

/// Lo primero que se busca al abrir la app: cuánto trabajan y qué tan calientes están las partes.
fn cards(machine: &Machine, units: Units) -> Vec<Element<'_, Message>> {
    let temperature = |id| {
        machine
            .track(&id)
            .and_then(|track| track.now)
            .map(|value| units.temperature(value))
    };
    let memory = machine.sample.memory.map(|usage| {
        fl!(
            "amount-of",
            used = format::size(usage.used as f64),
            total = format::size(usage.total as f64)
        )
    });
    let mut cards = vec![
        ui::percent_card(
            fl!("page-cpu"),
            machine.track(&ids::cpu_usage()),
            temperature(ids::cpu_temperature()),
        ),
        ui::percent_card(
            fl!("page-memory"),
            machine.track(&ids::memory_usage()),
            memory,
        ),
    ];
    // De algunas marcas todavía no se sabe cuánto trabajan: no llevan una tarjeta vacía.
    if let Some(gpu) = machine.hardware.main_gpu()
        && let Some(usage) = machine.track(&ids::gpu_usage(&gpu.address))
    {
        cards.push(ui::percent_card(
            fl!("page-graphics"),
            Some(usage),
            temperature(ids::gpu_temperature(&gpu.address)),
        ));
    }
    cards
}

fn view_advice(hardware: &Hardware) -> Element<'_, Message> {
    let list = advice::all(hardware);
    let section = settings::section().title(fl!("advice-title"));
    if list.is_empty() {
        return section.add(text::body(fl!("advice-none"))).into();
    }
    let spacing = theme::spacing();
    list.into_iter()
        .fold(section, |section, advice| {
            let words = column![text::heading(advice.title), text::body(advice.detail)]
                .spacing(spacing.space_xxxs);
            let icon = cosmic::widget::icon::from_name("dialog-information-symbolic").size(16);
            section.add(
                row![icon, words]
                    .spacing(spacing.space_s)
                    .align_y(Alignment::Center),
            )
        })
        .into()
}
