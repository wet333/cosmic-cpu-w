//! Las fichas: listas de «nombre · valor» con un título.
//!
//! Cada página arma sus fichas una sola vez. La ventana las dibuja ([`crate::ui`]) y el informe las
//! escribe ([`crate::report`]), así que los dos dicen lo mismo.

use crate::fl;
use std::fmt::Write;

/// El ancho de la columna de los nombres, en el texto.
const LABEL: usize = 34;

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: String,
    pub rows: Vec<Row>,
    /// Una aclaración que va debajo.
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub label: String,
    pub value: String,
}

impl Section {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            rows: Vec::new(),
            note: None,
        }
    }

    pub fn row(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.rows.push(Row {
            label: label.into(),
            value: value.into(),
        });
        self
    }

    /// Un dato que no todos los equipos tienen: si falta, no hay fila.
    pub fn maybe(self, label: impl Into<String>, value: Option<impl Into<String>>) -> Self {
        match value {
            Some(value) => self.row(label, value),
            None => self,
        }
    }

    /// Un dato que siempre debería estar: si falta, dice «Desconocido».
    pub fn or_unknown(self, label: impl Into<String>, value: Option<impl Into<String>>) -> Self {
        let value = value.map_or_else(|| fl!("unknown"), Into::into);
        self.row(label, value)
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// La ficha como texto, para el informe y para copiarla.
    pub fn text(&self) -> String {
        let mut text = underlined(&self.title);
        for row in &self.rows {
            // Escribir en un `String` no puede fallar.
            let _ = writeln!(text, "{:LABEL$}{}", row.label, row.value);
        }
        if let Some(note) = &self.note {
            let _ = writeln!(text, "({note})");
        }
        text
    }
}

/// Un título con una raya abajo.
pub fn underlined(title: &str) -> String {
    format!("{title}\n{}\n", "-".repeat(title.chars().count()))
}
