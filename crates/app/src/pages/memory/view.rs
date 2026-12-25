//! Cuánta memoria se usa, las ranuras y el módulo elegido.

use super::slots::view_slots;
use super::{memory_text, named_timings, slot_sections, timings_text, unlisted};
use crate::app::Message;
use crate::fl;
use crate::format::{amount, size};
use crate::live::{Kind, ids};
use crate::pages::Context;
use crate::ui::{self, Chart};
use cosmic::iced::Alignment;
use cosmic::widget::{Column, button, column, row, text};
use cosmic::{Element, font, theme};
use cpuw_memory::{Memory, Spd, Usage, spd};

pub fn view<'a>(context: Context<'a>) -> Element<'a, Message> {
    let machine = context.machine;
    let memory = &machine.hardware.memory;
    let selected = context.app.slot;
    let mut module = slot_sections(memory, selected);
    // Las velocidades se muestran con barras: ver `view_speeds`.
    module.truncate(1);
    let retry = can_retry(memory, selected)
        .then(|| button::standard(fl!("memory-read-again")).on_press(Message::ReadSpd));
    // Un módulo que la BIOS no cuenta no se está usando a ninguna velocidad.
    let is_used = unlisted(memory, selected).is_none();
    let current = memory.speed().filter(|_| is_used);
    let speeds = spd_of(memory, selected).map(|spd| view_speeds(context, spd, current));
    let title = context.title_block(fl!("page-memory"), memory_text(machine));
    let live = [
        Some(view_usage(context)),
        view_temperatures(context),
        view_slots(context, memory, selected),
    ];
    // Un equipo que no informa sus ranuras no tiene ese campo.
    let module = (!module.is_empty())
        .then(|| ui::stacked(context.facts(module).chain(retry.map(ui::field))).into());
    let installed = context.facts(vec![super::installed(memory)]);
    let data = module.into_iter().chain(speeds).chain(installed);
    context.sheet(title, live.into_iter().flatten(), data)
}

/// Cuánta se usa ahora y, al lado, el último rato.
fn view_usage(context: Context<'_>) -> Element<'_, Message> {
    let track = context.machine.track(&ids::memory_usage());
    let chart = context.chart_field(fl!("usage"), Chart::percent(fl!("usage"), track));
    let amounts = context.machine.sample.memory.map(amounts);
    context.side_by_side(amounts.into_iter().chain([chart]).collect())
}

fn amounts<'a>(usage: Usage) -> Element<'a, Message> {
    let level = |used: u64, total: u64| (total > 0).then(|| 100.0 * used as f64 / total as f64);
    let whole = |name: String, used: u64, total: u64| {
        ui::meter(name, &amount(used as f64, total as f64), level(used, total))
    };
    let part =
        |name: String, bytes: u64| ui::meter(name, &size(bytes as f64), level(bytes, usage.total));
    let has_swap = usage.swap_total > 0;
    let swap = has_swap.then(|| whole(fl!("memory-swap"), usage.swap_used, usage.swap_total));
    let meters = [
        whole(fl!("memory-used"), usage.used, usage.total),
        part(fl!("memory-available"), usage.available),
        part(fl!("memory-cached"), usage.cached),
    ];
    ui::stacked(meters.into_iter().chain(swap)).into()
}

/// Los módulos DDR5 miden su temperatura. No dicen en qué ranura están.
fn view_temperatures(context: Context<'_>) -> Option<Element<'_, Message>> {
    let temperatures = context.machine.temperatures();
    let lines: Vec<_> = temperatures
        .filter(|(group, ..)| group.kind == Kind::Memory)
        .map(|(group, _, track)| (group.title.clone(), track))
        .collect();
    if lines.is_empty() {
        return None;
    }
    let chart = Chart::temperatures(lines, None, context.units);
    Some(context.chart_field(fl!("temperature"), chart))
}

/// Lo que dice el chip de un módulo, si se pudo leer.
fn spd_of(memory: &Memory, index: usize) -> Option<&spd::Module> {
    match memory.slots.get(index) {
        Some(slot) => match &slot.module.as_ref()?.spd {
            Spd::Read(spd) => Some(spd),
            _ => None,
        },
        None => Some(&unlisted(memory, index)?.module),
    }
}

/// Las velocidades que admite el módulo, con una marca en la que se está usando.
fn view_speeds<'a>(
    context: Context<'a>,
    spd: &spd::Module,
    current: Option<u32>,
) -> Element<'a, Message> {
    let spacing = theme::spacing();
    let speeds = named_timings(spd);
    let fastest = speeds.iter().map(|(_, timings)| timings.speed).max();
    // Con algo de aire a la derecha, para que la marca se vea también en la más rápida.
    let end = f64::from(fastest.unwrap_or(0).max(current.unwrap_or(0))) * 1.05;
    let level = |speed: u32| 100.0 * f64::from(speed) / end;
    let mark = current.map(level);
    let rows = speeds.into_iter().map(|(name, timings)| {
        let bar = ui::marked_bar(Some(level(timings.speed)), mark);
        let name = text::body(name).font(font::semibold()).width(64.0);
        let words = text::body(timings_text(timings));
        if context.is_narrow() {
            let words = row![name, words].spacing(spacing.space_xs);
            column![words, bar].into()
        } else {
            row![name, bar, words.width(270.0)]
                .spacing(spacing.space_s)
                .align_y(Alignment::Center)
                .into()
        }
    });
    let mark = current.map(|speed| fl!("memory-speed-mark", speed = speed.to_string()));
    let content = Column::with_children(rows)
        .push_maybe(mark.map(|words| ui::muted(text::caption(words))))
        .push(ui::muted(text::caption(fl!("memory-speeds-note"))))
        .spacing(spacing.space_xs);
    ui::titled(fl!("memory-speeds"), None, content)
}

fn can_retry(memory: &Memory, index: usize) -> bool {
    let slot = memory.slots.get(index);
    let module = slot.and_then(|slot| slot.module.as_ref());
    module.is_some_and(|module| module.spd == Spd::Failed)
}
