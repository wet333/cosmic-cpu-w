//! Los perfiles XMP de Intel: 2.0 en DDR4 y 3.0 en DDR5.

use crate::clocks::{self, Times};
use crate::{Generation, Profile, ProfileKind, crc, ddr4, ddr5, expo};

/// Los dos bytes con los que empieza la zona de XMP, si el módulo la tiene.
const MAGIC: [u8; 2] = [0x0C, 0x4A];

/// XMP 2.0: hasta dos perfiles, al final del SPD. No tiene suma de control.
pub(crate) fn ddr4(b: &[u8; ddr4::SIZE]) -> Vec<Profile> {
    if b[384..386] != MAGIC {
        return Vec::new();
    }
    let mut profiles = Vec::new();
    for (number, start) in [(1, 393), (2, 440)] {
        let enabled = b[386] >> (number - 1) & 1 == 1;
        if !enabled {
            continue;
        }
        let p = &b[start..start + 47];
        let times = ddr4_times(p);
        if let Some(timings) = clocks::profile(Generation::Ddr4, &times, &[], ddr4_volts(p[0])) {
            profiles.push(Profile {
                kind: ProfileKind::Xmp,
                number,
                timings,
            });
        }
    }
    profiles
}

fn ddr4_times(p: &[u8]) -> Times {
    Times {
        tck: ddr4::ps(p[3].into(), p[38]),
        taa: ddr4::ps(p[8].into(), p[37]),
        trcd: ddr4::ps(p[9].into(), p[36]),
        trp: ddr4::ps(p[10].into(), p[35]),
        tras: ddr4::ps(u16::from_be_bytes([p[11] & 0x0F, p[12]]), 0),
        trc: ddr4::ps(u16::from_be_bytes([p[11] >> 4, p[13]]), p[34]),
    }
}

/// Un bit de 1 V y 7 bits de a 10 mV.
fn ddr4_volts(byte: u8) -> f32 {
    let centivolts = u16::from(byte >> 7) * 100 + u16::from(byte & 0x7F);
    f32::from(centivolts) / 100.0
}

/// XMP 3.0: hasta tres perfiles del fabricante. Hay dos más para el usuario, que no se leen.
pub(crate) fn ddr5(b: &[u8; ddr5::SIZE]) -> Vec<Profile> {
    if b[640..642] != MAGIC || !crc::is_valid(&b[640..704]) {
        return Vec::new();
    }
    let mut profiles = Vec::new();
    for (number, start) in [(1, 704), (2, 768), (3, 832)] {
        let enabled = b[643] >> (number - 1) & 1 == 1;
        // EXPO se guarda encima del tercer perfil: si está, ahí no hay nada de XMP.
        let taken = number == 3 && expo::is_present(b);
        let p = &b[start..start + 64];
        if !enabled || taken || !crc::is_valid(p) {
            continue;
        }
        let times = ddr5::times(p, 5, 13);
        let supported_cl = ddr5::ddr5_cl(&p[7..12]);
        let volts = ddr5::volts(p[1]);
        if let Some(timings) = clocks::profile(Generation::Ddr5, &times, &supported_cl, volts) {
            profiles.push(Profile {
                kind: ProfileKind::Xmp,
                number,
                timings,
            });
        }
    }
    profiles
}
