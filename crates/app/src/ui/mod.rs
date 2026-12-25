//! Las piezas con las que se arman las páginas. No saben nada del hardware.
//!
//! Una página es una hoja de plano (`fields`) dividida en campos. Unas piezas están hechas con widgets de
//! libcosmic: `facts`, `rows`, `tab_bar` y `words`. Las demás se dibujan a mano, con los colores y los trazos de
//! `paint`: `balloon`, `chart`, `drawing`, `meters`, `ruler` y `tiles`.

mod balloon;
mod chart;
mod drawing;
mod facts;
mod fields;
mod meters;
mod paint;
mod rows;
mod ruler;
mod spread;
mod tab_bar;
mod tiles;
mod words;

pub use balloon::{Balloon, Heat};
pub use chart::Chart;
pub(crate) use drawing::svg;
pub use drawing::{Area, Callout, Drawing, Label, Side};
pub use facts::facts;
pub use fields::{TitleBlock, band, beside, cell, field, grid, sheet, stacked, titled};
pub use meters::{marked_bar, meter, usage};
pub use paint::{Paint, number_font};
pub use rows::{Item, TEMPERATURE_WIDTH, temperature_plate};
pub use ruler::{Ruler, Scale};
pub use tab_bar::tab_bar;
pub use tiles::{Tile, tiles};
pub use words::{figure, muted, one_line};
