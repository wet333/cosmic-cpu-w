//! La memoria de la máquina de prueba, de punta a punta: cuatro ranuras y tres módulos en la BIOS, más
//! uno que responde en la placa y que la BIOS no informa.

use cpuw_memory::{Channels, Finding, Memory, Spd, spd::ProfileKind, usage};
use std::path::Path;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/ryzen-5600g");
const GIB: u64 = 1024 * 1024 * 1024;

fn read() -> Memory {
    cpuw_memory::read(Path::new(ROOT))
}

fn read_with_spd() -> Memory {
    let mut memory = read();
    memory.read_spd(Path::new(ROOT));
    memory
}

#[test]
fn the_bios_reports_three_modules_in_four_slots() {
    let memory = read();
    let slots: Vec<_> = memory.slots.iter().map(|slot| slot.name.as_str()).collect();
    assert_eq!(slots, ["DIMM_A1", "DIMM_A2", "DIMM_B1", "DIMM_B2"]);
    assert_eq!(memory.slots[0].module, None);
    assert_eq!(memory.modules().count(), 3);
    assert_eq!(memory.installed(), 24 * GIB);
    assert_eq!(memory.max_capacity, Some(128 * GIB));
    assert_eq!(memory.kind(), Some("DDR4"));
    assert_eq!(memory.speed(), Some(2400));
}

#[test]
fn before_reading_the_spd_everything_is_pending() {
    let memory = read();
    assert!(memory.modules().all(|(_, m)| m.spd == Spd::Pending));
    assert!(memory.unlisted.is_empty());
}

#[test]
fn each_spd_goes_to_its_slot_and_one_is_missing() {
    let memory = read_with_spd();
    let mut state = Vec::new();
    for (slot, module) in memory.modules() {
        let part_number = match &module.spd {
            Spd::Read(spd) => Some(spd.part_number.as_str()),
            _ => None,
        };
        state.push((slot, part_number));
    }
    assert_eq!(
        state,
        [
            ("DIMM_A2", Some("KF3200C16D4/8GX")),
            ("DIMM_B1", Some("KF3200C16D4/8GX")),
            ("DIMM_B2", None),
        ]
    );
    assert_eq!(memory.slots[3].module.as_ref().unwrap().spd, Spd::Missing);
}

#[test]
fn findings_go_from_most_to_least_important() {
    assert_eq!(
        read_with_spd().findings(),
        [
            Finding::UnlistedModule {
                address: 0x50,
                size_mib: 8192
            },
            Finding::ProfileOff {
                kind: ProfileKind::Xmp,
                current: 2400,
                rated: 3200
            },
            Finding::Channels(Channels::Uneven {
                dual: 16 * GIB,
                single: 8 * GIB
            }),
        ]
    );
}

#[test]
fn usage_is_what_free_shows() {
    let usage = usage(Path::new(ROOT)).unwrap();
    assert_eq!(usage.total, 24_388_948 * 1024);
    assert_eq!(usage.used, 14_722_608 * 1024);
    assert_eq!(usage.cached, 9_823_240 * 1024);
    assert_eq!(usage.swap_used, 6_657_704 * 1024);
}

#[test]
fn an_empty_root_has_no_memory_and_does_not_fail() {
    let root = Path::new("/no/existe");
    let mut memory = cpuw_memory::read(root);
    memory.read_spd(root);
    assert_eq!(memory, Memory::default());
    assert_eq!(memory.findings(), []);
    assert_eq!(usage(root), None);
}
