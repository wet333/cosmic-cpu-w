//! «Memoria»: cuánta hay y cuánta se usa, y qué dice cada módulo de sí mismo.

use crate::app::Message;
use crate::fl;
use crate::format::{channels_text, decimal, percent, profile_name, size};
use crate::live::ids;
use crate::machine::Machine;
use crate::sheet::Section;
use crate::ui;
use cosmic::widget::segmented_button::SingleSelectModel;
use cosmic::widget::{self, column};
use cosmic::{Element, theme};
use cpuw_memory::spd::{self, Timings};
use cpuw_memory::{Channels, Memory, Module, Slot, Spd, Unlisted, Usage};

/// Cuántas velocidades estándar se muestran, empezando por la más rápida. Un módulo trae hasta diez.
const JEDEC_ROWS: usize = 4;

/// Las pestañas: una por ranura, y una por cada módulo que la BIOS no informa.
pub fn tabs(memory: &Memory) -> SingleSelectModel {
    let mut model = SingleSelectModel::default();
    let shown = shown_slots(memory);
    for (index, slot) in &shown {
        model.insert().text(slot_name(memory, slot)).data(*index);
    }
    for (index, unlisted) in memory.unlisted.iter().enumerate() {
        let name = unlisted_name(unlisted);
        model.insert().text(name).data(memory.slots.len() + index);
    }
    let first_used = shown.iter().position(|(_, slot)| slot.module.is_some());
    model.activate_position(first_used.unwrap_or(0) as u16);
    model
}

/// Las ranuras, con su número. De la memoria soldada alcanza con una parte: son todas iguales.
fn shown_slots(memory: &Memory) -> Vec<(usize, &Slot)> {
    let mut slots: Vec<_> = memory.slots.iter().enumerate().collect();
    if memory.is_soldered() {
        slots.truncate(1);
    }
    slots
}

fn slot_name(memory: &Memory, slot: &Slot) -> String {
    if memory.is_soldered() {
        fl!("memory-each-part")
    } else {
        slot.name.clone()
    }
}

fn unlisted_name(unlisted: &Unlisted) -> String {
    format!("SPD {:#04x}", unlisted.address)
}

pub fn sections(machine: &Machine) -> Vec<Section> {
    let memory = &machine.hardware.memory;
    let slots = shown_slots(memory).into_iter().map(|(index, _)| index);
    let unlisted = (0..memory.unlisted.len()).map(|index| memory.slots.len() + index);
    let mut sections = general(machine);
    sections.extend(
        slots
            .chain(unlisted)
            .flat_map(|index| slot_sections(memory, index)),
    );
    sections
}

/// Las fichas que no dependen de la ranura elegida.
fn general(machine: &Machine) -> Vec<Section> {
    let mut sections = vec![installed(&machine.hardware.memory)];
    sections.extend(machine.sample.memory.map(now));
    sections
}

fn installed(memory: &Memory) -> Section {
    let used = memory.modules().count();
    let slots = if memory.is_soldered() {
        fl!("memory-soldered")
    } else {
        fl!("amount-of", used = used, total = memory.slots.len())
    };
    let speed = memory.speed();
    let channels = memory.channels();
    // Una máquina virtual no tiene tiempos: su memoria dice ser «RAM», no DDR.
    let has_timings = memory.kind().is_some_and(|kind| kind.contains("DDR"));
    let timings = has_timings.then(|| fl!("needs-root"));
    let section = Section::new(fl!("memory-installed"))
        .or_unknown(fl!("memory-type"), memory.kind())
        .or_unknown(
            fl!("size"),
            (used > 0).then(|| size(memory.installed() as f64)),
        )
        .or_unknown(
            fl!("memory-speed"),
            speed.map(|speed| format!("{speed} MT/s")),
        )
        // La memoria DDR manda dos datos por ciclo: la frecuencia real es la mitad.
        .maybe(
            fl!("memory-frequency"),
            speed.map(|speed| format!("{} MHz", speed / 2)),
        )
        .row(fl!("memory-channels"), channels_text(channels))
        .maybe(
            fl!("memory-slots"),
            (!memory.slots.is_empty()).then_some(slots),
        )
        .maybe(
            fl!("memory-max"),
            memory.max_capacity.map(|bytes| size(bytes as f64)),
        )
        .maybe(fl!("memory-current-timings"), timings);
    if channels == Channels::Unknown {
        section
    } else {
        section.note(fl!("memory-channels-note"))
    }
}

fn now(usage: Usage) -> Section {
    let swap = fl!(
        "amount-of",
        used = size(usage.swap_used as f64),
        total = size(usage.swap_total as f64)
    );
    Section::new(fl!("now"))
        .row(fl!("memory-used"), size(usage.used as f64))
        .row(fl!("memory-available"), size(usage.available as f64))
        .row(fl!("memory-cached"), size(usage.cached as f64))
        .row(fl!("memory-total"), size(usage.total as f64))
        .maybe(fl!("memory-swap"), (usage.swap_total > 0).then_some(swap))
}

