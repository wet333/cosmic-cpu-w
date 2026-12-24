//! Las tarjetas: un valor grande y su último rato en un gráfico.

use super::chart::Chart;
use crate::app::Message;
use crate::format::{NOTHING, percent};
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{column, container, row, text};
use cosmic::{Element, theme};
use cpuw_sensors::Track;

/// Un porcentaje, con una línea de texto abajo y un gráfico sin ejes.
pub fn percent_card(
    title: String,
    track: Option<&Track>,
    caption: Option<String>,
) -> Element<'_, Message> {
    let chart = Chart::thumbnail(track).view(48.0);
    let caption = text::caption(caption.unwrap_or_else(|| NOTHING.into()));
    card(title, track, percent, column![caption, chart])
}

/// Un valor de 0 a 100 con un gráfico con ejes. `show` le pone la unidad.
pub fn detailed_card<'a>(
    title: String,
    track: Option<&'a Track>,
    show: impl Fn(f64) -> String + Copy + 'a,
) -> Element<'a, Message> {
    let chart = Chart::with_axis(track, show).view(120.0);
    card(title, track, show, column![chart])
}

fn card<'a>(
    title: String,
    track: Option<&Track>,
    show: impl Fn(f64) -> String,
    content: cosmic::widget::Column<'a, Message, cosmic::Theme>,
) -> Element<'a, Message> {
    let now = track.and_then(|track| track.now);
    let spacing = theme::spacing();
    let header = row![
        text::heading(title).width(Length::Fill),
        text::title3(now.map_or_else(|| NOTHING.into(), show)),
    ]
    .align_y(Alignment::Center);
    container(column![header, content.spacing(spacing.space_xs)].spacing(spacing.space_xxs))
        .class(theme::Container::Card)
        .padding(spacing.space_s)
        .width(Length::Fill)
        .into()
}

/// Reparte las tarjetas en filas de `columns`, todas del mismo ancho.
pub fn grid<'a>(cards: Vec<Element<'a, Message>>, columns: usize) -> Element<'a, Message> {
    let spacing = theme::spacing().space_s;
    let mut grid = column![].spacing(spacing);
    let mut cards = cards.into_iter();
    while cards.len() > 0 {
        let line = cosmic::widget::Row::with_children(cards.by_ref().take(columns));
        grid = grid.push(line.spacing(spacing));
    }
    grid.into()
}
