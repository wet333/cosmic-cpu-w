//! La página: cómo están las temperaturas, el mapa, cuánto se usa cada cosa, los consejos y las fichas.

use super::{sections, temperatures, verdict};
use crate::advice::{self, Advice, Level};
use crate::app::Message;
use crate::fl;
use crate::format;
use crate::live::ids;
use crate::machine::Machine;
use crate::pages::Context;
use crate::parts;
use crate::ui;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{button, column, icon, row, text};
use cosmic::{Element, theme};

pub fn view<'a>(context: Context<'a>) -> Element<'a, Message> {
    let machine = context.machine;
    let parts = parts::all(machine);
    let title = verdict::title_block(context, parts::verdict(&parts));
    let live = [
        temperatures::view(context, &parts),
        context.side_by_side(usage(machine)),
    ];
    let facts = context.facts(sections(machine));
    context.sheet(title, live, view_advice(context).into_iter().chain(facts))
}

/// Cuánto trabaja cada parte. Abajo va lo que la acompaña: su frecuencia, o cuánta memoria es.
fn usage(machine: &Machine) -> Vec<Element<'_, Message>> {
    let clock = machine.sample.cpu.clock.map(format::megahertz);
    let memory = machine.sample.memory;
    let memory = memory.map(|usage| format::amount(usage.used as f64, usage.total as f64));
    let mut fields = vec![
        ui::usage(fl!("page-cpu"), machine.track(&ids::cpu_usage()), clock),
        ui::usage(
            fl!("page-memory"),
            machine.track(&ids::memory_usage()),
            memory,
        ),
    ];
    // De algunas marcas todavía no se sabe cuánto trabajan: no llevan un campo vacío.
    if let Some(gpu) = machine.hardware.main_gpu()
        && let Some(usage) = machine.track(&ids::gpu_usage(&gpu.address))
    {
        let sample = machine.gpu_sample(&gpu.address);
        let clock = sample.and_then(|sample| sample.core_clock);
        let clock = clock.map(format::megahertz);
        fields.push(ui::usage(fl!("page-graphics"), Some(usage), clock));
    }
    fields
}

/// `None` si no hay nada para revisar.
fn view_advice(context: Context<'_>) -> Option<Element<'_, Message>> {
    let list = advice::all(&context.machine.hardware);
    if list.is_empty() {
        return None;
    }
    let rows = list.into_iter().map(|advice| {
        let is_open = context.app.open_advice.contains(&advice.title);
        view_one_advice(advice, is_open)
    });
    let title = ui::band(fl!("advice-title"), None);
    Some(ui::stacked([title].into_iter().chain(rows)).into())
}

/// Una línea que se despliega al tocarla.
fn view_one_advice<'a>(advice: Advice, is_open: bool) -> Element<'a, Message> {
    let spacing = theme::spacing();
    let level = match advice.level {
        Level::Problem => "dialog-warning-symbolic",
        Level::Tip => "dialog-information-symbolic",
    };
    let arrow = if is_open {
        "pan-up-symbolic"
    } else {
        "pan-down-symbolic"
    };
    let detail = is_open.then(|| ui::muted(text::body(advice.detail)));
    let words = column![text::body(advice.title.clone())]
        .push_maybe(detail)
        .spacing(spacing.space_xxxs)
        .width(Length::Fill);
    let content = row![
        icon::from_name(level).size(16),
        words,
        icon::from_name(arrow).size(16)
    ]
    .spacing(spacing.space_s)
    .align_y(Alignment::Start);
    button::custom(content)
        .padding([spacing.space_xs, spacing.space_s])
        .width(Length::Fill)
        .class(theme::Button::ListItem([0.0; 4]))
        .on_press(Message::ToggleAdvice(advice.title))
        .into()
}
