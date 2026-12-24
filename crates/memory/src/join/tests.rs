//! Prueba la unión con módulos inventados.

use super::*;
use crate::samples::{memory, spd_module};

const A: [u8; 4] = [0x0A, 0x01, 0x02, 0x03];
const B: [u8; 4] = [0x0B, 0x01, 0x02, 0x03];
const C: [u8; 4] = [0x0C, 0x01, 0x02, 0x03];

/// Dos módulos de 8 GB, con esas series en la BIOS.
fn two_modules(first: &str, second: &str) -> Memory {
    let mut memory = memory(&[("DIMM_A2", 8), ("DIMM_B2", 8)]);
    for (module, serial) in modules_mut(&mut memory).zip([first, second]) {
        module.serial = Serial::parse(serial);
    }
    memory
}

fn chips(serials: &[[u8; 4]]) -> Chips {
    let mut chips = Chips::default();
    for (address, serial) in (0x50..).zip(serials) {
        let module = spd_module(*serial);
        chips.read.push(Chip { address, module });
    }
    chips
}

fn is_read(memory: &Memory) -> Vec<bool> {
    let modules = memory.modules();
    modules
        .map(|(_, module)| matches!(module.spd, Spd::Read(_)))
        .collect()
}

#[test]
fn the_serial_decides_and_not_the_order() {
    let mut memory = two_modules("0A010203", "0B010203");
    let mut chips = chips(&[B, A]);
    chips.read[1].module.made = Some((2022, 10));
    join(&mut memory, chips);
    let Some((_, module)) = memory.modules().next() else {
        panic!("falta DIMM_A2");
    };
    let Spd::Read(spd) = &module.spd else {
        panic!("{:?}", module.spd);
    };
    assert_eq!(spd.made, Some((2022, 10)));
    assert!(memory.unlisted.is_empty());
}

#[test]
fn a_serial_written_backwards_also_matches() {
    let mut memory = two_modules("0302010a", "0302010b");
    join(&mut memory, chips(&[A, B]));
    assert_eq!(is_read(&memory), [true, true]);
}

#[test]
fn one_chip_left_over_is_a_module_the_bios_does_not_see() {
    let mut memory = two_modules("0A010203", "0B010203");
    join(&mut memory, chips(&[C, A, B]));
    let addresses: Vec<u8> = memory.unlisted.iter().map(|u| u.address).collect();
    assert_eq!(addresses, [0x50]);
}

#[test]
fn a_chip_left_over_can_be_of_the_slot_without_a_serial() {
    let mut memory = two_modules("0A010203", "Unknown");
    join(&mut memory, chips(&[A, B]));
    assert_eq!(is_read(&memory), [true, false]);
    assert!(memory.unlisted.is_empty());
}

#[test]
fn several_chips_left_over_prove_nothing() {
    let mut memory = two_modules("0A010203", "FEDCBA98");
    join(&mut memory, chips(&[A, B, C]));
    assert_eq!(is_read(&memory), [true, false]);
    assert!(memory.unlisted.is_empty());
}

#[test]
fn a_chip_without_a_serial_proves_nothing() {
    let mut memory = two_modules("0A010203", "00000000");
    join(&mut memory, chips(&[A, [0; 4]]));
    assert_eq!(is_read(&memory), [true, false]);
    assert!(memory.unlisted.is_empty());
}

#[test]
fn without_serials_equal_modules_share_their_spd_but_not_the_date() {
    let mut memory = two_modules("Unknown", "Unknown");
    join(&mut memory, chips(&[A, B]));
    assert_eq!(is_read(&memory), [true, true]);
    for (_, module) in memory.modules() {
        let Spd::Read(spd) = &module.spd else {
            panic!("{:?}", module.spd);
        };
        assert_eq!(spd.made, None);
    }
    assert!(memory.unlisted.is_empty());
}

#[test]
fn without_serials_different_modules_are_not_guessed() {
    let mut memory = two_modules("Unknown", "Unknown");
    let mut chips = chips(&[A, B]);
    chips.read[1].module.part_number = "OTHER".to_string();
    join(&mut memory, chips);
    assert_eq!(is_read(&memory), [false, false]);
}

#[test]
fn a_module_without_a_chip_is_missing_or_failed() {
    let mut without_chip = two_modules("0A010203", "0B010203");
    join(&mut without_chip, chips(&[A]));
    assert_eq!(spd_of(&without_chip, 1), &Spd::Missing);

    let mut with_error = two_modules("0A010203", "0B010203");
    let mut chips = chips(&[A]);
    chips.any_failed = true;
    join(&mut with_error, chips);
    assert_eq!(spd_of(&with_error, 1), &Spd::Failed);
}

#[test]
fn a_failed_second_try_keeps_what_was_read() {
    let mut memory = two_modules("0A010203", "0B010203");
    join(&mut memory, chips(&[A, B, C]));
    let before = memory.clone();
    let nothing = Chips {
        any_failed: true,
        ..Chips::default()
    };
    join(&mut memory, nothing);
    assert_eq!(memory, before);
}

#[test]
fn the_spd_fills_what_the_bios_did_not_say() {
    let mut memory = two_modules("0A010203", "0B010203");
    for module in modules_mut(&mut memory) {
        module.kind = None;
        module.maker = None;
    }
    join(&mut memory, chips(&[A, B]));
    assert_eq!(memory.kind(), Some("DDR4"));
    let maker = memory.modules().next().and_then(|(_, m)| m.maker.clone());
    assert_eq!(maker.as_deref(), Some("Kingston"));
}

#[test]
fn serials_never_reach_a_log() {
    let mut memory = two_modules("0A010203", "0B010203");
    join(&mut memory, chips(&[A, B, C]));
    let log = format!("{memory:?}");
    assert!(!log.contains("[10, 1, 2, 3]"), "{log}");
    assert!(!log.contains("[12, 1, 2, 3]"), "{log}");
    assert!(!log.contains(&u32::from_be_bytes(A).to_string()), "{log}");
}

fn spd_of(memory: &Memory, index: usize) -> &Spd {
    let module = memory.modules().nth(index).unwrap().1;
    &module.spd
}
