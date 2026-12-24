//! Las piezas con las que se arman las páginas. No saben nada del hardware.

mod cards;
mod chart;
mod rows;

pub use cards::{detailed_card, grid, percent_card};
pub use rows::{bars, section, table_row};
