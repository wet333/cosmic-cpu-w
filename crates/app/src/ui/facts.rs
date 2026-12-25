//! Una ficha: una tabla de casilleros, cada uno con su nombre chico arriba y su valor abajo.

use super::fields::{field, nothing, side_by_side, stacked};
use super::words::muted;
use crate::app::Message;
use crate::fl;
use crate::sheet::{Row, Section};
use cosmic::iced::core::text::Wrapping;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, button, column, icon, row, text};
use cosmic::{Element, font, theme};

/// Lo mínimo que ocupa una columna.
const COLUMN: f32 = 200.0;
/// Con más columnas que esto, los ojos se pierden.
const MOST_COLUMNS: usize = 4;
/// Lo que ocupa una letra del valor, más o menos.
const LETTER: f32 = 8.2;

/// Tocar un dato lo copia. El botón del título copia la ficha entera.
pub fn facts<'a>(section: Section, width: f32) -> Element<'a, Message> {
    let columns = columns(width);
    let copy_all = button::icon(icon::from_name("edit-copy-symbolic"))
        .extra_small()
        .on_press(Message::Copy(section.text()));
    let copy_all = widget::tooltip(
        copy_all,
        text::body(fl!("copy-all")),
        widget::tooltip::Position::Left,
    );
    let title = text::heading(section.title).width(Length::Fill);
    let title = row![title, copy_all].align_y(Alignment::Center);

    let longest = (width / columns as f32 / LETTER) as usize;
    let lines = lines(section.rows, columns, longest)
        .into_iter()
        .map(|line| {
            // Un dato solo ocupa toda la línea: al lado de casilleros vacíos parecería que falta algo.
            let missing = match &line[..] {
                [_] => 0,
                line => columns - line.len(),
            };
            let holes = (0..missing).map(|_| nothing());
            side_by_side(line.into_iter().map(fact).chain(holes))
        });
    let note = section.note.map(|note| field(muted(text::caption(note))));
    let fields = [field(title)].into_iter().chain(lines).chain(note);
    stacked(fields).into()
}

/// Cuántas columnas entran.
fn columns(width: f32) -> usize {
    ((width / COLUMN) as usize).clamp(1, MOST_COLUMNS)
}

/// Reparte los datos en líneas. Uno con más letras que `longest` va solo.
fn lines(rows: Vec<Row>, columns: usize, longest: usize) -> Vec<Vec<Row>> {
    let mut lines: Vec<Vec<Row>> = Vec::new();
    let mut has_room = false;
    for row in rows {
        let is_long = row.value.chars().count() > longest;
        match lines.last_mut() {
            Some(line) if has_room && !is_long => line.push(row),
            _ => lines.push(vec![row]),
        }
        has_room = !is_long && lines.last().is_some_and(|line| line.len() < columns);
    }
    lines
}

fn fact<'a>(row: Row) -> Element<'a, Message> {
    let value = text::body(row.value.clone())
        .font(font::semibold())
        .wrapping(Wrapping::WordOrGlyph);
    let content = column![muted(text::caption(row.label)), value].width(Length::Fill);
    let spacing = theme::spacing();
    button::custom(content)
        .padding([spacing.space_xxs, spacing.space_s])
        .width(Length::Fill)
        .class(theme::Button::ListItem([0.0; 4]))
        .on_press(Message::Copy(row.value))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arrange(values: &[&str], columns: usize) -> Vec<Vec<String>> {
        let row = |value: &&str| Row {
            label: "Nombre".into(),
            value: value.to_string(),
        };
        let lines = lines(values.iter().map(row).collect(), columns, 10);
        let values = |line: Vec<Row>| line.into_iter().map(|row| row.value).collect();
        lines.into_iter().map(values).collect()
    }

    #[test]
    fn short_facts_share_a_line() {
        let lines = arrange(&["a", "b", "c", "d"], 3);
        assert_eq!(lines, [vec!["a", "b", "c"], vec!["d"]]);
    }

    #[test]
    fn a_long_fact_has_its_own_line() {
        let lines = arrange(&["a", "algo muy largo", "b", "c"], 3);
        assert_eq!(lines, [vec!["a"], vec!["algo muy largo"], vec!["b", "c"]]);
    }

    #[test]
    fn a_narrow_window_has_one_column() {
        assert_eq!((columns(150.0), columns(420.0), columns(2000.0)), (1, 2, 4));
    }
}
