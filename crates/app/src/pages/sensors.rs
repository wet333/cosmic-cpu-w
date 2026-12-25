//! «Sensores»: todo lo que se mide, con su mínimo, su máximo y su promedio, y por qué falta lo que
//! falta.

use crate::app::Message;
use crate::fl;
use crate::format::column_titles;
use crate::live::{Group, Sensor};
use crate::machine::Machine;
use crate::pages::Context;
use crate::ui::{self, Chart, Ruler, Scale, TitleBlock};
use cosmic::iced::{Alignment, Length, Padding};
use cosmic::widget::{self, column, container, row, text};
use cosmic::{Element, font, theme};
use cpuw_cpu::Power;
use cpuw_hwmon::missing::MissingDriver;
use cpuw_sensors::{Quantity, Track};

/// Con menos ancho que esto solo entran el valor y el máximo.
const ALL_COLUMNS: f32 = 640.0;
/// Con menos ancho que esto, una temperatura no entra en una sola línea.
const ONE_LINE: f32 = 800.0;
/// Lo que ocupan el nombre de una temperatura, a la izquierda de su regla, y cada número a la derecha.
const NAME: f32 = 220.0;
const NUMBER: f32 = 62.0;
const THUMBNAIL: f32 = 96.0;

type Text<'a> = widget::Text<'a, cosmic::Theme>;

pub fn view<'a>(context: Context<'a>) -> Element<'a, Message> {
    let groups = &context.machine.groups;
    let groups = groups.iter().filter_map(|group| view_group(context, group));
    let missing = view_missing(context.machine);
    let live = [view_temperatures(context)].into_iter().chain(missing);
    context.sheet(title_block(context), live, groups)
}

/// El tiempo va en la frase, y en su lugar está el botón que lo vuelve a cero.
fn title_block(context: Context<'_>) -> TitleBlock<'_> {
    let reset = widget::button::standard(fl!("sensors-reset")).on_press(Message::ResetSensors);
    let reset = container(reset).padding(theme::spacing().space_s);
    TitleBlock {
        icon: None,
        title: fl!("page-sensors"),
        detail: fl!("sensors-since", time = context.app.measured_time()),
        cell: Some(reset.into()),
        tabs: None,
    }
}

/// Todas las temperaturas sobre la misma regla: así se comparan sin leer los números.
fn view_temperatures(context: Context<'_>) -> Element<'_, Message> {
    let temperatures = context.machine.temperatures();
    let rows: Vec<Element<'_, Message>> = temperatures
        .map(|(group, sensor, track)| view_temperature(context, group, sensor, track))
        .collect();
    if rows.is_empty() {
        let words = text::body(fl!("sensors-no-temperatures"));
        return ui::titled(fl!("temperatures"), None, words);
    }
    let title = ui::band(fl!("temperatures"), None);
    let note = ui::field(ui::muted(text::caption(fl!("sensors-ruler-note"))));
    let head = [title, view_scale(context)].into_iter();
    ui::stacked(head.chain(rows).chain([note])).into()
}

/// Los títulos de la tabla, con la escala de colores arriba de las reglas.
fn view_scale(context: Context<'_>) -> Element<'_, Message> {
    let spacing = theme::spacing();
    let scale = Scale::plain(context.units).view();
    let content: Element<'_, Message> = if context.width() >= ONE_LINE {
        let title = |name: String| ui::muted(text::caption(name)).align_x(Alignment::End);
        let [now, min, average, max] = column_titles();
        row![
            ui::muted(text::caption(fl!("column-sensor"))).width(NAME),
            scale,
            title(min).width(NUMBER),
            title(average).width(NUMBER),
            title(max).width(NUMBER),
            title(now).width(ui::TEMPERATURE_WIDTH),
        ]
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center)
        .into()
    } else {
        scale
    };
    let padding = Padding::from([0, spacing.space_s]).top(spacing.space_xs);
    container(content).padding(padding).into()
}

/// Una temperatura: su nombre, su regla con lo que se midió, y su valor de ahora.
fn view_temperature<'a>(
    context: Context<'a>,
    group: &Group,
    sensor: &Sensor,
    track: &'a Track,
) -> Element<'a, Message> {
    let units = context.units;
    let name = column![
        ui::one_line(text::body(group.title.clone()).font(font::semibold())),
        ui::one_line(ui::muted(text::caption(sensor.label.clone()))),
    ];
    let ruler = Ruler {
        track,
        limit: sensor.limit,
        units,
    };
    let shown = units.show_or_nothing(track.quantity, track.now);
    let now = ui::temperature_plate(shown, track.now);
    let spacing = theme::spacing();
    if context.width() >= ONE_LINE {
        let [_, min, average, max] = units.columns(track);
        let number = |value: String| {
            let value = text::body(value).font(font::mono());
            value.align_x(Alignment::End).width(NUMBER)
        };
        let content = row![
            name.width(NAME),
            ruler.view(),
            number(min),
            number(average),
            number(max),
            now,
        ]
        .spacing(spacing.space_xs)
        .align_y(Alignment::Center);
        // Sin margen arriba ni abajo: así las líneas de las reglas se unen con las de la fila siguiente.
        container(content).padding([0, spacing.space_s]).into()
    } else {
        let line = row![name.width(Length::Fill), now].align_y(Alignment::Center);
        let range = ui::muted(text::caption(units.range(track)));
        ui::field(column![line, ruler.view(), range])
    }
}

