//! «CPU»: qué procesador es, cómo está trabajando y qué hace cada núcleo.

mod view;

use crate::fl;
use crate::format::{self, NOTHING, Units, decimal, megahertz, or_nothing, percent};
use crate::hardware::Hardware;
use crate::live::ids;
use crate::machine::Machine;
use crate::sheet::Section;
use cpuw_cpu::{Cache, CacheKind, Core, CoreKind, Cpu, Power, Signature};
use cpuw_sensors::Quantity;

pub use view::view;

pub fn sections(machine: &Machine, units: Units) -> Vec<Section> {
    let cpu = &machine.hardware.cpu;
    let mut sections = vec![
        identity(&machine.hardware, units),
        now(machine, units),
        caches(cpu),
        signature(cpu),
        instructions(cpu),
    ];
    // Lo que este equipo no informa no deja una ficha vacía.
    sections.retain(|section| !section.rows.is_empty());
    sections
}

fn identity(hardware: &Hardware, units: Units) -> Section {
    let cpu = &hardware.cpu;
    let topology = &cpu.topology;
    let has_cores = !topology.cores.is_empty();
    let long_name = (cpu.specification != cpu.name).then_some(&cpu.specification);
    Section::new(fl!("cpu-processor"))
        .or_unknown(fl!("name"), hardware.cpu_name())
        .maybe(fl!("cpu-specification"), long_name)
        .or_unknown(fl!("cpu-codename"), cpu.codename)
        .maybe(fl!("architecture"), cpu.architecture)
        .maybe(fl!("cpu-process"), cpu.process)
        .maybe(fl!("cpu-socket"), cpu.socket)
        .or_unknown(
            fl!("cpu-cores"),
            has_cores.then(|| cores_text(&topology.cores)),
        )
        .or_unknown(
            fl!("cpu-threads"),
            has_cores.then(|| topology.threads().to_string()),
        )
        .maybe(fl!("cpu-tdp"), cpu.tdp.map(|watts| format!("{watts} W")))
        .maybe(
            fl!("max-temperature"),
            cpu.max_temperature
                .map(|celsius| units.temperature(f64::from(celsius))),
        )
}

/// `6`, o `8 P + 16 E` si no son todos iguales.
fn cores_text(cores: &[Core]) -> String {
    let count = |kind| cores.iter().filter(|core| core.kind == kind).count();
    let parts: Vec<String> = [
        (CoreKind::Performance, "P"),
        (CoreKind::Efficient, "E"),
        (CoreKind::LowPower, "LP"),
    ]
    .into_iter()
    .filter(|(kind, _)| count(*kind) > 0)
    .map(|(kind, letter)| format!("{} {letter}", count(kind)))
    .collect();
    if parts.is_empty() {
        cores.len().to_string()
    } else {
        parts.join(" + ")
    }
}

fn now(machine: &Machine, units: Units) -> Section {
    let cpu = &machine.hardware.cpu;
    let sample = &machine.sample.cpu;
    let temperature = machine
        .track(&ids::cpu_temperature())
        .and_then(|track| track.now)
        .map(|value| units.temperature(value));
    let power = match sample.power {
        Power::Watts(watts) => Some(units.show(Quantity::Power, watts)),
        Power::Measuring => Some(NOTHING.into()),
        Power::NeedsRoot => Some(fl!("needs-root")),
        Power::Unsupported => None,
    };
    // CPU-W no tiene cómo leer el voltaje: Linux lo reserva para el administrador. Si el procesador
    // tampoco informa su consumo, es muy viejo o es virtual, y no hay nada reservado.
    let voltage = (sample.power != Power::Unsupported).then(|| fl!("needs-root"));
    let section = Section::new(fl!("now"))
        .row(fl!("cpu-clock"), or_nothing(sample.clock, megahertz))
        .maybe(
            fl!("cpu-multiplier"),
            sample
                .multiplier
                .map(|ratio| format!("× {}", decimal(ratio, 2))),
        )
        .maybe(
            fl!("cpu-bus"),
            sample.bus.map(|clock| format!("{} MHz", decimal(clock, 2))),
        )
        .maybe(
            fl!("cpu-clock-range"),
            cpu.clock_range
                .map(|(min, max)| format!("{min:.0} – {max:.0} MHz")),
        )
        .row(fl!("usage"), or_nothing(sample.usage, percent))
        .maybe(fl!("temperature"), temperature)
        .maybe(fl!("power"), power)
        .maybe(fl!("cpu-voltage"), voltage)
        .maybe(fl!("cpu-clock-policy"), cpu.clock_policy.as_ref())
        .maybe(fl!("cpu-clock-driver"), cpu.clock_driver.as_ref());
    // Sin un driver de frecuencia, el número sale de otro lado y la aclaración no vale.
    if cpu.clock_driver.is_some() {
        section.note(fl!("cpu-clock-note"))
    } else {
        section
    }
}

fn caches(cpu: &Cpu) -> Section {
    cpu.caches
        .iter()
        .fold(Section::new(fl!("cpu-caches")), |section, cache| {
            section.row(cache_name(cache), cache_text(cache))
        })
}

fn cache_name(cache: &Cache) -> String {
    match cache.kind {
        CacheKind::Data => fl!("cpu-cache-data", level = cache.level),
        CacheKind::Instruction => fl!("cpu-cache-instructions", level = cache.level),
        CacheKind::Unified => format!("L{}", cache.level),
    }
}

/// `6 × 32 KB, 8 vías, líneas de 64 B`
fn cache_text(cache: &Cache) -> String {
    let size = format::size(f64::from(cache.size_kib) * 1024.0);
    let size = match cache.count {
        1 => size,
        count => format!("{count} × {size}"),
    };
    fl!(
        "cpu-cache-text",
        size = size,
        ways = cache.ways,
        line = cache.line_size
    )
}

/// Los números que identifican al procesador, en hexadecimal y partidos en base y extendido.
fn signature(cpu: &Cpu) -> Section {
    let section = Section::new(fl!("cpu-signature"));
    if cpu.signature == Signature::default() {
        return section;
    }
    let (family, extended_family) = cpu.signature.split_family();
    let (model, extended_model) = cpu.signature.split_model();
    section
        .row(fl!("cpu-family"), format!("{family:X}"))
        .row(fl!("cpu-model"), format!("{model:X}"))
        .row(fl!("cpu-stepping"), format!("{:X}", cpu.signature.stepping))
        .row(fl!("cpu-extended-family"), format!("{extended_family:X}"))
        .row(fl!("cpu-extended-model"), format!("{extended_model:X}"))
        .maybe(fl!("cpu-microcode"), cpu.microcode.as_ref())
}

fn instructions(cpu: &Cpu) -> Section {
    let list = (!cpu.instructions.is_empty()).then(|| cpu.instructions.join(", "));
    Section::new(fl!("cpu-instructions")).maybe(fl!("cpu-supported"), list)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cores(kinds: &[(CoreKind, usize)]) -> Vec<Core> {
        let core = |kind| Core {
            number: 0,
            kind,
            threads: vec![0],
        };
        kinds
            .iter()
            .flat_map(|(kind, count)| vec![core(*kind); *count])
            .collect()
    }

    #[test]
    fn hybrid_processors_say_how_many_of_each_kind() {
        assert_eq!(cores_text(&cores(&[(CoreKind::Standard, 6)])), "6");
        let hybrid = cores(&[(CoreKind::Performance, 8), (CoreKind::Efficient, 16)]);
        assert_eq!(cores_text(&hybrid), "8 P + 16 E");
    }
}