/// Las fichas de una pestaña: primero van las ranuras y después los módulos sin ranura.
fn slot_sections(memory: &Memory, index: usize) -> Vec<Section> {
    if let Some(slot) = memory.slots.get(index) {
        return match &slot.module {
            Some(module) => module_sections(slot_name(memory, slot), module),
            None => vec![Section::new(&slot.name).row(fl!("memory-module"), fl!("memory-empty"))],
        };
    }
    match memory.unlisted.get(index - memory.slots.len()) {
        Some(unlisted) => unlisted_sections(unlisted),
        None => Vec::new(),
    }
}

fn module_sections(title: String, module: &Module) -> Vec<Section> {
    let mut facts = Section::new(title)
        .row(fl!("size"), size(module.size as f64))
        .or_unknown(fl!("maker"), module.maker.as_ref())
        .or_unknown(fl!("memory-part-number"), module.part_number.as_ref())
        .maybe(fl!("memory-type"), module.kind.as_ref())
        .maybe(fl!("memory-ranks"), module.ranks.map(|n| n.to_string()))
        .row(fl!("memory-ecc"), yes_or_no(module.ecc));
    match &module.spd {
        Spd::Read(spd) => {
            facts = add_spd_facts(facts, spd);
            vec![facts, speeds(spd)]
        }
        Spd::Pending => vec![facts.note(fl!("memory-spd-pending"))],
        Spd::Missing => vec![facts.note(fl!("memory-spd-missing"))],
        Spd::Failed => vec![facts.note(fl!("memory-spd-failed"))],
    }
}

fn unlisted_sections(unlisted: &Unlisted) -> Vec<Section> {
    let spd = &unlisted.module;
    let facts = Section::new(unlisted_name(unlisted))
        .row(fl!("size"), size(f64::from(spd.size_mib) * 1024.0 * 1024.0))
        .or_unknown(fl!("maker"), spd.maker)
        .row(fl!("memory-part-number"), &spd.part_number);
    let facts = add_spd_facts(facts, spd).note(fl!("memory-unlisted-note"));
    vec![facts, speeds(spd)]
}

/// Lo que solo se sabe leyendo el chip del módulo.
fn add_spd_facts(facts: Section, spd: &spd::Module) -> Section {
    facts
        .maybe(fl!("memory-form"), spd.form)
        .maybe(fl!("memory-chip-maker"), spd.chip_maker)
        .maybe(
            fl!("memory-made"),
            spd.made
                .map(|(year, week)| fl!("memory-made-text", week = week, year = year.to_string())),
        )
}

/// Las velocidades que admite el módulo. No son las que está usando ahora.
fn speeds(spd: &spd::Module) -> Section {
    let mut section = Section::new(fl!("memory-speeds")).note(fl!("memory-speeds-note"));
    for profile in &spd.profiles {
        let name = format!("{} {}", profile_name(profile.kind), profile.number);
        section = section.row(name, timings_text(&profile.timings));
    }
    for timings in spd.jedec.iter().rev().take(JEDEC_ROWS) {
        section = section.row("JEDEC", timings_text(timings));
    }
    section
}

/// `3200 MT/s · 16-18-18-36-74 · 1,35 V`: CL, tRCD, tRP, tRAS y tRC.
fn timings_text(t: &Timings) -> String {
    let volts = decimal(f64::from(t.volts), 2);
    format!(
        "{} MT/s · {}-{}-{}-{}-{} · {volts} V",
        t.speed, t.cl, t.trcd, t.trp, t.tras, t.trc
    )
}

fn yes_or_no(value: bool) -> String {
    if value { fl!("yes") } else { fl!("no") }
}

pub fn view<'a>(machine: &'a Machine, tabs: &'a SingleSelectModel) -> Element<'a, Message> {
    let memory = &machine.hardware.memory;
    let usage = machine.track(&ids::memory_usage());
    let mut page = column![ui::detailed_card(fl!("usage"), usage, percent)]
        .extend(general(machine).into_iter().map(ui::section))
        .spacing(theme::spacing().space_m);
    // Una abajo de la otra: los nombres de las ranuras suelen ser largos.
    if tabs.len() > 1 {
        page = page.push(widget::tab_bar::vertical(tabs).on_activate(Message::SelectSlot));
    }
    let Some(index) = tabs.active_data::<usize>().copied() else {
        return page.into();
    };
    page = page.extend(slot_sections(memory, index).into_iter().map(ui::section));
    if can_retry(memory, index) {
        let retry = widget::button::standard(fl!("memory-read-again")).on_press(Message::ReadSpd);
        page = page.push(retry);
    }
    page.into()
}

fn can_retry(memory: &Memory, index: usize) -> bool {
    let module = memory
        .slots
        .get(index)
        .and_then(|slot| slot.module.as_ref());
    module.is_some_and(|module| module.spd == Spd::Failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::test_language;

    #[test]
    fn timings_read_like_the_label_on_the_box() {
        let _language = test_language("es");
        let timings = Timings {
            speed: 3200,
            cl: 16,
            trcd: 18,
            trp: 18,
            tras: 36,
            trc: 74,
            volts: 1.35,
        };
        assert_eq!(
            timings_text(&timings),
            "3200 MT/s · 16-18-18-36-74 · 1,35 V"
        );
    }

    #[test]
    fn a_machine_without_slots_has_no_tabs() {
        assert!(tabs(&Memory::default()).active_data::<usize>().is_none());
    }
}