/// Los demás sensores de un equipo. `None` si no se pudo leer ninguno.
fn view_group<'a>(context: Context<'a>, group: &'a Group) -> Option<Element<'a, Message>> {
    let is_open = context.app.open_groups.contains(&group.device);
    let details: &[Sensor] = if is_open { &group.details } else { &[] };
    let main = group
        .sensors
        .iter()
        .filter(|sensor| sensor.quantity != Quantity::Temperature);
    let rows: Vec<Element<'_, Message>> = main
        .chain(details)
        .filter_map(|sensor| {
            let track = context.machine.track(&sensor.id)?;
            Some(view_sensor(context, sensor, track))
        })
        .collect();
    if rows.is_empty() {
        return None;
    }
    let title = ui::band(group.title.clone(), None);
    let head = [title, view_titles(context)].into_iter();
    let mut table = ui::stacked(head.chain(rows));
    if !group.details.is_empty() {
        let label = if is_open {
            fl!("sensors-less")
        } else {
            fl!("sensors-more", count = group.details.len())
        };
        let toggle = Message::ToggleGroup(group.device.clone());
        let toggle = widget::button::standard(label).on_press(toggle);
        table = table.push(ui::field(toggle));
    }
    Some(table.into())
}

fn view_titles(context: Context<'_>) -> Element<'_, Message> {
    let muted = |title: String| ui::muted(text::caption(title));
    let titles = pick(context, column_titles()).into_iter().map(muted);
    let no_chart = widget::space::horizontal();
    table_row(context, muted(fl!("column-sensor")), titles, no_chart)
}

/// Una fila de la tabla: el nombre ocupa lo que dejan libre los valores, y al final va su gráfico si entra.
///
/// Las columnas tienen un ancho fijo para que no se muevan cuando cambian los números.
fn table_row<'a>(
    context: Context,
    label: Text<'a>,
    values: impl Iterator<Item = Text<'a>>,
    chart: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let spacing = theme::spacing();
    let values = values.map(|value| {
        let value = ui::one_line(value).align_x(Alignment::End);
        value.width(88.0).into()
    });
    let chart = container(chart)
        .padding(Padding::ZERO.left(spacing.space_s))
        .width(THUMBNAIL);
    let content = row![ui::one_line(label).width(Length::Fill)]
        .extend(values)
        .push_maybe((context.width() >= ALL_COLUMNS).then_some(chart))
        .spacing(spacing.space_xxs)
        .align_y(Alignment::Center);
    // Más baja que un campo: son muchas.
    container(content)
        .padding([spacing.space_xxs, spacing.space_s])
        .into()
}

fn view_sensor<'a>(context: Context<'a>, sensor: &Sensor, track: &Track) -> Element<'a, Message> {
    let values = pick(context, context.units.columns(track));
    let values = values.into_iter().enumerate().map(|(i, value)| {
        // El de ahora es el que más se mira.
        if i == 0 {
            text::body(value).font(ui::number_font())
        } else {
            ui::muted(text::body(value).font(font::mono()))
        }
    });
    let top = match track.quantity {
        Quantity::Percent => 100.0,
        _ => track.max,
    };
    let chart = Chart::thumbnail(Some(track), top).view(20.0);
    table_row(context, text::body(sensor.label.clone()), values, chart)
}

/// Recibe el valor, el mínimo, el promedio y el máximo, y deja los que entran.
fn pick(context: Context, values: [String; 4]) -> Vec<String> {
    let [now, min, average, max] = values;
    if context.width() >= ALL_COLUMNS {
        vec![now, min, average, max]
    } else {
        vec![now, max]
    }
}

/// Lo que no se puede mostrar y por qué: es mejor decirlo que esconder la fila.
fn view_missing(machine: &Machine) -> Option<Element<'_, Message>> {
    let spacing = theme::spacing();
    let mut items: Vec<Element<'_, Message>> = Vec::new();
    if machine.sample.cpu.power == Power::NeedsRoot {
        items.push(ui::field(explanation(
            fl!("missing-cpu-power"),
            fl!("missing-cpu-power-detail"),
        )));
    }
    let missing = machine.hardware.missing_drivers.iter();
    for driver in missing.filter(|driver| !driver.is_working(&machine.sample.chips)) {
        let command = format!("sudo modprobe {}", driver.module());
        let (title, detail) = match driver {
            MissingDriver::Nct6775 => (fl!("missing-fans"), fl!("missing-fans-detail")),
            MissingDriver::Drivetemp => (fl!("missing-disks"), fl!("missing-disks-detail")),
        };
        let copy = widget::button::standard(fl!("copy")).on_press(Message::Copy(command.clone()));
        let command = row![text::monotext(command).width(Length::Fill), copy]
            .spacing(spacing.space_s)
            .align_y(Alignment::Center);
        let content = column![explanation(title, detail), command];
        items.push(ui::field(content.spacing(spacing.space_xs)));
    }
    if items.is_empty() {
        return None;
    }
    let title = ui::band(fl!("missing-title"), None);
    Some(ui::stacked([title].into_iter().chain(items)).into())
}

fn explanation<'a>(title: String, detail: String) -> Element<'a, Message> {
    column![
        text::body(title).font(font::semibold()),
        ui::muted(text::body(detail))
    ]
    .spacing(theme::spacing().space_xxxs)
    .into()
}
