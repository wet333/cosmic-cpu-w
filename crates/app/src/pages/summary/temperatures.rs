//! El mapa de temperaturas y, al lado, la lista de partes. Señalar una parte en un lado la marca en el
//! otro. Cada parte lleva el mismo número en el dibujo, en la lista y en la escala.

use super::map::Map;
use super::messages;
use crate::app::Message;
use crate::fl;
use crate::format::Units;
use crate::pages::Context;
use crate::parts::{Missing, NearLimit, Part, Spot};
use crate::ui::{self, Balloon, Heat, Item, Scale};
use cosmic::Element;
use cosmic::widget::{column, text};

/// El dibujo no se hace más ancho que esto: los textos quedarían enormes.
const MAP_WIDTH: f32 = 570.0;

pub fn view<'a>(context: Context<'a>, parts: &[Part<'a>]) -> Element<'a, Message> {
    let hardware = &context.machine.hardware;
    let map = Map {
        parts,
        memory: &hardware.memory,
        units: context.units,
        pointed: context.app.pointed.as_deref(),
    };
    let drawing = if hardware.board.is_portable {
        map.laptop()
    } else {
        map.tower()
    };
    let title = ui::band(fl!("map-parts"), Some(fl!("temperature")));
    let balloons = map.balloons();
    let items = parts.iter().zip(&balloons);
    let items = items.map(|(part, balloon)| item(context, part, *balloon));
    let items: Vec<Element<_>> = items.collect();
    // Una parte con varias temperaturas repite su número en cada una.
    let marks = parts.iter().zip(&balloons).flat_map(|(part, balloon)| {
        part.readings.iter().map(|reading| Balloon {
            heat: Heat::Celsius(reading.celsius),
            ..*balloon
        })
    });
    let marks: Vec<Balloon> = marks.collect();
    // Sin ninguna temperatura, los colores no quieren decir nada.
    let scale = (!marks.is_empty()).then(|| {
        let scale = Scale {
            balloons: marks,
            units: context.units,
        };
        let caption = ui::muted(text::caption(caption(context, parts)));
        ui::field(column![scale.view(), caption])
    });
    let list = ui::stacked([title].into_iter().chain(items).chain(scale));
    let draw = |room: f32| drawing.view(room.min(MAP_WIDTH));
    let note = Some(fl!("map-note"));
    context.beside(0.5, fl!("map-title"), note, draw, list)
}

/// Con una parte señalada, lo que se midió de ella. Si no, cómo verlo.
fn caption(context: Context, parts: &[Part]) -> String {
    let pointed = context.app.pointed.as_deref();
    let part = parts.iter().find(|part| Some(part.id) == pointed);
    let range = part.and_then(|part| {
        let sensor = part.main()?.sensor;
        let track = context.machine.track(&sensor.id)?;
        let range = context.units.range(track);
        let limit = sensor.limit.map(|limit| context.units.temperature(limit));
        Some(match limit {
            Some(limit) => format!("{range} · {}", fl!("map-limit", limit = limit)),
            None => range,
        })
    });
    range.unwrap_or_else(|| fl!("map-hint"))
}

fn item<'a>(context: Context<'a>, part: &Part<'a>, balloon: Balloon) -> Element<'a, Message> {
    let celsius = part.main().map(|reading| reading.celsius);
    Item {
        balloon,
        name: part.name.clone(),
        detail: detail(part, context.units),
        value: celsius.map(|celsius| context.units.temperature(celsius)),
        messages: messages(part),
    }
    .view()
}

/// Lo más útil que se pueda decir de una parte en una línea.
fn detail(part: &Part, units: Units) -> Option<String> {
    if let Some(missing) = part.missing {
        return Some(match missing {
            Missing::NoSensor => fl!("part-no-sensor"),
            Missing::NoDriver => fl!("part-no-driver"),
            Missing::Asleep => fl!("part-asleep"),
            Missing::NotNow => fl!("part-not-now"),
        });
    }
    if let Some(near) = part.near_limit() {
        return Some(near_limit(near, units));
    }
    let spots = [Spot::Hotspot, Spot::Memory].into_iter();
    let others: Vec<String> = spots
        .filter_map(|spot| Some(spot_text(spot, part.at(spot)?.celsius, units)))
        .collect();
    if others.is_empty() {
        part.model.map(String::from)
    } else {
        Some(others.join(" · "))
    }
}

/// Al lado de esto va la temperatura principal de la parte. Si el aviso es por otra, dice cuál.
fn near_limit(near: NearLimit, units: Units) -> String {
    let limit = units.temperature(near.limit);
    match near.spot {
        Spot::Main if units.is_at_limit(near.celsius, near.limit) => fl!("at-limit", limit = limit),
        Spot::Main => fl!("part-near-limit", limit = limit),
        spot => {
            let spot = spot_text(spot, near.celsius, units);
            format!("{spot} · {}", fl!("map-limit", limit = limit))
        }
    }
}

/// `Más caliente 72 °C`
fn spot_text(spot: Spot, celsius: f64, units: Units) -> String {
    let temperature = units.temperature(celsius);
    match spot {
        Spot::Main => temperature,
        Spot::Hotspot => fl!("part-hotspot", temperature = temperature),
        Spot::Memory => fl!("part-memory-spot", temperature = temperature),
    }
}
