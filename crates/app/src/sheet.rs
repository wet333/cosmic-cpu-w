//! Las fichas: listas de «nombre · valor» con un título.
//!
//! Cada página arma sus fichas una sola vez. La ventana las dibuja ([`crate::ui`]) y el informe las
//! escribe ([`crate::report`]), así que los dos dicen siempre lo mismo.

use crate::fl;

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
}
