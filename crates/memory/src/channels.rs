//! Si la memoria trabaja en uno, dos o más canales.

use crate::Memory;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channels {
    /// El nombre de las ranuras no alcanza para saberlo.
    Unknown,
    /// Todos los canales con la misma cantidad: 1 es simple, 2 es doble…
    Even(usize),
    /// Dos canales con distinta cantidad: una parte anda en doble canal y el resto en simple. En bytes.
    Uneven { dual: u64, single: u64 },
}

pub(crate) fn deduce(memory: &Memory) -> Channels {
    let mut sizes: BTreeMap<String, u64> = BTreeMap::new();
    for (slot, module) in memory.modules() {
        let Some(channel) = channel_of(slot) else {
            return Channels::Unknown;
        };
        *sizes.entry(channel).or_default() += module.size;
    }
    let sizes: Vec<u64> = sizes.into_values().collect();
    match sizes[..] {
        [] => Channels::Unknown,
        [a, b] if a != b => Channels::Uneven {
            dual: 2 * a.min(b),
            single: a.abs_diff(b),
        },
        [first, ..] if sizes.iter().all(|size| *size == first) => Channels::Even(sizes.len()),
        _ => Channels::Unknown,
    }
}

/// El canal al que pertenece una ranura, según su nombre. Cada fabricante lo escribe a su manera:
///
/// | Nombre | Canal |
/// |---|---|
/// | `Controller1-ChannelA-DIMM0` (Intel desde la 12.ª generación) | `1A` |
/// | `ChannelA-DIMM0`, `P0 CHANNEL A` | `A` |
/// | `DIMM_A2` | `A` |
/// | `DIMM 0`, `BANK 0` | no se sabe |
pub(crate) fn channel_of(slot: &str) -> Option<String> {
    let slot = slot.to_uppercase();
    if let Some(channel) = character_after(&slot, "CHANNEL") {
        // Con dos controladores hay dos canales A: son distintos.
        return match character_after(&slot, "CONTROLLER") {
            Some(controller) => Some(format!("{controller}{channel}")),
            None => Some(channel.to_string()),
        };
    }
    let (_, rest) = slot.split_once("DIMM")?;
    let mut rest = rest.trim_start_matches(['_', ' ']).chars();
    let letter = rest.next().filter(|c| matches!(c, 'A'..='H'))?;
    rest.next().filter(char::is_ascii_digit)?;
    Some(letter.to_string())
}

fn character_after(text: &str, word: &str) -> Option<char> {
    let (_, rest) = text.split_once(word)?;
    let next = rest.trim_start().chars().next();
    next.filter(char::is_ascii_alphanumeric)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::{GIB, memory};

    #[test]
    fn slot_names_of_every_maker_are_understood() {
        for (slot, channel) in [
            ("DIMM_A2", Some("A")),
            ("DIMMB1", Some("B")),
            ("ChannelA-DIMM0", Some("A")),
            ("P0 CHANNEL B DIMM 0", Some("B")),
            ("Controller0-ChannelA-DIMM0", Some("0A")),
            ("Controller1-ChannelA-DIMM0", Some("1A")),
            ("DIMM 0", None),
            ("BANK 0", None),
        ] {
            assert_eq!(channel_of(slot).as_deref(), channel, "{slot}");
        }
    }

    #[test]
    fn equal_channels_are_even() {
        assert_eq!(deduce(&memory(&[("DIMM_A2", 8)])), Channels::Even(1));
        let one_channel = memory(&[("DIMM_A1", 8), ("DIMM_A2", 8)]);
        assert_eq!(deduce(&one_channel), Channels::Even(1));
        let two_channels = memory(&[("DIMM_A2", 8), ("DIMM_B2", 8)]);
        assert_eq!(deduce(&two_channels), Channels::Even(2));
    }

    #[test]
    fn the_part_without_a_pair_runs_in_single_channel() {
        let memory = memory(&[("DIMM_A2", 8), ("DIMM_B1", 8), ("DIMM_B2", 8)]);
        assert_eq!(
            deduce(&memory),
            Channels::Uneven {
                dual: 16 * GIB,
                single: 8 * GIB
            }
        );
    }

    #[test]
    fn a_name_without_a_channel_is_unknown() {
        let memory = memory(&[("DIMM_A2", 8), ("DIMM 1", 8)]);
        assert_eq!(deduce(&memory), Channels::Unknown);
    }

    #[test]
    fn no_modules_is_unknown() {
        assert_eq!(deduce(&Memory::default()), Channels::Unknown);
    }
}
