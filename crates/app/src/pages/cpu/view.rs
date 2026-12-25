//! El dibujo del chip con sus núcleos, lo que mide ahora y sus gráficos.

use super::sections;
use crate::app::Message;
use crate::fl;
use crate::format::{decimal, megahertz, or_nothing, percent};
use crate::hardware::Hardware;
use crate::live::ids;
use crate::machine::Machine;
use crate::pages::Context;
use crate::ui::{self, Chart, Drawing, Ruler, Scale, Tile, svg};
use cosmic::iced::Alignment;
use cosmic::widget::{column, container, row, text};
use cosmic::{Element, theme};
use cpuw_cpu::{Core, CoreKind, CoreSample, Power};

pub fn view<'a>(context: Context<'a>) -> Element<'a, Message> {
    let Context { machine, units, .. } = context;
    let usage = Chart::percent(fl!("usage"), machine.track(&ids::cpu_usage()));
    let mut charts = vec![context.chart_field(fl!("usage"), usage)];
    let temperature = ids::cpu_temperature();
    if let Some(track) = machine.track(&temperature) {
        let limit = machine.limit(&temperature);
        let chart = Chart::temperatures(
            [(fl!("temperature"), track)],
            limit.map(|celsius| (fl!("limit"), celsius)),
            units,
        );
        charts.insert(0, context.chart_field(fl!("temperature"), chart));
    }
    let title = context.title_block(fl!("page-cpu"), description(&machine.hardware));
    let live = [view_now(context), context.side_by_side(charts)];
    context.sheet(title, live, context.facts(sections(machine, units)))
}

/// `AMD Ryzen 5 5600G · 6 núcleos, 12 hilos`
fn description(hardware: &Hardware) -> String {
    let topology = &hardware.cpu.topology;
    let count = (!topology.cores.is_empty()).then(|| {
        fl!(
            "cpu-count",
            cores = topology.cores.len(),
            threads = topology.threads()
        )
    });
    let name = hardware.cpu_name().map(String::from);
    let parts: Vec<String> = [name, count].into_iter().flatten().collect();
    if parts.is_empty() {
        fl!("unknown")
    } else {
        parts.join(" · ")
    }
}

