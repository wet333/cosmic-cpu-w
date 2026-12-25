//! El dibujo de la placa de video con sus temperaturas, lo que está usando y sus gráficos.

use super::{gpu_sections, memory_text, with_max};
use crate::app::Message;
use crate::fl;
use crate::format::{decimal, megahertz, percent};
use crate::live::ids;
use crate::pages::Context;
use crate::ui::{self, Chart, Drawing, Heat, Label, TitleBlock, svg};
use cosmic::Element;
use cosmic::widget::segmented_button::SingleSelectModel;
use cpuw_gpu::{Gpu, Sample};
use cpuw_sensors::{SensorId, Track};

/// Las pestañas: una por placa de video.
pub fn tabs(gpus: &[Gpu]) -> SingleSelectModel {
    let mut model = SingleSelectModel::default();
    for (index, gpu) in gpus.iter().enumerate() {
        model.insert().text(gpu.name.clone()).data(index);
    }
    let main = gpus.iter().position(|gpu| gpu.primary).unwrap_or(0);
    model.activate_position(main as u16);
    model
}

pub fn view<'a>(context: Context<'a>) -> Element<'a, Message> {
    let machine = context.machine;
    let gpus = &machine.hardware.gpus;
    let tabs = &context.app.gpus;
    let selected = tabs.active_data::<usize>().copied().unwrap_or(0);
    let Some(gpu) = gpus.get(selected) else {
        let title = context.title_block(fl!("page-graphics"), fl!("gpu-none"));
        return context.sheet(title, [], []);
    };
    let tabs = ui::tab_bar(tabs).on_activate(Message::SelectGpu);
    let tabs = (gpus.len() > 1).then(|| tabs.into());
    // Una placa sin sensores no necesita un dibujo ni gráficos vacíos.
    let sample = machine.gpu_sample(&gpu.address);
    let now = sample.and_then(|sample| view_now(context, gpu, sample));
    let title = TitleBlock {
        tabs,
        ..context.title_block(fl!("page-graphics"), gpu.name.clone())
    };
    let facts = context.facts(gpu_sections(machine, gpu, context.units));
    let live = now.into_iter().chain(view_charts(context, gpu));
    context.sheet(title, live, facts)
}

/// `None` si no se mide nada.
fn view_now<'a>(context: Context<'a>, gpu: &Gpu, sample: &Sample) -> Option<Element<'a, Message>> {
    let meters = meters(gpu, sample);
    let has_meters = !meters.is_empty();
    let meters = ui::stacked(meters);
    // Con cualquiera de las tres temperaturas ya hay algo para mostrar.
    let temperatures = [
        sample.temperature,
        sample.hotspot,
        sample.memory_temperature,
    ];
    let has_drawing = temperatures.iter().any(Option::is_some);
    match (has_drawing, has_meters) {
        (false, false) => None,
        (false, true) => Some(meters.into()),
        (true, _) => {
            let board = view_board(context, temperatures);
            let draw = |room: f32| board.view(room.min(500.0));
            let note = Some(fl!("not-to-scale"));
            Some(context.beside(0.55, fl!("gpu-board"), note, draw, meters))
        }
    }
}

/// La placa sin su disipador: el chip, su punto más caliente y los chips de memoria.
fn view_board(context: Context, [chip, hotspot, memory]: [Option<f64>; 3]) -> Drawing<Message> {
    let label = |name: String, celsius: Option<f64>, position| Label {
        name,
        value: match celsius {
            Some(celsius) => context.units.temperature(celsius),
            None => fl!("no-data"),
        },
        position,
    };
    let whole = [0.0, 0.0, 480.0, 300.0];
    let mut drawing = Drawing::new(480.0, 300.0)
        .picture(svg!("graphics/board"), whole, Heat::Never)
        .picture(svg!("graphics/memory"), whole, memory.into())
        .picture(svg!("graphics/chip"), whole, chip.into())
        .label(label(fl!("page-memory"), memory, (40.0, 10.0)))
        .label(label(fl!("gpu-chip"), chip, (216.0, 262.0)));
    // Sin ese dato no se sabe ni dónde está: no se dibuja.
    if hotspot.is_some() {
        drawing = drawing
            .picture(svg!("graphics/hotspot"), whole, hotspot.into())
            .label(label(fl!("sensor-hotspot"), hotspot, (256.0, 10.0)));
    }
    drawing
}

/// Lo que esta placa informa, con su máximo si se conoce.
fn meters<'a>(gpu: &Gpu, sample: &Sample) -> Vec<Element<'a, Message>> {
    let details = &gpu.details;
    let watts = |watts: f64| format!("{} W", decimal(watts, 0));
    let level = |now: Option<f64>, max: Option<f64>| Some(100.0 * now? / max?);
    let with_level = |name, now: Option<f64>, max: Option<f64>, show: &dyn Fn(f64) -> String| {
        let text = with_max(now.map(show), max.map(show))?;
        Some(ui::meter(name, &text, level(now, max)))
    };
    let memory = memory_text(gpu, sample).map(|text| {
        let total = details.memory.map(|bytes| bytes as f64);
        let level = level(sample.memory_used, total);
        ui::meter(fl!("gpu-memory-used"), &text, level)
    });
    let percent_of = |name, now: Option<f64>| Some(ui::meter(name, &percent(now?), now));
    [
        percent_of(fl!("usage"), sample.usage),
        with_level(fl!("power"), sample.power, details.power_limit, &watts),
        with_level(
            fl!("clock"),
            sample.core_clock,
            details.max_core_clock.map(f64::from),
            &megahertz,
        ),
        memory,
        percent_of(fl!("sensor-fan"), sample.fan),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Todas las temperaturas en un gráfico, y el uso en otro. Uno abajo del otro: los nombres de las tres
/// temperaturas necesitan lugar.
fn view_charts<'a>(context: Context<'a>, gpu: &'a Gpu) -> Vec<Element<'a, Message>> {
    let track = |key: &str| -> Option<&'a Track> {
        context
            .machine
            .track(&SensorId::new(gpu.address.as_str(), key))
    };
    let lines = [
        (fl!("gpu-chip"), ids::TEMPERATURE),
        (fl!("sensor-hotspot"), ids::HOTSPOT),
        (fl!("page-memory"), ids::MEMORY_TEMPERATURE),
    ];
    let lines: Vec<_> = lines
        .into_iter()
        .filter_map(|(name, key)| Some((name, track(key)?)))
        .collect();
    let mut charts = Vec::new();
    if !lines.is_empty() {
        let limit = gpu.details.max_temperature;
        let limit = limit.map(|celsius| (fl!("gpu-chip-limit"), celsius));
        let chart = Chart::temperatures(lines, limit, context.units);
        charts.push(context.chart_field(fl!("temperatures"), chart));
    }
    if let Some(usage) = track(ids::USAGE) {
        let chart = Chart::percent(fl!("usage"), Some(usage));
        charts.push(context.chart_field(fl!("usage"), chart));
    }
    charts
}
