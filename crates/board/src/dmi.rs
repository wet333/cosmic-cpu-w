//! Lo que la BIOS dice del equipo, de `/sys/class/dmi/id`: un archivo por dato.

use crate::{Bios, Date};
use std::path::Path;

const FOLDER: &str = "sys/class/dmi/id";

/// Lo que queda escrito cuando el fabricante no completó el dato. Cada uno usa mayúsculas distintas.
const PLACEHOLDERS: [&str; 16] = [
    "System Product Name",
    "System manufacturer",
    "System Version",
    "To Be Filled By O.E.M.",
    "O.E.M.",
    "OEM",
    "Default string",
    "Not Applicable",
    "Not Available",
    "Not Specified",
    "Not Defined",
    "N/A",
    "None",
    "Unknown",
    "INVALID",
    // La versión de muchas placas de Gigabyte.
    "x.x",
];

/// Un dato. `None` si falta o si es un texto de relleno.
pub fn field(root: &Path, name: &str) -> Option<String> {
    let text = cpuw_sysfs::text(root.join(FOLDER).join(name))?;
    (!is_placeholder(&text)).then_some(text)
}

fn is_placeholder(text: &str) -> bool {
    PLACEHOLDERS
        .iter()
        .any(|placeholder| text.eq_ignore_ascii_case(placeholder))
}

/// El fabricante y el modelo de la placa.
pub fn maker_and_model(root: &Path) -> (Option<String>, Option<String>) {
    let board = (field(root, "board_vendor"), field(root, "board_name"));
    let computer = (field(root, "sys_vendor"), field(root, "product_name"));
    board_or_computer(board, computer)
}

/// En muchas notebooks la placa no tiene nombre: se usan los datos del equipo entero.
fn board_or_computer(
    board: (Option<String>, Option<String>),
    computer: (Option<String>, Option<String>),
) -> (Option<String>, Option<String>) {
    let (board_maker, board_model) = board;
    let (computer_maker, computer_model) = computer;
    if board_model.is_some() {
        return (board_maker, board_model);
    }
    (computer_maker.or(board_maker), computer_model)
}

pub fn bios(root: &Path) -> Bios {
    Bios {
        maker: field(root, "bios_vendor"),
        version: field(root, "bios_version"),
        date: field(root, "bios_date").and_then(|text| parse_date(&text)),
    }
}

/// Los tipos de gabinete que se llevan de un lado a otro, según la norma SMBIOS (tabla 17): portátil,
/// laptop, notebook, de mano, sub notebook, tablet, convertible y desmontable.
const PORTABLE: [u8; 8] = [8, 9, 10, 11, 14, 30, 31, 32];

pub fn is_portable(root: &Path) -> bool {
    let chassis = cpuw_sysfs::number(root.join(FOLDER).join("chassis_type"));
    chassis.is_some_and(|chassis: u8| PORTABLE.contains(&chassis))
}

/// `03/20/2021`: primero el mes, en todos los países.
fn parse_date(text: &str) -> Option<Date> {
    let mut parts = text.split('/');
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    let year = parts.next()?.parse().ok()?;
    // Algunas BIOS viejas escriben el año con dos cifras, y otras la fecha entera en cero.
    let is_real = (1..=12).contains(&month) && (1..=31).contains(&day) && year >= 1980;
    is_real.then_some(Date { year, month, day })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_laptop_is_portable_and_a_tower_is_not() {
        let root = std::env::temp_dir().join(format!("cpuw-board-{}", std::process::id()));
        std::fs::create_dir_all(root.join(FOLDER)).unwrap();
        let is_portable_with = |chassis: &str| {
            std::fs::write(root.join(FOLDER).join("chassis_type"), chassis).unwrap();
            is_portable(&root)
        };
        let found = [is_portable_with("10"), is_portable_with("3")];
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, [true, false]);
        // Sin ese dato no se supone nada.
        assert!(!is_portable(&root));
    }

    fn some(maker: &str, model: &str) -> (Option<String>, Option<String>) {
        (Some(maker.to_string()), Some(model.to_string()))
    }

    #[test]
    fn placeholders_are_recognized_in_any_case() {
        assert!(is_placeholder("To be filled by O.E.M."));
        assert!(is_placeholder("Default string"));
        assert!(!is_placeholder("Rev X.0x"));
        assert!(!is_placeholder("OEM-B550"));
    }

    #[test]
    fn a_board_with_a_name_wins_over_the_computer() {
        let board = some("ASUSTeK COMPUTER INC.", "PRIME B550M-A");
        let computer = some("Tienda", "PC Gamer");
        assert_eq!(board_or_computer(board.clone(), computer), board);
    }

    #[test]
    fn a_board_without_a_name_uses_the_computer() {
        let computer = some("LENOVO", "20XW0043US");
        let board = (Some("Placa".to_string()), None);
        assert_eq!(board_or_computer(board, computer.clone()), computer);
    }

    #[test]
    fn the_maker_of_the_board_is_kept_when_there_is_nothing_better() {
        let board = (Some("LENOVO".to_string()), None);
        assert_eq!(
            board_or_computer(board.clone(), (None, None)),
            (Some("LENOVO".to_string()), None)
        );
        let computer = (None, Some("20XW0043US".to_string()));
        assert_eq!(
            board_or_computer(board, computer),
            some("LENOVO", "20XW0043US")
        );
    }

    #[test]
    fn the_month_goes_first_in_the_date() {
        let date = Date {
            year: 2021,
            month: 3,
            day: 20,
        };
        assert_eq!(parse_date("03/20/2021"), Some(date));
    }

    #[test]
    fn impossible_dates_are_none() {
        for text in ["", "2021", "20/03/2021", "00/00/0000", "03/20/21", "a/b/c"] {
            assert_eq!(parse_date(text), None, "{text}");
        }
    }
}
