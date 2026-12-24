//! Los campos que se escriben igual en DDR4 y en DDR5: fabricante, fecha, texto y lista de CL.

use jep106::JEP106Code;

pub(crate) fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// El fabricante, según su código JEDEC. El bit más alto de cada byte es de paridad y no cuenta.
pub(crate) fn maker(bank: u8, code: u8) -> Option<&'static str> {
    let not_written = matches!((bank, code), (0x00, 0x00) | (0xFF, 0xFF));
    if not_written {
        return None;
    }
    JEP106Code::new(bank & 0x7F, code & 0x7F).get()
}

/// El año y la semana de fabricación. Cada dígito decimal ocupa medio byte: `0x21` es 21.
pub(crate) fn made(year: u8, week: u8) -> Option<(u16, u8)> {
    let year = two_digits(year)?;
    let week = two_digits(week)?;
    // La semana 0 no existe: es un módulo sin fecha.
    (1..=53)
        .contains(&week)
        .then(|| (2000 + u16::from(year), week))
}

fn two_digits(byte: u8) -> Option<u8> {
    let (tens, units) = (byte >> 4, byte & 0x0F);
    (tens <= 9 && units <= 9).then_some(tens * 10 + units)
}

/// El texto de un campo de largo fijo, sin el relleno.
pub(crate) fn text(bytes: &[u8]) -> String {
    let printable = bytes.iter().filter(|b| (0x20..0x7F).contains(*b));
    let text: String = printable.map(|b| char::from(*b)).collect();
    text.trim().to_string()
}

/// Los CL que admite el módulo. Hay un bit por cada uno: el primero vale `first` y los demás van de
/// `step` en `step`.
pub(crate) fn supported_cl(mask: &[u8], first: u16, step: u16) -> Vec<u16> {
    let mut supported = Vec::new();
    let mut cl = first;
    for byte in mask {
        for bit in 0..8 {
            if byte >> bit & 1 == 1 {
                supported.push(cl);
            }
            cl += step;
        }
    }
    supported
}

/// El ancho de cada chip, en bits. Los códigos que siguen están reservados.
pub(crate) fn chip_width(code: u8) -> Option<u8> {
    (code <= 3).then(|| 4 << code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makers_are_found_without_the_parity_bit() {
        assert_eq!(maker(0x01, 0x98), Some("Kingston"));
        assert_eq!(maker(0x80, 0xCE), Some("Samsung"));
    }

    #[test]
    fn an_unwritten_maker_is_none() {
        assert_eq!(maker(0x00, 0x00), None);
        assert_eq!(maker(0xFF, 0xFF), None);
    }

    #[test]
    fn dates_that_do_not_exist_are_none() {
        assert_eq!(made(0x21, 0x38), Some((2021, 38)));
        assert_eq!(made(0x00, 0x00), None);
        assert_eq!(made(0xFF, 0xFF), None);
    }

    #[test]
    fn text_loses_its_padding() {
        assert_eq!(text(b"KF3200  \0\0"), "KF3200");
        assert_eq!(text(&[0xFF; 4]), "");
    }

    #[test]
    fn each_bit_is_one_cl() {
        assert_eq!(supported_cl(&[0b1000_0001, 0b1], 7, 1), [7, 14, 15]);
        assert_eq!(supported_cl(&[0b11], 20, 2), [20, 22]);
    }
}
