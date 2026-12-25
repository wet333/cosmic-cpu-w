//! Cómo aprovecha la hoja el lugar que le da la ventana.
//!
//! En una ventana común hay una sola columna: todo va uno abajo del otro. En una ancha hay más. A la
//! izquierda va lo que se mide y a la derecha los datos, así se ve más sin bajar y nada se estira. En una
//! ventana alta, además, los gráficos son más altos.

use cosmic::iced::Size;

/// Lo que ocupa una columna, más o menos: de acá sale cuántas entran.
const COLUMN: f32 = 1040.0;
/// Más ancha que esto, cuesta seguir sus filas con los ojos.
const WIDEST: f32 = 1200.0;
/// El marco de la hoja y las líneas que separan las columnas.
const LINE: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub columns: usize,
    /// El ancho de cada columna, sin sus líneas.
    pub column: f32,
    /// El alto de un gráfico.
    pub chart: f32,
}

impl Layout {
    /// `room` es el lugar que hay para la hoja. Puede ser más alta que eso: se baja para ver el resto.
    pub fn new(room: Size) -> Self {
        let columns = (room.width / COLUMN).round().max(1.0);
        let column = (room.width - LINE) / columns - LINE;
        Self {
            columns: columns as usize,
            // Sin decimales, para que las líneas caigan en píxeles enteros.
            column: column.min(WIDEST).floor(),
            chart: (room.height * 0.2).clamp(168.0, 260.0).round(),
        }
    }

    /// El ancho de una hoja con esas columnas. Si no hay ninguna queda el rótulo, del ancho de una.
    pub fn sheet(self, columns: usize) -> f32 {
        columns.max(1) as f32 * (self.column + LINE) + LINE
    }

    /// Reparte los campos de una página: primero las columnas de lo que se mide y después las de los datos.
    /// Si hay menos campos que columnas, devuelve menos: ninguna queda vacía.
    pub fn share<T>(self, live: Vec<T>, data: Vec<T>) -> Vec<Vec<T>> {
        if self.columns == 1 {
            return vec![live.into_iter().chain(data).collect()];
        }
        // Si se mide poco, las columnas que sobran son para los datos.
        let for_live = live.len().min(self.columns / 2);
        let for_data = data.len().min(self.columns - for_live);
        let mut columns = split(live, for_live);
        columns.extend(split(data, for_data));
        columns
    }
}

/// Reparte en orden y lo más parejo que se pueda.
fn split<T>(mut items: Vec<T>, columns: usize) -> Vec<Vec<T>> {
    let next = |i| {
        let rest = items.split_off(items.len().div_ceil(columns - i));
        std::mem::replace(&mut items, rest)
    };
    (0..columns).map(next).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wider_window_has_more_columns() {
        let columns = |width: f32| Layout::new(Size::new(width, 700.0)).columns;
        let common = [328.0, 1072.0, 1500.0].map(columns);
        assert_eq!(common, [1, 1, 1]);
        let wide = [1872.0, 2512.0, 3392.0, 5072.0].map(columns);
        assert_eq!(wide, [2, 2, 3, 5]);
    }

    #[test]
    fn the_sheet_fits_and_its_columns_do_not_stretch() {
        for room in (300..6000).map(|room| room as f32) {
            let layout = Layout::new(Size::new(room, 700.0));
            assert!(layout.sheet(layout.columns) <= room, "{room}: {layout:?}");
            assert!(layout.column <= WIDEST, "{room}: {layout:?}");
        }
    }

    fn with_columns(columns: usize) -> Layout {
        Layout {
            columns,
            ..Layout::new(Size::new(1000.0, 700.0))
        }
    }

    #[test]
    fn what_is_measured_goes_to_the_left() {
        let share = |columns| with_columns(columns).share(vec!["mapa", "uso"], vec!["a", "b", "c"]);
        assert_eq!(share(1), [vec!["mapa", "uso", "a", "b", "c"]]);
        assert_eq!(share(2), [vec!["mapa", "uso"], vec!["a", "b", "c"]]);
        assert_eq!(share(3), [vec!["mapa", "uso"], vec!["a", "b"], vec!["c"]]);
        let four = [vec!["mapa"], vec!["uso"], vec!["a", "b"], vec!["c"]];
        assert_eq!(share(4), four);
    }

    #[test]
    fn with_few_measurements_the_data_uses_the_other_columns() {
        let columns = with_columns(2).share(vec![], vec!["a", "b"]);
        assert_eq!(columns, [["a"], ["b"]]);
        let columns = with_columns(4).share(vec!["plano"], vec!["a", "b", "c"]);
        assert_eq!(columns, [["plano"], ["a"], ["b"], ["c"]]);
    }

    #[test]
    fn no_column_is_left_empty() {
        let share = |live, data| with_columns(5).share(live, data);
        assert_eq!(share(vec![], vec!["a"]), [["a"]]);
        assert_eq!(share(vec!["mapa"], vec!["a"]), [["mapa"], ["a"]]);
    }
}
