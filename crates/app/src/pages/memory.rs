//! «Memoria»: cuánta hay y cuánta se usa, y qué dice cada módulo de sí mismo.

mod slots;
mod view;

use crate::fl;
use crate::format::{amount, channels_text, decimal, profile_name, size};
use crate::machine::Machine;
use crate::sheet::Section;
use cpuw_memory::spd::{self, Timings};
use cpuw_memory::{Channels, Memory, Module, Slot, Spd, Unlisted, Usage};

pub use view::view;

/// Cuántas velocidades estándar se muestran, empezando por la más rápida. Un módulo trae hasta diez.
const JEDEC_ROWS: usize = 4;

/// La ranura que se muestra al abrir la página: la primera que tenga algo.
pub fn first_used(memory: &Memory) -> usize {
    let is_used = |slot: &Slot| slot.module.is_some();
    memory.slots.iter().position(is_used).unwrap_or(0)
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

/// `24 GB DDR4-2400 · Doble canal`
pub fn memory_text(machine: &Machine) -> String {
    let memory = &machine.hardware.memory;
    if memory.installed() == 0 {
        // La BIOS no dice qué módulos hay, como en una máquina virtual.
        let total = machine.sample.memory.map(|usage| usage.total as f64);
        return total.map_or_else(|| fl!("unknown"), size);
    }
    let size = size(memory.installed() as f64);
    let name = match (memory.kind(), memory.speed()) {
        (Some(kind), Some(speed)) => format!("{size} {kind}-{speed}"),
        (Some(kind), None) => format!("{size} {kind}"),
        (None, _) => size,
    };
    match memory.channels() {
        Channels::Unknown => name,
        channels => format!("{name} · {}", channels_text(channels)),
    }
}

/// Un módulo que la BIOS no cuenta. Su número sigue después del de la última ranura.
fn unlisted(memory: &Memory, index: usize) -> Option<&Unlisted> {
    memory.unlisted.get(index.checked_sub(memory.slots.len())?)
}

fn unlisted_name(unlisted: &Unlisted) -> String {
    let address = format!("{:#04x}", unlisted.address);
    fl!("memory-unlisted", address = address)
}

/// Las fichas del informe. La ventana dibuja solo la del módulo elegido y la de la memoria instalada: el
/// uso y las velocidades los muestra con barras, en `memory/view.rs`.
pub fn sections(machine: &Machine) -> Vec<Section> {
    let memory = &machine.hardware.memory;
    let slots = shown_slots(memory).into_iter().map(|(index, _)| index);
    let first_unlisted = memory.slots.len();
    let unlisted = first_unlisted..first_unlisted + memory.unlisted.len();
    let modules = slots
        .chain(unlisted)
        .flat_map(|index| slot_sections(memory, index));
    let mut sections = vec![installed(memory)];
    sections.extend(machine.sample.memory.map(now));
    sections.extend(modules);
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
    let swap = amount(usage.swap_used as f64, usage.swap_total as f64);
    Section::new(fl!("now"))
        .row(fl!("memory-used"), size(usage.used as f64))
        .row(fl!("memory-available"), size(usage.available as f64))
        .row(fl!("memory-cached"), size(usage.cached as f64))
        .row(fl!("memory-total"), size(usage.total as f64))
        .maybe(fl!("memory-swap"), (usage.swap_total > 0).then_some(swap))
}

/// Las fichas de un módulo: primero van las ranuras y después los módulos sin ranura.
fn slot_sections(memory: &Memory, index: usize) -> Vec<Section> {
    if let Some(slot) = memory.slots.get(index) {
        return match &slot.module {
            Some(module) => module_sections(slot_name(memory, slot), module),
            None => vec![Section::new(&slot.name).row(fl!("memory-slot"), fl!("memory-empty"))],
        };
    }
    unlisted(memory, index)
        .map(unlisted_sections)
        .unwrap_or_default()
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
    let section = Section::new(fl!("memory-speeds")).note(fl!("memory-speeds-note"));
    named_timings(spd)
        .into_iter()
        .fold(section, |section, (name, timings)| {
            section.row(name, timings_text(timings))
        })
}

/// Primero los perfiles del fabricante y después las velocidades estándar, de la más rápida a la más
/// lenta.
fn named_timings(spd: &spd::Module) -> Vec<(String, &Timings)> {
    let profiles = spd.profiles.iter().map(|profile| {
        let name = format!("{} {}", profile_name(profile.kind), profile.number);
        (name, &profile.timings)
    });
    let standard = spd.jedec.iter().rev().take(JEDEC_ROWS);
    profiles
        .chain(standard.map(|timings| ("JEDEC".to_string(), timings)))
        .collect()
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
    fn a_machine_without_slots_has_no_module_facts() {
        assert_eq!(first_used(&Memory::default()), 0);
        assert!(slot_sections(&Memory::default(), 0).is_empty());
    }
}
