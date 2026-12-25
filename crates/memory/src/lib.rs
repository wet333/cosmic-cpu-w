//! La memoria RAM: qué módulos hay en cada ranura, cuánta se usa y si está bien configurada.
//!
//! La lectura va en dos pasos, porque uno es lento:
//!
//! 1. [`read`] es instantánea: lo que la BIOS le contó al sistema al arrancar.
//! 2. [`Memory::read_spd`] tarda uno o dos segundos: lee el chip de cada módulo, de donde salen los
//!    tiempos y los perfiles XMP. Se hace una sola vez, fuera del hilo de la ventana.
//!
//! | Archivo | De qué se ocupa |
//! |---|---|
//! | `dmi.rs` | Las ranuras, de la base de datos de udev. |
//! | `eeprom.rs` | Leer los bytes del SPD, que a veces falla y hay que insistir. |
//! | `join.rs` | A qué ranura corresponde cada SPD. |
//! | `channels.rs` | Si la memoria trabaja en doble canal, según las ranuras. |
//! | `findings.rs` | Lo que conviene revisar: el perfil XMP apagado, un módulo sin usar… |
//! | `usage.rs` | Cuánta memoria se usa, de `/proc/meminfo`. |

mod channels;
mod dmi;
mod eeprom;
mod findings;
mod join;
#[cfg(test)]
mod samples;
mod usage;

pub use channels::Channels;
pub use cpuw_spd as spd;
pub use findings::Finding;
pub use usage::{Usage, usage};

use std::path::Path;

/// La memoria instalada.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Memory {
    /// Todas las ranuras, también las vacías, en el orden de la placa.
    pub slots: Vec<Slot>,
    /// Lo máximo que admite la placa, en bytes.
    pub max_capacity: Option<u64>,
    /// Módulos que responden en la placa pero que la BIOS no informa.
    pub unlisted: Vec<Unlisted>,
}

/// Una ranura de la placa madre.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    /// El nombre que tiene en la placa: `DIMM_A2`.
    pub name: String,
    /// `None` si está vacía.
    pub module: Option<Module>,
}

/// Un módulo de RAM, según la BIOS.
#[derive(Clone, Debug, PartialEq)]
pub struct Module {
    /// En bytes.
    pub size: u64,
    /// `DDR4`.
    pub kind: Option<String>,
    /// `DIMM`, `SODIMM`, o `Row Of Chips` si está soldada.
    pub form: Option<String>,
    /// La velocidad a la que está andando ahora, en MT/s.
    pub speed: Option<u32>,
    pub maker: Option<String>,
    pub part_number: Option<String>,
    pub ranks: Option<u8>,
    pub ecc: bool,
    pub spd: Spd,
    /// Solo sirve para encontrar su SPD. No se muestra ni se guarda.
    pub(crate) serial: Option<join::Serial>,
}

/// Lo que se sabe del SPD de un módulo.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Spd {
    /// Todavía no se leyó.
    #[default]
    Pending,
    /// No hay un SPD que se pueda leer (memoria soldada, o el kernel no lo muestra).
    Missing,
    /// Está, pero falló la lectura. Reintentar puede funcionar.
    Failed,
    Read(Box<spd::Module>),
}

/// Un módulo que responde en la placa pero que no está en la lista de la BIOS.
#[derive(Clone, Debug, PartialEq)]
pub struct Unlisted {
    /// Su dirección en la placa: `0x50`.
    pub address: u8,
    pub module: spd::Module,
}

/// Las ranuras y los módulos, sin el SPD. `root` es `/`, o una carpeta de prueba.
pub fn read(root: &Path) -> Memory {
    dmi::read(root)
}

impl Slot {
    /// El canal al que pertenece, si su nombre lo dice: `A`.
    pub fn channel(&self) -> Option<String> {
        channels::channel_of(&self.name)
    }
}

impl Memory {
    /// Completa cada módulo con su SPD. Tarda: no llamarla desde la ventana.
    ///
    /// Se puede repetir si algo falló: lo que ya se había leído bien no se pierde.
    pub fn read_spd(&mut self, root: &Path) {
        join::join(self, eeprom::read_all(root));
    }

    /// Lo que falló vuelve a figurar como «todavía no se leyó», para intentarlo de nuevo.
    pub fn forget_failed_reads(&mut self) {
        let modules = self
            .slots
            .iter_mut()
            .filter_map(|slot| slot.module.as_mut());
        for module in modules.filter(|module| module.spd == Spd::Failed) {
            module.spd = Spd::Pending;
        }
    }

    /// Está soldada a la placa: no hay ranuras ni módulos, y cada «módulo» es un chip.
    pub fn is_soldered(&self) -> bool {
        let is_chip = |module: &Module| module.form.as_deref() == Some("Row Of Chips");
        // Una ranura vacía cuenta: hay notebooks con una parte soldada y lugar para un módulo más.
        let is_soldered = |slot: &Slot| slot.module.as_ref().is_some_and(is_chip);
        !self.slots.is_empty() && self.slots.iter().all(is_soldered)
    }

    /// Los módulos puestos, con el nombre de su ranura.
    pub fn modules(&self) -> impl Iterator<Item = (&str, &Module)> {
        self.slots
            .iter()
            .filter_map(|slot| Some((slot.name.as_str(), slot.module.as_ref()?)))
    }

    /// Lo instalado según la BIOS, en bytes.
    pub fn installed(&self) -> u64 {
        self.modules().map(|(_, module)| module.size).sum()
    }

    /// La velocidad de ahora, en MT/s. Todos los módulos van a la del más lento.
    pub fn speed(&self) -> Option<u32> {
        self.modules().filter_map(|(_, module)| module.speed).min()
    }

    /// `DDR4`, si todos dicen lo mismo.
    pub fn kind(&self) -> Option<&str> {
        let mut kinds = self
            .modules()
            .filter_map(|(_, module)| module.kind.as_deref());
        let first = kinds.next()?;
        kinds.all(|kind| kind == first).then_some(first)
    }

    /// Los canales, deducidos del nombre de las ranuras: el controlador de memoria no se puede leer
    /// sin root.
    pub fn channels(&self) -> Channels {
        channels::deduce(self)
    }

    /// Lo que conviene revisar.
    pub fn findings(&self) -> Vec<Finding> {
        findings::all(self)
    }
}
