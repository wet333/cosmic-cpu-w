//! «Placa de video»: qué placa es, cómo está conectada y cómo está trabajando.

use crate::app::Message;
use crate::fl;
use crate::format::{self, Units, decimal, megahertz, percent, size};
use crate::live::ids;
use crate::machine::Machine;
use crate::pages::activity;
use crate::sheet::Section;
use crate::ui;
use cosmic::widget::segmented_button::SingleSelectModel;
use cosmic::widget::{self, column, text};
use cosmic::{Element, theme};
use cpuw_gpu::{Gpu, Limit, ResizableBar, Sample, Status};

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

pub fn sections(machine: &Machine, units: Units) -> Vec<Section> {
    let gpus = &machine.hardware.gpus;
    gpus.iter()
        .flat_map(|gpu| gpu_sections(machine, gpu, units))
        .collect()
}

fn gpu_sections(machine: &Machine, gpu: &Gpu, units: Units) -> Vec<Section> {
    let sample = machine.gpu_sample(&gpu.address);
    let mut sections = vec![identity(gpu), memory(gpu), connection(gpu, sample)];
    sections.push(match sample {
        Some(sample) => now(gpu, sample, units),
        // Todavía no llegó una medición, o es una placa secundaria y no se está mirando.
        None => Section::new(fl!("now")).row(fl!("gpu-state"), fl!("gpu-not-measured")),
    });
    // Lo que esta placa no informa no deja una ficha vacía.
    sections.retain(|section| !section.rows.is_empty());
    sections
}

fn identity(gpu: &Gpu) -> Section {
    let details = &gpu.details;
    let section = Section::new(fl!("page-graphics"))
        .row(fl!("name"), &gpu.name)
        .maybe(fl!("gpu-chip"), gpu.chip.as_ref())
        .maybe(fl!("architecture"), details.architecture.as_ref())
        .maybe(fl!("gpu-shaders"), details.shaders.map(|n| n.to_string()))
        .maybe(fl!("gpu-board-maker"), gpu.board_maker.as_ref())
        .row(
            fl!("gpu-device-id"),
            format!("{} (rev {:02X})", gpu.device_id, gpu.revision),
        )
        .maybe(fl!("gpu-driver"), driver_text(gpu))
        .maybe(fl!("gpu-vbios"), details.vbios.as_ref());
    match gpu.status {
        Status::Ready => section,
        Status::Asleep => section.note(fl!("gpu-was-asleep")),
        Status::Basic => section.note(fl!("gpu-basic")),
        Status::NoDriver => section.note(fl!("gpu-no-driver")),
        Status::NeedsRestart => section.note(fl!("gpu-needs-restart")),
    }
}

/// `nvidia 620.85.02`
fn driver_text(gpu: &Gpu) -> Option<String> {
    let driver = gpu.driver.as_ref()?;
    Some(match &gpu.details.driver_version {
        Some(version) => format!("{driver} {version}"),
        None => driver.clone(),
    })
}

fn memory(gpu: &Gpu) -> Section {
    let details = &gpu.details;
    Section::new(fl!("gpu-memory"))
        .maybe(fl!("size"), details.memory.map(|bytes| size(bytes as f64)))
        .maybe(
            fl!("gpu-bus-width"),
            details.bus_width.map(|bits| format!("{bits} bits")),
        )
        .maybe(
            fl!("gpu-bandwidth"),
            details.bandwidth.map(|speed| format!("{speed:.0} GB/s")),
        )
}

fn connection(gpu: &Gpu, sample: Option<&Sample>) -> Section {
    let now = sample.and_then(|sample| sample.link);
    Section::new(fl!("gpu-connection"))
        .maybe(fl!("link-card"), gpu.card_link.map(format::link))
        .maybe(fl!("link-system"), gpu.system_link.map(format::link))
        .maybe(fl!("link-now"), now.map(format::link))
        .maybe("Resizable BAR", gpu.resizable_bar.map(rebar_text))
        .note(fl!("link-note"))
}

