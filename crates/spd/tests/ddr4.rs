//! Un módulo DDR4 de verdad: Kingston KF3200C16D4/8GX, con el número de serie en cero.

use cpuw_spd::{Error, Generation, ProfileKind, Timings, decode};

const KINGSTON: &[u8] = include_bytes!("data/kf3200c16d4_8gx.bin");

#[test]
fn identity_matches_the_label() {
    let module = decode(KINGSTON).unwrap();
    assert_eq!(module.generation, Generation::Ddr4);
    assert_eq!(module.form, Some("UDIMM"));
    assert_eq!(module.size_mib, 8192);
    assert_eq!(module.ranks, 1);
    assert!(!module.ecc);
    assert_eq!(module.maker, Some("Kingston"));
    assert_eq!(module.chip_maker, Some("Samsung"));
    assert_eq!(module.part_number, "KF3200C16D4/8GX");
    assert_eq!(module.made, Some((2021, 38)));
}

#[test]
fn jedec_table_goes_from_slowest_to_fastest() {
    let table = decode(KINGSTON).unwrap().jedec;
    let rows: Vec<_> = table.iter().map(row).collect();
    // CL 18 también anda a 2400, pero CL 17 es mejor: queda una sola fila.
    assert_eq!(
        rows,
        [
            (1454, [10, 10, 10, 24, 34]),
            (1600, [11, 11, 11, 26, 37]),
            (1744, [12, 12, 12, 28, 40]),
            (1890, [13, 13, 13, 31, 44]),
            (2036, [14, 14, 14, 33, 47]),
            (2180, [15, 15, 15, 35, 50]),
            (2326, [16, 16, 16, 38, 54]),
            (2400, [17, 17, 17, 39, 55]),
        ]
    );
    assert!(table.iter().all(|timings| timings.volts == 1.2));
}

#[test]
fn both_xmp_profiles_are_read() {
    let module = decode(KINGSTON).unwrap();
    let [first, second] = module.profiles.as_slice() else {
        panic!("{:?}", module.profiles);
    };
    assert_eq!((first.kind, first.number), (ProfileKind::Xmp, 1));
    assert_eq!(row(&first.timings), (3200, [16, 18, 18, 36, 74]));
    assert_eq!(first.timings.volts, 1.35);
    assert_eq!((second.kind, second.number), (ProfileKind::Xmp, 2));
    assert_eq!(row(&second.timings), (3000, [15, 17, 17, 36, 69]));
    assert_eq!(second.timings.volts, 1.35);
}

#[test]
fn top_speeds_are_easy_to_ask() {
    let module = decode(KINGSTON).unwrap();
    assert_eq!(module.jedec_speed(), Some(2400));
    assert_eq!(module.fastest_profile().unwrap().timings.speed, 3200);
}

#[test]
fn a_bad_read_is_an_error() {
    let mut bytes = KINGSTON.to_vec();
    bytes[24] ^= 1;
    assert_eq!(decode(&bytes), Err(Error::BadChecksum));
}

#[test]
fn a_short_read_is_an_error() {
    assert_eq!(decode(&[]), Err(Error::TooShort));
    assert_eq!(decode(&KINGSTON[..256]), Err(Error::TooShort));
}

#[test]
fn other_generations_are_an_error() {
    let mut ddr3 = KINGSTON.to_vec();
    ddr3[2] = 0x0B;
    assert_eq!(decode(&ddr3), Err(Error::UnknownGeneration(0x0B)));
}

fn row(timings: &Timings) -> (u32, [u16; 5]) {
    let t = timings;
    (t.speed, [t.cl, t.trcd, t.trp, t.tras, t.trc])
}