/// El dibujo del chip, con sus núcleos adentro, y lo más importante al lado.
fn view_now(context: Context<'_>) -> Element<'_, Message> {
    let temperature = context.machine.track(&ids::cpu_temperature());
    let has_color = temperature.is_some_and(|track| track.now.is_some());
    let has_cores = !context.machine.hardware.cpu.topology.cores.is_empty();
    let notes = [
        has_cores.then(|| fl!("cpu-tiles-note")),
        has_color.then(|| fl!("cpu-chip-note")),
    ];
    let note: Vec<String> = notes.into_iter().flatten().collect();
    let note = (!note.is_empty()).then(|| ui::field(ui::muted(text::caption(note.join(" ")))));
    let chip = move |room: f32| view_chip(context, room.min(320.0));
    let fields = view_temperature(context)
        .into_iter()
        .chain(meters(context.machine))
        .chain(note);
    context.beside(0.38, fl!("cpu-chip"), None, chip, ui::stacked(fields))
}

/// El chip, del color de su temperatura, con un casillero por núcleo.
fn view_chip(context: Context<'_>, side: f32) -> Element<'_, Message> {
    // El dibujo mide 320 × 320 y tiene un hueco de 250 × 250 en el medio.
    let machine = context.machine;
    let temperature = machine.track(&ids::cpu_temperature());
    let celsius = temperature.and_then(|track| track.now);
    let chip =
        Drawing::new(320.0, 320.0).picture(svg!("chip"), [0.0, 0.0, 320.0, 320.0], celsius.into());
    let samples = &machine.sample.cpu.cores;
    let cores = machine.hardware.cpu.topology.cores.iter().enumerate();
    let tiles = cores.map(|(i, core)| tile(core, samples.get(i))).collect();
    let tiles = container(ui::tiles(tiles, side * 250.0 / 320.0)).center(side);
    cosmic::iced::widget::stack![chip.view(side), tiles].into()
}

/// Un núcleo: su nombre, su frecuencia y el uso de cada uno de sus hilos.
fn tile(core: &Core, sample: Option<&CoreSample>) -> Tile {
    let number = core.number;
    let kind = match core.kind {
        CoreKind::Standard => None,
        CoreKind::Performance => Some("P"),
        CoreKind::Efficient => Some("E"),
        CoreKind::LowPower => Some("LP"),
    };
    let clock = sample.and_then(|sample| sample.clock);
    Tile {
        name: match kind {
            Some(kind) => fl!("cpu-core-kind", number = number, kind = kind),
            None => fl!("cpu-core", number = number),
        },
        short_name: format!("{}{number}", kind.unwrap_or_default()),
        value: or_nothing(clock, megahertz),
        short_value: or_nothing(clock, |clock| format!("{clock:.0}")),
        levels: match sample {
            Some(sample) => sample.threads.iter().map(|thread| thread.usage).collect(),
            None => vec![None; core.threads.len()],
        },
    }
}

/// La temperatura en grande, cuánto le falta para su límite y entre qué valores estuvo.
fn view_temperature(context: Context<'_>) -> Vec<Element<'_, Message>> {
    let units = context.units;
    let track = context.machine.track(&ids::cpu_temperature());
    let Some((track, celsius)) = track.and_then(|track| Some((track, track.now?))) else {
        return vec![ui::field(ui::muted(text::body(fl!("part-no-sensor"))))];
    };
    let limit = context.machine.limit(&ids::cpu_temperature());
    let to_limit = limit.map(|limit| {
        if units.is_at_limit(celsius, limit) {
            fl!("at-limit", limit = units.temperature(limit))
        } else {
            fl!("below-limit", difference = units.difference(celsius, limit))
        }
    });
    let title = row![
        ui::figure(&units.temperature(celsius), 44.0),
        column![text::body(fl!("temperature"))]
            .push_maybe(to_limit.map(|words| ui::muted(text::caption(words)))),
    ]
    .spacing(theme::spacing().space_s)
    .align_y(Alignment::Center);
    let ruler = Ruler {
        track,
        limit,
        units,
    };
    let now = column![title, ruler.view(), Scale::plain(units).view()];
    let mut cells = vec![
        (fl!("column-min"), track.min),
        (fl!("column-average"), track.average()),
        (fl!("column-max"), track.max),
    ];
    cells.extend(limit.map(|limit| (fl!("limit"), limit)));
    // En una ventana angosta, de a dos.
    let columns = if context.is_narrow() { 2 } else { cells.len() };
    let cells = cells.into_iter().map(|(name, celsius)| {
        let value = ui::figure(&units.temperature(celsius), 16.0);
        ui::cell(name, value)
    });
    vec![ui::field(now), ui::grid(cells.collect(), columns)]
}

fn meters(machine: &Machine) -> Vec<Element<'_, Message>> {
    let sample = &machine.sample.cpu;
    let usage = sample.usage;
    let fastest = machine.hardware.cpu.clock_range.map(|(_, max)| max);
    let clock_level = sample
        .clock
        .zip(fastest)
        .map(|(now, max)| 100.0 * now / max);
    let mut meters = vec![ui::meter(fl!("usage"), &or_nothing(usage, percent), usage)];
    let clock = or_nothing(sample.clock, megahertz);
    let clock = match fastest {
        Some(max) => fl!("with-max", now = clock, max = megahertz(max)),
        None => clock,
    };
    meters.push(ui::meter(fl!("clock"), &clock, clock_level));
    if let (Power::Watts(watts), Some(tdp)) = (sample.power, machine.hardware.cpu.tdp) {
        let level = 100.0 * watts / f64::from(tdp);
        let text = format!("{} W (TDP {tdp} W)", decimal(watts, 1));
        meters.push(ui::meter(fl!("power"), &text, Some(level)));
    }
    meters
}
