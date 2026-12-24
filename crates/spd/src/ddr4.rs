//! El mapa del SPD de DDR4 (512 bytes).

use crate::clocks::{self, Times};
use crate::fields::{chip_width, made, maker, supported_cl, text};
use crate::{Error, Generation, Module, crc, xmp};

pub(crate) const SIZE: usize = 512;
const VOLTS: f32 = 1.2;

pub(crate) fn decode(bytes: &[u8]) -> Result<Module, Error> {
    let b: &[u8; SIZE] = bytes.first_chunk().ok_or(Error::TooShort)?;
    // Los bytes 128 a 255 tienen su propia suma, pero no se controla: de ahí no se usa nada.
    if !crc::is_valid(&b[0..128]) {
        return Err(Error::BadChecksum);
    }
    let chip_width = chip_width(b[12] & 0x07).ok_or(Error::UnknownChips)?;
    let ranks = (b[12] >> 3 & 0x07) + 1;

    Ok(Module {
        generation: Generation::Ddr4,
        form: form(b[3]),
        size_mib: size_mib(b, chip_width, ranks).ok_or(Error::UnknownChips)?,
        ranks,
        ecc: b[13] >> 3 & 0x03 == 1,
        maker: maker(b[320], b[321]),
        chip_maker: maker(b[350], b[351]),
        part_number: text(&b[329..349]),
        made: made(b[323], b[324]),
        serial: [b[325], b[326], b[327], b[328]],
        jedec: clocks::jedec_table(Generation::Ddr4, &times(b), &standard_cl(b), VOLTS),
        profiles: xmp::ddr4(b),
    })
}

fn form(byte: u8) -> Option<&'static str> {
    match byte & 0x0F {
        1 => Some("RDIMM"),
        2 => Some("UDIMM"),
        3 => Some("SO-DIMM"),
        4 => Some("LRDIMM"),
        _ => None,
    }
}

fn size_mib(b: &[u8; SIZE], chip_width: u8, ranks: u8) -> Option<u32> {
    // Un rango distinto del otro: solo pasa en módulos de servidor muy raros.
    let mixed_ranks = b[12] & 0x40 != 0;
    if mixed_ranks {
        return None;
    }
    let die_mib = match b[4] & 0x0F {
        code @ 0..=7 => 32 << code,
        8 => 12 * 128,
        9 => 24 * 128,
        _ => return None,
    };
    let bus_width = 8 << (b[13] & 0x07);
    let chips = bus_width / u32::from(chip_width);
    let stacked = b[6] & 0x03 == 2;
    let dies = if stacked { (b[6] >> 4 & 0x07) + 1 } else { 1 };
    Some(die_mib * chips * u32::from(dies) * u32::from(ranks))
}

fn times(b: &[u8; SIZE]) -> Times {
    Times {
        tck: ps(b[18].into(), b[125]),
        taa: ps(b[24].into(), b[123]),
        trcd: ps(b[25].into(), b[122]),
        trp: ps(b[26].into(), b[121]),
        tras: ps(u16::from_be_bytes([b[27] & 0x0F, b[28]]), 0),
        trc: ps(u16::from_be_bytes([b[27] >> 4, b[29]]), b[120]),
    }
}

/// Un tiempo de DDR4 viene en dos partes: `coarse` cuenta de a 125 ps, y `fine` lo corrige de a 1 ps
/// para arriba o para abajo.
pub(crate) fn ps(coarse: u16, fine: u8) -> u32 {
    let ps = i32::from(coarse) * 125 + i32::from(fine.cast_signed());
    u32::try_from(ps).unwrap_or(0)
}

fn standard_cl(b: &[u8; SIZE]) -> Vec<u16> {
    // El último byte no es todo de la lista: su bit 7 dice si empieza en CL 7 o en CL 23.
    let first = if b[23] & 0x80 == 0 { 7 } else { 23 };
    supported_cl(&[b[20], b[21], b[22], b[23] & 0x3F], first, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fine_part_can_be_negative() {
        assert_eq!(ps(7, 0xD6), 833);
        assert_eq!(ps(110, 0), 13750);
    }

    #[test]
    fn a_time_never_goes_below_zero() {
        assert_eq!(ps(0, 0xFF), 0);
    }
}
