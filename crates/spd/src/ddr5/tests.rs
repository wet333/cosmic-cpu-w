//! Prueba DDR5 con un SPD armado a mano: los publicados traen el número de serie de alguien.

use super::*;
use crate::{Profile, ProfileKind, Timings};

/// Un módulo inventado de 16 GB: 1 rango, chips x8 de 16 Gb, DDR5-4800 CL40.
fn synthetic() -> Vec<u8> {
    let mut b = vec![0; SIZE];
    b[2] = 0x12;
    b[3] = 0x02;
    b[4] = 0x04;
    b[6] = 0x20;
    b[235] = 0x22;
    // CL 22, 28, 30, 36 y 40.
    b[24..26].copy_from_slice(&[0b0011_0010, 0b0000_0101]);
    write_times(&mut b, 20, 30, [416, 16640, 16640, 16640, 32000, 48640]);
    b[512..517].copy_from_slice(&[0x01, 0x98, 0x00, 0x24, 0x07]);
    b[517..521].copy_from_slice(&[1, 2, 3, 4]);
    b[521..551].fill(b' ');
    b[521..530].copy_from_slice(b"SYNTHETIC");
    b[552..554].copy_from_slice(&[0x80, 0xAD]);
    sign(&mut b, 0, 510);
    b
}

/// Los perfiles 1 y 3 de XMP: 6000 CL38 y 5600 CL40, los dos a 1,25 V.
fn add_xmp(b: &mut [u8]) {
    b[640..644].copy_from_slice(&[0x0C, 0x4A, 0x30, 0b101]);
    sign(b, 640, 702);
    for (start, times) in [
        (704, [333, 12654, 12654, 12654, 25974, 38628]),
        (832, [357, 14280, 14280, 14280, 29988, 44268]),
    ] {
        b[start + 1] = 0x25;
        // CL 38 y 40.
        b[start + 8] = 0b0000_0110;
        write_times(b, start + 5, start + 13, times);
        sign(b, start, start + 62);
    }
}

/// El perfil 1 de EXPO: 6000 CL30 a 1,35 V.
fn add_expo(b: &mut [u8]) {
    b[832..960].fill(0);
    b[832..838].copy_from_slice(b"EXPO\x10\x01");
    b[842] = 0x27;
    write_times(b, 846, 848, [333, 9990, 12654, 12654, 25308, 37962]);
    sign(b, 832, 958);
}

fn write_times(b: &mut [u8], tck_at: usize, others_at: usize, times: [u16; 6]) {
    b[tck_at..tck_at + 2].copy_from_slice(&times[0].to_le_bytes());
    for (index, time) in times[1..].iter().enumerate() {
        let at = others_at + 2 * index;
        b[at..at + 2].copy_from_slice(&time.to_le_bytes());
    }
}

/// Escribe en `end` la suma de control de los bytes de `start` a `end`.
fn sign(b: &mut [u8], start: usize, end: usize) {
    let sum = crc::checksum(&b[start..end]);
    b[end..end + 2].copy_from_slice(&sum.to_le_bytes());
}

fn row(timings: &Timings) -> (u32, [u16; 5]) {
    let t = timings;
    (t.speed, [t.cl, t.trcd, t.trp, t.tras, t.trc])
}

fn names(profiles: &[Profile]) -> Vec<(ProfileKind, u8, u32)> {
    let name = |p: &Profile| (p.kind, p.number, p.timings.speed);
    profiles.iter().map(name).collect()
}

#[test]
fn identity_is_read() {
    let module = decode(&synthetic()).unwrap();
    assert_eq!(module.generation, Generation::Ddr5);
    assert_eq!(module.form, Some("UDIMM"));
    assert_eq!(module.size_mib, 16384);
    assert_eq!(module.ranks, 1);
    assert!(!module.ecc);
    assert_eq!(module.maker, Some("Kingston"));
    assert_eq!(module.chip_maker, Some("SK Hynix"));
    assert_eq!(module.part_number, "SYNTHETIC");
    assert_eq!(module.made, Some((2024, 7)));
    assert_eq!(module.serial, [1, 2, 3, 4]);
    assert!(module.profiles.is_empty());
}

#[test]
fn the_last_jedec_row_is_the_top_speed() {
    let module = decode(&synthetic()).unwrap();
    assert_eq!(module.jedec.len(), 5);
    let top = module.jedec.last().unwrap();
    assert_eq!(row(top), (4800, [40, 40, 40, 77, 117]));
    assert_eq!(top.volts, 1.1);
}

#[test]
fn xmp_3_profiles_are_read() {
    let mut bytes = synthetic();
    add_xmp(&mut bytes);
    let profiles = decode(&bytes).unwrap().profiles;
    assert_eq!(
        names(&profiles),
        [(ProfileKind::Xmp, 1, 6000), (ProfileKind::Xmp, 3, 5600)]
    );
    assert_eq!(row(&profiles[0].timings), (6000, [38, 38, 38, 78, 116]));
    assert_eq!(profiles[0].timings.volts, 1.25);
}

#[test]
fn expo_takes_the_place_of_the_third_xmp_profile() {
    let mut bytes = synthetic();
    add_xmp(&mut bytes);
    add_expo(&mut bytes);
    let profiles = decode(&bytes).unwrap().profiles;
    assert_eq!(
        names(&profiles),
        [(ProfileKind::Xmp, 1, 6000), (ProfileKind::Expo, 1, 6000)]
    );
    assert_eq!(row(&profiles[1].timings), (6000, [30, 38, 38, 76, 114]));
    assert_eq!(profiles[1].timings.volts, 1.35);
}

#[test]
fn a_profile_with_a_bad_checksum_is_left_out() {
    let mut bytes = synthetic();
    add_xmp(&mut bytes);
    bytes[704 + 13] ^= 1;
    let profiles = decode(&bytes).unwrap().profiles;
    assert_eq!(names(&profiles), [(ProfileKind::Xmp, 3, 5600)]);
}

#[test]
fn reserved_chip_codes_are_an_error_and_not_a_wrong_size() {
    let mut bytes = synthetic();
    bytes[4] = 0x1F;
    sign(&mut bytes, 0, 510);
    assert_eq!(decode(&bytes), Err(Error::UnknownChips));
}
