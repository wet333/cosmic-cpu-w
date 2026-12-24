//! «Sensores»: todo lo que se mide, con su mínimo, su máximo y su promedio, y por qué falta lo que
//! falta.

use crate::app::{App, Message};
use crate::fl;
use crate::live::{Group, Sensor};
use crate::machine::Machine;
use crate::ui;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, column, container, row, settings, text};
use cosmic::{Element, theme};
use cpuw_cpu::Power;
use cpuw_hwmon::missing::MissingDriver;

/// Con menos ancho que esto solo entran el valor y el máximo.
const FOUR_COLUMNS: f32 = 620.0;

pub fn view<'a>(app: &'a App, machine: &'a Machine, width: f32) -> Element<'a, Message> {
    let columns = Columns {
        all: width >= FOUR_COLUMNS,
    };
    let groups = machine
        .groups
        .iter()
        .filter_map(|group| view_group(app, machine, group, columns));
    column![view_toolbar(app), view_header(columns)]
        .extend(groups)
        .push_maybe(view_missing(machine))
        .spacing(theme::spacing().space_m)
        .into()
}

/// Qué columnas entran.
#[derive(Clone, Copy)]
struct Columns {
    all: bool,
}

impl Columns {
    /// Recibe el valor, el mínimo, el máximo y el promedio, y deja los que entran.
    fn pick(self, values: [String; 4]) -> Vec<String> {
        let [now, min, max, average] = values;
        if self.all {
            vec![now, min, max, average]
        } else {
            vec![now, max]
        }
    }
}

fn view_toolbar(app: &App) -> Element<'_, Message> {
    let seconds = app.measuring_since.elapsed().as_secs();
    let elapsed = format!(
        "{}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    );
    row![
        text::body(fl!("sensors-since", time = elapsed)).width(Length::Fill),
        widget::button::standard(fl!("sensors-reset")).on_press(Message::ResetSensors),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn view_header<'a>(columns: Columns) -> Element<'a, Message> {
    let titles = columns.pick([
        fl!("column-value"),
        fl!("column-min"),
        fl!("column-max"),
        fl!("column-average"),
    ]);
    let header = ui::table_row(
        text::caption_heading(fl!("column-sensor")),
        titles.into_iter().map(text::caption_heading),
    );
    // El mismo margen que tienen las filas de abajo.
    container(header)
        .padding([0, theme::spacing().space_m])
        .into()
}

/// `None` si no se pudo leer ninguno de sus sensores.
fn view_group<'a>(
    app: &'a App,
    machine: &'a Machine,
    group: &'a Group,
    columns: Columns,
) -> Option<Element<'a, Message>> {
    let units = app.config.units();
    let is_open = app.open_groups.contains(&group.device);
    let details: &[Sensor] = if is_open { &group.details } else { &[] };
    let rows: Vec<_> = group
        .sensors
        .iter()
        .chain(details)
        .filter_map(|sensor| {
            let values = columns.pick(units.columns(machine.track(&sensor.id)?));
            let label = text::body(sensor.label.clone());
            Some(ui::table_row(label, values.into_iter().map(text::body)))
        })
        .collect();
    if rows.is_empty() {
        return None;
    }
    let mut section = settings::section().title(group.title.clone()).extend(rows);
    if !group.details.is_empty() {
        let label = if is_open {
            fl!("sensors-less")
        } else {
            fl!("sensors-more", count = group.details.len())
        };
        section = section
            .add(widget::button::link(label).on_press(Message::ToggleGroup(group.device.clone())));
    }
    Some(section.into())
}

/// Lo que no se puede mostrar y por qué: es mejor decirlo que esconder la fila.
fn view_missing(machine: &Machine) -> Option<Element<'_, Message>> {
    let spacing = theme::spacing();
    let mut items: Vec<Element<'_, Message>> = Vec::new();
    if machine.sample.cpu.power == Power::NeedsRoot {
        items.push(explanation(
            fl!("missing-cpu-power"),
            fl!("missing-cpu-power-detail"),
        ));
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
        items.push(
            column![explanation(title, detail), command]
                .spacing(spacing.space_xs)
                .into(),
        );
    }
    if items.is_empty() {
        return None;
    }
    let section = settings::section().title(fl!("missing-title"));
    Some(section.extend(items).into())
}

fn explanation<'a>(title: String, detail: String) -> Element<'a, Message> {
    column![text::heading(title), text::body(detail)]
        .spacing(theme::spacing().space_xxxs)
        .into()
}
