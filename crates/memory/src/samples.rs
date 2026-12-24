//! Memorias inventadas para las pruebas.

use crate::spd::{self, Generation, Profile, ProfileKind, Timings};
use crate::{Memory, Module, Slot, Spd};

pub(crate) const GIB: u64 = 1024 * 1024 * 1024;

/// Cada ranura con su módulo DDR4-2400, del tamaño que se pide en GB.
pub(crate) fn memory(modules: &[(&str, u64)]) -> Memory {
    let slot = |(name, gib): &(&str, u64)| Slot {
        name: name.to_string(),
        module: Some(Module {
            size: gib * GIB,
            kind: Some("DDR4".to_string()),
            form: Some("DIMM".to_string()),
            speed: Some(2400),
            maker: Some("Kingston".to_string()),
            part_number: Some("SAMPLE".to_string()),
            ranks: Some(1),
            ecc: false,
            spd: Spd::Pending,
            serial: None,
        }),
    };
    Memory {
        slots: modules.iter().map(slot).collect(),
        ..Memory::default()
    }
}

/// El SPD de esos módulos: 8 GB, 2400 de fábrica y un perfil XMP de 3200.
pub(crate) fn spd_module(serial: [u8; 4]) -> spd::Module {
    spd::Module {
        generation: Generation::Ddr4,
        form: Some("UDIMM"),
        size_mib: 8192,
        ranks: 1,
        ecc: false,
        maker: Some("Kingston"),
        chip_maker: Some("Samsung"),
        part_number: "SAMPLE".to_string(),
        made: Some((2021, 38)),
        serial,
        jedec: vec![timings(2400, 17)],
        profiles: vec![Profile {
            kind: ProfileKind::Xmp,
            number: 1,
            timings: timings(3200, 16),
        }],
    }
}

fn timings(speed: u32, cl: u16) -> Timings {
    Timings {
        speed,
        cl,
        trcd: 18,
        trp: 18,
        tras: 36,
        trc: 74,
        volts: 1.2,
    }
}
