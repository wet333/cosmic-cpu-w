//! Leer los bytes del SPD de cada módulo.
//!
//! No alcanza con leer el archivo, porque el bus de la placa es lento y falla mucho. En la máquina
//! donde se probó fallan 6 de cada 10 lecturas enteras, y alguna «sale bien» con un byte cambiado.
//! Por eso se lee de a pedazos chicos, dos veces cada uno, y al final decide la suma de control.

use crate::spd::{self, Error};
use std::fs::File;
use std::io::ErrorKind;
use std::os::unix::fs::FileExt;
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

const CHUNK: usize = 32;
const MAX_TRIES: usize = 20;
const PAUSE: Duration = Duration::from_millis(10);

/// Lo que se encontró en la placa.
#[derive(Default)]
pub(crate) struct Chips {
    pub read: Vec<Chip>,
    /// Hay al menos uno que está pero no se pudo leer.
    pub any_failed: bool,
}

pub(crate) struct Chip {
    pub address: u8,
    pub module: spd::Module,
}

impl Chips {
    /// `bytes` es `None` si no se pudieron leer.
    fn add(&mut self, address: u8, bytes: Option<Vec<u8>>) {
        let Some(bytes) = bytes else {
            self.any_failed = true;
            return;
        };
        match spd::decode(&bytes) {
            Ok(module) => self.read.push(Chip { address, module }),
            // Se leyó bien, pero es una memoria que no se conoce: reintentar no cambia nada.
            Err(Error::UnknownGeneration(_) | Error::UnknownChips) => {}
            Err(Error::TooShort | Error::BadChecksum) => self.any_failed = true,
        }
    }
}

pub(crate) fn read_all(root: &Path) -> Chips {
    let mut chips = Chips::default();
    for device in cpuw_sysfs::entries(root.join("sys/bus/i2c/devices")) {
        let Some(size) = size(&device) else {
            continue;
        };
        let Some(address) = address(cpuw_sysfs::name(&device)) else {
            continue;
        };
        chips.add(address, read_bytes(&device.join("eeprom"), size));
    }
    chips
}

/// La carpeta se llama `0-0051`: el bus y la dirección en hexadecimal.
fn address(folder: &str) -> Option<u8> {
    let (_bus, address) = folder.split_once('-')?;
    u8::from_str_radix(address, 16).ok()
}

/// El tamaño del SPD, según el controlador que usa el kernel. `None` si el aparato es otra cosa.
fn size(device: &Path) -> Option<usize> {
    match cpuw_sysfs::text(device.join("name"))?.as_str() {
        "ee1004" => Some(512),
        "spd5118" => Some(1024),
        _ => None,
    }
}

fn read_bytes(path: &Path, size: usize) -> Option<Vec<u8>> {
    let file = File::open(path).ok()?;
    let mut bytes = Vec::with_capacity(size);
    while bytes.len() < size {
        bytes.extend(read_chunk(&file, bytes.len() as u64)?);
    }
    Some(bytes)
}

/// Lee un pedazo hasta que dos lecturas seguidas den lo mismo. Importa porque la suma de control no
/// cubre el nombre del módulo ni los perfiles XMP de DDR4.
fn read_chunk(file: &File, offset: u64) -> Option<[u8; CHUNK]> {
    let mut previous = None;
    for _ in 0..MAX_TRIES {
        let mut chunk = [0; CHUNK];
        if let Err(error) = file.read_exact_at(&mut chunk, offset) {
            // El bus quedó trabado y el kernel no pudo reiniciarlo: insistir solo llena su registro.
            if error.kind() == ErrorKind::ResourceBusy {
                return None;
            }
            sleep(PAUSE);
            continue;
        }
        if previous == Some(chunk) {
            return previous;
        }
        previous = Some(chunk);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_comes_from_the_folder_name() {
        assert_eq!(address("0-0051"), Some(0x51));
        assert_eq!(address("i2c-ASUE1200:00"), None);
    }

    #[test]
    fn only_a_bad_read_is_worth_a_retry() {
        let mut unreadable = Chips::default();
        unreadable.add(0x50, None);
        assert!(unreadable.any_failed);

        let lpddr4 = vec![0x23, 0x11, 0x10];
        let mut unknown = Chips::default();
        unknown.add(0x50, Some(lpddr4));
        assert!(!unknown.any_failed);
        assert!(unknown.read.is_empty());
    }
}
