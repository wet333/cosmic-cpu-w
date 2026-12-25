//! Lee un equipo entero de prueba: placa ASUS X570 con un Ryzen 5 5600G.

use cpuw_board::{Bios, Board, Date, read};
use std::path::Path;

fn root() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/ryzen-5600g"
    ))
}

#[test]
fn the_board_is_complete() {
    let expected = Board {
        maker: Some("ASUSTeK COMPUTER INC.".to_string()),
        model: Some("TUF GAMING X570-PLUS (WI-FI)".to_string()),
        version: Some("Rev X.0x".to_string()),
        chipset: Some("X570".to_string()),
        chipset_device: Some("Matisse Switch Upstream".to_string()),
        host_bridge: Some("Renoir/Cezanne Root Complex".to_string()),
        bios: Bios {
            maker: Some("American Megatrends Inc.".to_string()),
            version: Some("3603".to_string()),
            date: Some(Date {
                year: 2021,
                month: 3,
                day: 20,
            }),
        },
        is_portable: false,
    };
    assert_eq!(read(root()), expected);
}