fn rebar_text(bar: ResizableBar) -> String {
    let current = size(bar.current as f64);
    if bar.is_on() {
        fl!("rebar-on", size = current)
    } else {
        fl!("rebar-off", size = current)
    }
}

fn now(gpu: &Gpu, sample: &Sample, units: Units) -> Section {
    let section = Section::new(fl!("now"));
    if sample.asleep {
        return section.row(fl!("gpu-state"), fl!("gpu-asleep"));
    }
    let details = &gpu.details;
    let clock = |now: Option<f64>, max: Option<u32>| {
        with_max(now.map(megahertz), max.map(|max| megahertz(f64::from(max))))
    };
    let celsius = |value: Option<f64>| value.map(|value| units.temperature(value));
    let watts = |value: Option<f64>| value.map(|value| format!("{} W", decimal(value, 0)));
    let bytes = |value: Option<f64>| value.map(size);
    section
        .maybe(
            fl!("gpu-core-clock"),
            clock(sample.core_clock, details.max_core_clock),
        )
        .maybe(
            fl!("gpu-memory-clock"),
            clock(sample.memory_clock, details.max_memory_clock),
        )
        .maybe(fl!("usage"), sample.usage.map(percent))
        .maybe(
            fl!("gpu-memory-used"),
            with_max(
                bytes(sample.memory_used),
                bytes(details.memory.map(|bytes| bytes as f64)),
            ),
        )
        .maybe(
            fl!("temperature"),
            with_max(
                celsius(sample.temperature),
                celsius(details.max_temperature),
            ),
        )
        .maybe(fl!("sensor-hotspot"), celsius(sample.hotspot))
        .maybe(
            fl!("sensor-memory-temperature"),
            celsius(sample.memory_temperature),
        )
        .maybe(
            fl!("power"),
            with_max(watts(sample.power), watts(details.power_limit)),
        )
        .maybe(
            fl!("sensor-voltage"),
            sample
                .voltage
                .map(|volts| format!("{} V", decimal(volts, 3))),
        )
        .maybe(fl!("sensor-fan"), sample.fan.map(percent))
        .maybe(
            fl!("gpu-state"),
            sample.performance_state.map(|state| format!("P{state}")),
        )
        .maybe(fl!("gpu-limit"), sample.limit.map(limit_text))
}

/// `1935 MHz (máx. 2130 MHz)`
fn with_max(now: Option<String>, max: Option<String>) -> Option<String> {
    let now = now?;
    Some(match max {
        Some(max) => fl!("with-max", now = now, max = max),
        None => now,
    })
}

fn limit_text(limit: Limit) -> String {
    match limit {
        Limit::None => fl!("limit-none"),
        Limit::Idle => fl!("limit-idle"),
        Limit::Power => fl!("limit-power"),
        Limit::Temperature => fl!("limit-temperature"),
        Limit::Hardware => fl!("limit-hardware"),
        Limit::Settings => fl!("limit-settings"),
    }
}

pub fn view<'a>(
    machine: &'a Machine,
    units: Units,
    tabs: &'a SingleSelectModel,
    width: f32,
) -> Element<'a, Message> {
    let gpus = &machine.hardware.gpus;
    let selected = tabs.active_data::<usize>().copied().unwrap_or(0);
    let Some(gpu) = gpus.get(selected) else {
        return text::body(fl!("gpu-none")).into();
    };
    let mut page = column![].spacing(theme::spacing().space_m);
    if gpus.len() > 1 {
        page = page.push(widget::tab_bar::horizontal(tabs).on_activate(Message::SelectGpu));
    }
    // Una placa sin sensores no necesita un gráfico vacío.
    let temperature = ids::gpu_temperature(&gpu.address);
    if machine.track(&temperature).is_some() {
        let usage = ids::gpu_usage(&gpu.address);
        page = page.push(activity(machine, &usage, &temperature, units, width));
    }
    page.extend(
        gpu_sections(machine, gpu, units)
            .into_iter()
            .map(ui::section),
    )
    .into()
}
