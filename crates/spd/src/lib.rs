//! Decodifica el SPD: el chip de cada módulo de RAM donde el fabricante anota qué es y a qué
//! velocidades puede andar.
//!
//! Es una función pura: recibe los bytes y devuelve un [`Module`]. No abre archivos ni sabe de Linux;
//! de eso se ocupa `cpuw-memory`.
//!
//! | Archivo | De qué se ocupa |
//! |---|---|
//! | `ddr4.rs`, `ddr5.rs` | Dónde está cada dato en cada generación. |
//! | `xmp.rs`, `expo.rs` | Los perfiles de velocidad de Intel y de AMD. |
//! | `fields.rs` | Los campos que se escriben igual en las dos: fabricante, fecha, texto. |
//! | `clocks.rs` | De picosegundos a ciclos, con el redondeo de cada generación. |
//! | `crc.rs` | La suma de control. |

mod clocks;
mod crc;
mod ddr4;
mod ddr5;
mod expo;
mod fields;
mod xmp;

/// Lo que dice el SPD de un módulo.
#[derive(Clone, Debug, PartialEq)]
pub struct Module {
    pub generation: Generation,
    /// `UDIMM`, `SO-DIMM`, `RDIMM`…
    pub form: Option<&'static str>,
    pub size_mib: u32,
    pub ranks: u8,
    pub ecc: bool,
    /// Quién armó el módulo: `Kingston`.
    pub maker: Option<&'static str>,
    /// Quién hizo los chips: `Samsung`.
    pub chip_maker: Option<&'static str>,
    pub part_number: String,
    /// Año y semana de fabricación.
    pub made: Option<(u16, u8)>,
    /// Solo sirve para saber en qué ranura está. No se muestra ni se guarda.
    pub serial: [u8; 4],
    /// Las velocidades estándar (JEDEC), de la más lenta a la más rápida.
    pub jedec: Vec<Timings>,
    /// Los perfiles del fabricante (XMP o EXPO), en el orden en que están en el módulo.
    pub profiles: Vec<Profile>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Generation {
    Ddr4,
    Ddr5,
}

/// Una velocidad con sus tiempos, que se cuentan en ciclos de reloj.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timings {
    /// En MT/s: el número comercial, «DDR4-3200». La frecuencia real es la mitad.
    pub speed: u32,
    pub cl: u16,
    pub trcd: u16,
    pub trp: u16,
    pub tras: u16,
    pub trc: u16,
    pub volts: f32,
}

/// Una velocidad más alta que la estándar, que hay que activar en la BIOS.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub kind: ProfileKind,
    /// 1, 2 o 3.
    pub number: u8,
    pub timings: Timings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileKind {
    /// De Intel. Casi todas las placas AMD también lo aceptan.
    Xmp,
    /// De AMD, solo en DDR5.
    Expo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Faltan bytes.
    TooShort,
    /// Es de una generación que este crate no conoce (el byte 2 del SPD).
    UnknownGeneration(u8),
    /// La suma de control no coincide: se leyó mal.
    BadChecksum,
    /// Los chips son de un tipo que este crate no conoce, así que no se puede saber el tamaño.
    UnknownChips,
}

impl Module {
    /// La velocidad estándar más alta, en MT/s: a la que arranca si no se activa ningún perfil.
    pub fn jedec_speed(&self) -> Option<u32> {
        self.jedec.iter().map(|t| t.speed).max()
    }

    /// El perfil más rápido, si tiene alguno.
    pub fn fastest_profile(&self) -> Option<&Profile> {
        self.profiles.iter().max_by_key(|p| p.timings.speed)
    }
}

/// Decodifica un SPD entero: 512 bytes en DDR4, 1024 en DDR5.
pub fn decode(bytes: &[u8]) -> Result<Module, Error> {
    // El byte 2 dice la generación en todos los SPD, desde los primeros.
    match bytes.get(2) {
        None => Err(Error::TooShort),
        Some(0x0C | 0x0E) => ddr4::decode(bytes),
        Some(0x12) => ddr5::decode(bytes),
        Some(other) => Err(Error::UnknownGeneration(*other)),
    }
}
