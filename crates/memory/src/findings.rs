//! Lo que conviene revisar en la memoria.
//!
//! Son avisos, no errores: ante la duda no se dice nada.

use crate::spd::{self, ProfileKind};
use crate::{Channels, Memory, Spd};

#[derive(Clone, Debug, PartialEq)]
pub enum Finding {
    /// Los módulos traen un perfil más rápido y no está activado. En MT/s.
    ProfileOff {
        kind: ProfileKind,
        current: u32,
        rated: u32,
    },
    /// La memoria anda más rápido que lo estándar, pero menos que su perfil. En MT/s.
    BelowProfile {
        kind: ProfileKind,
        current: u32,
        rated: u32,
    },
    /// Hay un módulo puesto que la BIOS no informa: puede estar mal colocado.
    UnlistedModule { address: u8, size_mib: u32 },
    /// Un solo canal, o dos con distinta cantidad.
    Channels(Channels),
}

/// Del más importante al menos importante.
pub(crate) fn all(memory: &Memory) -> Vec<Finding> {
    let mut findings = Vec::new();
    for unlisted in &memory.unlisted {
        findings.push(Finding::UnlistedModule {
            address: unlisted.address,
            size_mib: unlisted.module.size_mib,
        });
    }
    findings.extend(unused_profile(memory));
    findings.extend(poor_channels(memory));
    findings
}

/// La BIOS no sirve para saberlo: con el perfil apagado informa la velocidad estándar como si fuera
/// la máxima. Hay que comparar con lo que dice el SPD.
fn unused_profile(memory: &Memory) -> Option<Finding> {
    let current = memory.speed()?;
    let modules = readable(memory);
    let jedec = modules.iter().filter_map(|spd| spd.jedec_speed()).min()?;

    // Todos los módulos andan a la velocidad del más lento. Si uno no tiene perfil, no hay qué activar.
    let profiles: Option<Vec<_>> = modules.iter().map(|spd| spd.fastest_profile()).collect();
    let slowest = profiles?.into_iter().min_by_key(|p| p.timings.speed)?;
    let rated = slowest.timings.speed;
    let kind = slowest.kind;

    // Con el perfil a la misma velocidad que la estándar no se puede saber si está activado.
    if is_at_most(rated, jedec) || is_at_least(current, rated) {
        return None;
    }
    if is_at_most(current, jedec) {
        return Some(Finding::ProfileOff {
            kind,
            current,
            rated,
        });
    }
    Some(Finding::BelowProfile {
        kind,
        current,
        rated,
    })
}

fn readable(memory: &Memory) -> Vec<&spd::Module> {
    let mut readable = Vec::new();
    for (_, module) in memory.modules() {
        if let Spd::Read(spd) = &module.spd {
            readable.push(spd.as_ref());
        }
    }
    readable
}

// Las dos comparaciones perdonan un 2 %, porque cada BIOS redondea la velocidad a su manera.

fn is_at_most(speed: u32, limit: u32) -> bool {
    u64::from(speed) * 100 <= u64::from(limit) * 102
}

fn is_at_least(speed: u32, target: u32) -> bool {
    u64::from(speed) * 100 >= u64::from(target) * 98
}

fn poor_channels(memory: &Memory) -> Option<Finding> {
    let channels = memory.channels();
    let worth_saying = match channels {
        // Con un solo módulo no hay nada que acomodar.
        Channels::Even(1) => memory.modules().count() > 1,
        Channels::Uneven { .. } => true,
        Channels::Even(_) | Channels::Unknown => false,
    };
    worth_saying.then_some(Finding::Channels(channels))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::{memory, spd_module};

    /// Dos módulos en doble canal, andando a `current` MT/s. El SPD dice 2400 y su perfil, `rated`.
    fn running_at(current: u32, rated: u32) -> Memory {
        let mut memory = memory(&[("DIMM_A2", 8), ("DIMM_B2", 8)]);
        for slot in &mut memory.slots {
            let module = slot.module.as_mut().unwrap();
            let mut spd = spd_module([0; 4]);
            spd.profiles[0].timings.speed = rated;
            module.speed = Some(current);
            module.spd = Spd::Read(Box::new(spd));
        }
        memory
    }

    #[test]
    fn the_standard_speed_means_the_profile_is_off() {
        let off = Finding::ProfileOff {
            kind: ProfileKind::Xmp,
            current: 2400,
            rated: 3200,
        };
        assert_eq!(all(&running_at(2400, 3200)), [off]);
    }

    #[test]
    fn a_speed_in_between_is_below_the_profile() {
        let below = Finding::BelowProfile {
            kind: ProfileKind::Xmp,
            current: 2933,
            rated: 3200,
        };
        assert_eq!(all(&running_at(2933, 3200)), [below]);
    }

    #[test]
    fn the_speed_of_the_profile_has_nothing_to_say() {
        assert_eq!(all(&running_at(3200, 3200)), []);
        // Algunas BIOS redondean para abajo.
        assert_eq!(all(&running_at(3192, 3200)), []);
    }

    #[test]
    fn an_absurd_speed_does_not_overflow() {
        assert_eq!(all(&running_at(u32::MAX, 3200)), []);
    }

    #[test]
    fn a_profile_as_fast_as_the_standard_has_nothing_to_say() {
        assert_eq!(all(&running_at(2133, 2400)), []);
    }

    #[test]
    fn one_module_without_a_profile_is_enough_to_say_nothing() {
        let mut memory = running_at(2400, 3200);
        let module = memory.slots[0].module.as_mut().unwrap();
        let mut spd = spd_module([0; 4]);
        spd.profiles.clear();
        module.spd = Spd::Read(Box::new(spd));
        assert_eq!(all(&memory), []);
    }

    #[test]
    fn without_the_spd_there_is_nothing_to_compare() {
        let memory = memory(&[("DIMM_A2", 8), ("DIMM_B2", 8)]);
        assert_eq!(all(&memory), []);
    }

    #[test]
    fn one_channel_matters_only_with_several_modules() {
        assert_eq!(all(&memory(&[("DIMM_A2", 8)])), []);
        assert_eq!(
            all(&memory(&[("DIMM_A1", 8), ("DIMM_A2", 8)])),
            [Finding::Channels(Channels::Even(1))]
        );
    }
}
