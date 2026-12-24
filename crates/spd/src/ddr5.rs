//! El mapa del SPD de DDR5 (1024 bytes).

use crate::clocks::{self, Times};
use crate::fields::{chip_width, made, maker, supported_cl, text, u16_at};
use crate::{Error, Generation, Module, crc, expo, xmp};

pub(crate) const SIZE: usize = 1024;
const VOLTS: f32 = 1.1;

pub(crate) fn decode(bytes: &[u8]) -> Result<Module, Error> {
    let b: &[u8; SIZE] = bytes.first_chunk().ok_or(Error::TooShort)?;
    if !crc::is_valid(&b[0..512]) {
        return Err(Error::BadChecksum);
    }
    let chip_width = chip_width(b[6] >> 5).ok_or(Error::UnknownChips)?;
    let ranks = (b[234] >> 3 & 0x07) + 1;
    let mut profiles = xmp::ddr5(b);
    profiles.extend(expo::profiles(b));

    Ok(Module {
        generation: Generation::Ddr5,
        form: form(b[3]),
        size_mib: size_mib(b, chip_width, ranks).ok_or(Error::UnknownChips)?,
        ranks,
        ecc: b[235] >> 3 & 0x03 != 0,
        maker: maker(b[512], b[513]),
        chip_maker: maker(b[552], b[553]),
        part_number: text(&b[521..551]),
        made: made(b[515], b[516]),
        serial: [b[517], b[518], b[519], b[520]],
        jedec: clocks::jedec_table(
            Generation::Ddr5,
            &times(b, 20, 30),
            &ddr5_cl(&b[24..29]),
            VOLTS,
        ),
        profiles,
    })
}

fn form(byte: u8) -> Option<&'static str> {
    match byte & 0x0F {
        1 => Some("RDIMM"),
        2 => Some("UDIMM"),
        3 => Some("SO-DIMM"),
        4 => Some("LRDIMM"),
        5 => Some("CUDIMM"),
        6 => Some("CSODIMM"),
        7 => Some("MRDIMM"),
        8 => Some("CAMM2"),
        _ => None,
    }
}

fn size_mib(b: &[u8; SIZE], chip_width: u8, ranks: u8) -> Option<u32> {
    let mixed_ranks = b[234] & 0x40 != 0;
    if mixed_ranks {
        return None;
    }
    let die_gbit = match b[4] & 0x1F {
        1 => 4,
        2 => 8,
        3 => 12,
        4 => 16,
        5 => 24,
        6 => 32,
        7 => 48,
        8 => 64,
        _ => return None,
    };
    let dies = match b[4] >> 5 {
        0 => 1,
        1 | 2 => 2,
        3 => 4,
        4 => 8,
        5 => 16,
        _ => return None,
    };
    // Un módulo DDR5 son dos mitades de 32 bits, y cada una tiene sus propios chips.
    let halves = 1 << (b[235] >> 5 & 0x03);
    let bus_width = 8 << (b[235] & 0x07);
    let chips = halves * (bus_width / u32::from(chip_width));
    Some(die_gbit * 128 * chips * dies * u32::from(ranks))
}

/// Los tiempos de DDR5 ya vienen en picosegundos y están seguidos, tanto en la parte estándar como
/// en los perfiles: solo cambia dónde empiezan.
pub(crate) fn times(bytes: &[u8], tck_at: usize, others_at: usize) -> Times {
    let other = |index: usize| u32::from(u16_at(bytes, others_at + 2 * index));
    Times {
        tck: u16_at(bytes, tck_at).into(),
        taa: other(0),
        trcd: other(1),
        trp: other(2),
        tras: other(3),
        trc: other(4),
    }
}

pub(crate) fn ddr5_cl(mask: &[u8]) -> Vec<u16> {
    supported_cl(mask, 20, 2)
}

/// El voltaje de un perfil: 3 bits de voltios enteros y 5 bits de a 50 mV.
pub(crate) fn volts(byte: u8) -> f32 {
    let millivolts = u16::from(byte >> 5) * 1000 + u16::from(byte & 0x1F) * 50;
    f32::from(millivolts) / 1000.0
}

#[cfg(test)]
mod tests;
