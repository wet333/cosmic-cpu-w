//! Las ranuras de memoria: un botón con el dibujo de cada una.

use super::{shown_slots, slot_name, unlisted_name};
use crate::app::Message;
use crate::fl;
use crate::format::size;
use crate::pages::Context;
use crate::ui::{self, Drawing, Heat, svg};
use cosmic::iced::widget::svg::Style;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{button, column, icon, row, text};
use cosmic::{Element, font, theme};
use cpuw_memory::{Memory, Module, Slot};
use std::collections::BTreeMap;

/// Las ranuras, juntas por canal si se sabe de cuál es cada una. `None` si no hay nada para elegir.
pub fn view_slots<'a>(
    context: Context<'a>,
    memory: &'a Memory,
    selected: usize,
) -> Option<Element<'a, Message>> {
    let slots = shown_slots(memory);
    if slots.len() + memory.unlisted.len() < 2 {
        return None;
    }
    let columns = if context.is_narrow() { 1 } else { 2 };
    let view_slot = |index: usize, slot: &Slot| {
        let detail = match &slot.module {
            Some(module) => module_text(module),
            None => fl!("memory-empty"),
        };
        let name = slot_name(memory, slot);
        let is_used = slot.module.is_some();
        slot_button(name, detail, is_used, index, index == selected)
    };
    let mut groups: Vec<Element<'_, Message>> = Vec::new();
    match by_channel(&slots) {
        Some(channels) => groups.extend(channels.into_iter().map(|(channel, slots)| {
            let modules = slots.iter().filter_map(|(_, slot)| slot.module.as_ref());
            let total: u64 = modules.map(|module| module.size).sum();
            let mut title = fl!("memory-channel", channel = channel);
            if total > 0 {
                title = format!("{title} · {}", size(total as f64));
            }
            let title = ui::field(ui::muted(text::caption(title)));
            let slots = slots.into_iter();
            let slots = slots.map(|(index, slot)| view_slot(index, slot));
            column![title].extend(slots).into()
        })),
        None => groups.extend(
            slots
                .into_iter()
                .map(|(index, slot)| view_slot(index, slot)),
        ),
    }
    groups.extend(memory.unlisted.iter().enumerate().map(|(i, unlisted)| {
        let index = memory.slots.len() + i;
        let name = unlisted_name(unlisted);
        let is_selected = index == selected;
        slot_button(name, fl!("memory-not-counted"), true, index, is_selected)
    }));
    let title = ui::band(fl!("memory-slots-title"), Some(fl!("memory-slots-hint")));
    Some(ui::stacked([title, ui::grid(groups, columns)]).into())
}

/// Las ranuras de cada canal. `None` si el nombre de alguna no dice de cuál es.
fn by_channel<'a>(slots: &[(usize, &'a Slot)]) -> Option<BTreeMap<String, Vec<(usize, &'a Slot)>>> {
    let mut channels: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for (index, slot) in slots {
        channels
            .entry(slot.channel()?)
            .or_default()
            .push((*index, *slot));
    }
    Some(channels)
}

/// `8 GB · Kingston`
fn module_text(module: &Module) -> String {
    let size = size(module.size as f64);
    match &module.maker {
        Some(maker) => format!("{size} · {maker}"),
        None => size,
    }
}

fn slot_button<'a>(
    name: String,
    detail: String,
    is_used: bool,
    index: usize,
    is_selected: bool,
) -> Element<'a, Message> {
    let spacing = theme::spacing();
    let picture = if is_used {
        svg!("module")
    } else {
        svg!("module-empty")
    };
    let module = Drawing::new(320.0, 72.0).picture(picture, [0.0, 0.0, 320.0, 72.0], Heat::Never);
    // En varias líneas si hace falta: a veces los nombres se distinguen solo por la última letra.
    // Elegida, libcosmic la pintaría con el color de acento, que sobre vidrio puede no verse.
    let ink = ui::Paint::now().ink;
    let words = column![
        text::body(name)
            .font(font::semibold())
            .class(theme::Text::Color(ink)),
        ui::muted(text::caption(detail)),
    ]
    .width(Length::Fill);
    let check = is_selected.then(|| {
        let check = icon::from_name("object-select-symbolic").size(16).icon();
        let color = Some(ink);
        check.class(theme::Svg::custom(move |_| Style { color }))
    });
    let content = row![module.view(170.0), words]
        .push_maybe(check)
        .spacing(spacing.space_s)
        .align_y(Alignment::Center);
    button::custom(content)
        .padding([spacing.space_xs, spacing.space_s])
        .width(Length::Fill)
        .selected(is_selected)
        .class(theme::Button::ListItem([0.0; 4]))
        .on_press(Message::SelectSlot(index))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(name: &str) -> Slot {
        Slot {
            name: name.into(),
            module: None,
        }
    }

    #[test]
    fn slots_of_the_same_channel_are_together() {
        let slots = ["DIMM_A1", "DIMM_A2", "DIMM_B1", "DIMM_B2"].map(slot);
        let slots: Vec<_> = slots.iter().enumerate().collect();
        let channels = by_channel(&slots).unwrap();
        let indexes = |channel: &str| -> Vec<usize> {
            channels[channel].iter().map(|(index, _)| *index).collect()
        };
        assert_eq!((indexes("A"), indexes("B")), (vec![0, 1], vec![2, 3]));
    }

    #[test]
    fn names_without_a_channel_are_not_grouped() {
        let slots = ["DIMM_A1", "DIMM 1"].map(slot);
        let slots: Vec<_> = slots.iter().enumerate().collect();
        assert!(by_channel(&slots).is_none());
    }
}
