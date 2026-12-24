//! A qué ranura corresponde cada SPD.
//!
//! La dirección del chip no lo dice: en una ASUS X570 el 0x51 es DIMM_B1 y el 0x52 es DIMM_A2. Lo
//! único que tienen en común la lista de la BIOS y el SPD es el número de serie.

use crate::eeprom::{Chip, Chips};
use crate::{Memory, Module, Spd, Unlisted, spd};

/// El número de serie de un módulo, según la BIOS.
#[derive(Clone, PartialEq)]
pub(crate) struct Serial(u32);

impl Serial {
    /// `None` si no es un número hexadecimal o si el fabricante lo dejó en blanco.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let number = u32::from_str_radix(text, 16).ok()?;
        (!is_blank(number)).then_some(Self(number))
    }

    /// Algunas BIOS escriben los bytes al revés.
    fn is(&self, spd: [u8; 4]) -> bool {
        self.0 == u32::from_be_bytes(spd) || self.0 == u32::from_le_bytes(spd)
    }
}

/// No muestra el número, para que nunca llegue a un registro.
impl std::fmt::Debug for Serial {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Serial(…)")
    }
}

fn is_blank(serial: u32) -> bool {
    serial == 0 || serial == u32::MAX
}

/// Le pone a cada módulo su SPD. Se puede repetir: lo que ya se había leído bien no se pierde.
pub(crate) fn join(memory: &mut Memory, chips: Chips) {
    let found = chips.read.len();
    let without_slot = join_by_serial(memory, chips.read);
    let none_matched = without_slot.len() == found;

    if none_matched && !chips.any_failed {
        join_by_model(memory, &without_slot);
    }
    let all_have_serial = memory.modules().all(|(_, module)| module.serial.is_some());
    if !none_matched
        && all_have_serial
        && let Some(unlisted) = unlisted(&without_slot)
    {
        memory.unlisted = vec![unlisted];
    }
    explain_missing(memory, chips.any_failed);
}

/// Devuelve los SPD que no son de ninguna ranura.
fn join_by_serial(memory: &mut Memory, mut chips: Vec<Chip>) -> Vec<Chip> {
    for module in modules_mut(memory) {
        let Some(serial) = &module.serial else {
            continue;
        };
        let position = chips.iter().position(|chip| serial.is(chip.module.serial));
        if let Some(position) = position {
            let chip = chips.remove(position);
            set_spd(module, chip.module);
        }
    }
    chips
}

/// Hay BIOS que no informan la serie. Si todos los SPD son del mismo modelo dicen lo mismo, así que
/// sirve cualquiera; menos por la fecha, que es de cada módulo.
fn join_by_model(memory: &mut Memory, chips: &[Chip]) {
    let Some(first) = chips.first() else {
        return;
    };
    let is_same_model = |chip: &Chip| {
        chip.module.part_number == first.module.part_number
            && chip.module.size_mib == first.module.size_mib
    };
    if !chips.iter().all(is_same_model) {
        return;
    }
    let shared = spd::Module {
        made: None,
        ..first.module.clone()
    };
    for module in modules_mut(memory) {
        let part_number = module.part_number.as_ref();
        let same_part = part_number.is_none_or(|part| *part == shared.part_number);
        if same_part && module.size == bytes(shared.size_mib) {
            set_spd(module, shared.clone());
        }
    }
}

/// Un SPD sin ranura es un módulo que la BIOS no vio, pero solo si algún otro coincidió, porque eso
/// demuestra que esta BIOS informa bien las series, y si ninguna ranura quedó sin serie, porque el SPD
/// podría ser de ella. Si sobran varios, lo más probable es que las escriba de otra forma.
fn unlisted(without_slot: &[Chip]) -> Option<Unlisted> {
    let [chip] = without_slot else {
        return None;
    };
    if is_blank(u32::from_be_bytes(chip.module.serial)) {
        return None;
    }
    Some(Unlisted {
        address: chip.address,
        module: without_serial(chip.module.clone()),
    })
}

/// Si algún SPD falló no se sabe de qué ranura era, así que puede ser de cualquiera de las que faltan.
fn explain_missing(memory: &mut Memory, any_failed: bool) {
    for module in modules_mut(memory) {
        if matches!(module.spd, Spd::Read(_)) {
            continue;
        }
        module.spd = if any_failed {
            Spd::Failed
        } else {
            Spd::Missing
        };
    }
}

/// Guarda el SPD y completa con él lo que la BIOS no dijo.
fn set_spd(module: &mut Module, spd: spd::Module) {
    if module.kind.is_none() {
        module.kind = Some(kind(spd.generation).to_string());
    }
    if module.maker.is_none() {
        module.maker = spd.maker.map(str::to_string);
    }
    if module.part_number.is_none() && !spd.part_number.is_empty() {
        module.part_number = Some(spd.part_number.clone());
    }
    if module.ranks.is_none() {
        module.ranks = Some(spd.ranks);
    }
    module.spd = Spd::Read(Box::new(without_serial(spd)));
}

/// La serie ya cumplió su función. Se borra porque `spd::Module` la mostraría en un registro.
fn without_serial(spd: spd::Module) -> spd::Module {
    spd::Module {
        serial: [0; 4],
        ..spd
    }
}

fn kind(generation: spd::Generation) -> &'static str {
    match generation {
        spd::Generation::Ddr4 => "DDR4",
        spd::Generation::Ddr5 => "DDR5",
    }
}

fn bytes(mib: u32) -> u64 {
    u64::from(mib) * 1024 * 1024
}

fn modules_mut(memory: &mut Memory) -> impl Iterator<Item = &mut Module> {
    let slots = memory.slots.iter_mut();
    slots.filter_map(|slot| slot.module.as_mut())
}

#[cfg(test)]
mod tests;
