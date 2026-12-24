//! Los perfiles EXPO de AMD (DDR5).

use crate::{Generation, Profile, ProfileKind, clocks, crc, ddr5};

pub(crate) fn is_present(b: &[u8; ddr5::SIZE]) -> bool {
    b[832..836] == *b"EXPO"
}

pub(crate) fn profiles(b: &[u8; ddr5::SIZE]) -> Vec<Profile> {
    if !is_present(b) || !crc::is_valid(&b[832..960]) {
        return Vec::new();
    }
    let mut profiles = Vec::new();
    for (number, enabled_bit, start) in [(1, 0, 842), (2, 4, 882)] {
        let enabled = b[837] >> enabled_bit & 1 == 1;
        if !enabled {
            continue;
        }
        let p = &b[start..start + 40];
        let times = ddr5::times(p, 4, 6);
        // EXPO no dice qué CL admite.
        if let Some(timings) = clocks::profile(Generation::Ddr5, &times, &[], ddr5::volts(p[0])) {
            profiles.push(Profile {
                kind: ProfileKind::Expo,
                number,
                timings,
            });
        }
    }
    profiles
}
