//! Los sensores de NVIDIA que NVML no da: punto más caliente, memoria y voltaje.
//!
//! Salen de NVAPI, otra biblioteca del driver. NVIDIA no documenta las llamadas de estos sensores, y
//! una versión nueva del driver las puede romper. LACT, un programa conocido para placas de video, usa las
//! mismas, y de ahí salen los números y las estructuras: <https://github.com/ilya-zlobintsev/LACT>,
//! Copyright (c) 2023 Ilya Zlobintsev, con licencia MIT (`LICENSES/MIT-LACT.txt`).
//!
//! Cómo se limita el riesgo:
//!
//! - Solo se lee. NVAPI también puede cambiar voltajes y frecuencias: esas llamadas no están acá.
//! - Cualquier respuesta que no sea «bien» deja el dato vacío.
//! - Es opcional: borrar este archivo solo hace perder tres filas.
//!
//! Es el único archivo con `unsafe` del proyecto: el compilador no puede revisar una biblioteca ajena.

#![allow(unsafe_code)]

use libloading::Library;
use std::ffi::c_void;
use std::mem::transmute;
use std::ptr;

const LIBRARY: &str = "libnvidia-api.so.1";

/// La única función con nombre. Las demás se le piden a ella, por número.
const QUERY_INTERFACE: &[u8] = b"nvapi_QueryInterface\0";
const INITIALIZE: u32 = 0x0150_e828;
const UNLOAD: u32 = 0xd22b_dd7e;
const LIST_GPUS: u32 = 0xe5ac_921f;
const BUS_NUMBER: u32 = 0x1be0_b8e5;
const TEMPERATURE_CHANNELS: u32 = 0x0bc8_163d;
const TEMPERATURES: u32 = 0x65fe_3aad;
const VOLTAGE: u32 = 0x465f_9bcf;

/// Lo que devuelve toda función cuando salió bien.
const OK: i32 = 0;
/// `NVAPI_MAX_PHYSICAL_GPUS`: el largo de la lista que hay que pasarle a [`LIST_GPUS`].
const MAX_GPUS: usize = 64;

/// Una placa, para NVAPI. No se puede mirar adentro.
type Handle = *mut c_void;
type QueryInterface = unsafe extern "C" fn(u32) -> *const c_void;
type Action = unsafe extern "C" fn() -> i32;
type ListGpus = unsafe extern "C" fn(*mut Handle, *mut u32) -> i32;
/// Todas las lecturas tienen esta forma: completan `T` para una placa.
type Getter<T> = unsafe extern "C" fn(Handle, *mut T) -> i32;

/// Los sensores de temperatura que tiene una placa.
#[repr(C)]
struct TemperatureChannels {
    version: u32,
    /// Un bit por cada canal que existe.
    mask: u32,
    reserved: [u8; 32],
    channels: [[u32; 21]; 32],
    /// Qué canal es el principal de cada tipo: ver [`HOTSPOT`] y [`MEMORY`]. 255 si no hay.
    primary: [u8; 5],
}

/// Las posiciones de `TemperatureChannels::primary`. El número de canal cambia en cada modelo.
const HOTSPOT: usize = 1;
const MEMORY: usize = 3;

#[repr(C)]
struct Temperatures {
    version: u32,
    /// Qué canales se piden.
    mask: u32,
    reserved: [u8; 32],
    /// En 1/256 de °C.
    channels: [i32; 32],
}

#[repr(C)]
struct Voltage {
    version: u32,
    reserved: [u8; 32],
    rail: u32,
    microvolts: u32,
    reserved_too: [u8; 32],
}

// NVAPI escribe en estas estructuras: con otro tamaño escribiría fuera de ellas.
const _: () = assert!(size_of::<TemperatureChannels>() == 2736);
const _: () = assert!(size_of::<Temperatures>() == 168);
const _: () = assert!(size_of::<Voltage>() == 76);

/// Cada estructura empieza con su tamaño y su número de versión. NVAPI rechaza los que no conoce.
const fn version<T>(number: u32) -> u32 {
    size_of::<T>() as u32 | (number << 16)
}

/// NVAPI, abierta.
///
/// Tiene punteros, así que no puede pasar a otro hilo: se usa en el mismo donde se abrió.
pub struct Nvapi {
    query: QueryInterface,
    gpus: Vec<Gpu>,
    /// `query` está adentro de la biblioteca: no sirve más si se cierra.
    _library: Library,
}

struct Gpu {
    handle: Handle,
    /// El segundo número de su dirección PCI.
    bus: u32,
    mask: u32,
    hotspot: Option<usize>,
    memory: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Readings {
    /// En °C.
    pub hotspot: Option<f64>,
    pub memory_temperature: Option<f64>,
    /// En voltios.
    pub voltage: Option<f64>,
}

impl Nvapi {
    /// `None` si la biblioteca no está o no quiere arrancar.
    pub fn load() -> Option<Self> {
        // SAFETY: es una biblioteca del driver de NVIDIA, preparada para que la abra cualquier programa.
        let library = unsafe { Library::new(LIBRARY) }.ok()?;
        // SAFETY: es la firma de esta función, la misma que usa LACT. La copia no se usa después de
        // cerrar la biblioteca, porque viven juntas en `Nvapi`.
        let query = *unsafe { library.get::<QueryInterface>(QUERY_INTERFACE) }.ok()?;

        run(query, INITIALIZE)?;
        let gpus = list_gpus(query)
            .into_iter()
            .filter_map(|handle| Gpu::find(query, handle))
            .collect();
        Some(Self {
            query,
            gpus,
            _library: library,
        })
    }

    /// `address` es la dirección PCI de la placa.
    pub fn read(&self, address: &str) -> Readings {
        let bus = bus_number(address);
        let Some(gpu) = self.gpus.iter().find(|gpu| Some(gpu.bus) == bus) else {
            return Readings::default();
        };
        let temperatures = self.temperatures(gpu);
        let celsius = |channel: Option<usize>| {
            let raw = temperatures.as_ref()?.channels.get(channel?)?;
            to_celsius(*raw)
        };
        Readings {
            hotspot: celsius(gpu.hotspot),
            memory_temperature: celsius(gpu.memory),
            voltage: self.voltage(gpu),
        }
    }

    fn temperatures(&self, gpu: &Gpu) -> Option<Temperatures> {
        let empty = Temperatures {
            version: version::<Temperatures>(2),
            mask: gpu.mask,
            reserved: [0; 32],
            channels: [0; 32],
        };
        ask(self.query, TEMPERATURES, gpu.handle, empty)
    }

    fn voltage(&self, gpu: &Gpu) -> Option<f64> {
        let empty = Voltage {
            version: version::<Voltage>(1),
            reserved: [0; 32],
            rail: 0,
            microvolts: 0,
            reserved_too: [0; 32],
        };
        let voltage = ask(self.query, VOLTAGE, gpu.handle, empty)?;
        (voltage.microvolts > 0).then(|| f64::from(voltage.microvolts) / 1_000_000.0)
    }
}

impl Drop for Nvapi {
    fn drop(&mut self) {
        // Suelta la placa: mientras NVAPI la tenga abierta, no se puede dormir.
        run(self.query, UNLOAD);
    }
}

impl Gpu {
    /// Averigua lo que no cambia: dónde está y qué sensores tiene.
    fn find(query: QueryInterface, handle: Handle) -> Option<Self> {
        let bus = ask(query, BUS_NUMBER, handle, 0_u32)?;
        let empty = TemperatureChannels {
            version: version::<TemperatureChannels>(2),
            mask: 0,
            reserved: [0; 32],
            channels: [[0; 21]; 32],
            primary: [255; 5],
        };
        // Sin los canales todavía se puede leer el voltaje.
        let found = ask(query, TEMPERATURE_CHANNELS, handle, empty);
        let (mask, primary) = found.map_or((0, [255; 5]), |found| (found.mask, found.primary));
        Some(Self {
            handle,
            bus,
            mask,
            hotspot: existing_channel(mask, primary[HOTSPOT]),
            memory: existing_channel(mask, primary[MEMORY]),
        })
    }
}

fn existing_channel(mask: u32, channel: u8) -> Option<usize> {
    let bit = 1_u32.checked_shl(u32::from(channel))?;
    (mask & bit != 0).then_some(usize::from(channel))
}

/// Las placas que no tienen el sensor a veces contestan 0 o 255.
fn to_celsius(raw: i32) -> Option<f64> {
    let celsius = f64::from(raw) / 256.0;
    (celsius > 0.0 && celsius < 255.0).then_some(celsius)
}

/// NVAPI solo dice este número de la dirección: 1 en `0000:01:00.0`.
fn bus_number(address: &str) -> Option<u32> {
    u32::from_str_radix(address.split(':').nth(1)?, 16).ok()
}

/// Llama a una función que no recibe nada.
fn run(query: QueryInterface, id: u32) -> Option<()> {
    // SAFETY: `query` es de una biblioteca abierta y devuelve la función `id`, o nulo si no la tiene, que
    // al pasar a `Option` es `None`. INITIALIZE y UNLOAD, los únicos usos, tienen la firma `Action`.
    let status = unsafe {
        let action = transmute::<*const c_void, Option<Action>>(query(id));
        action?()
    };
    (status == OK).then_some(())
}

fn list_gpus(query: QueryInterface) -> Vec<Handle> {
    let mut handles = [ptr::null_mut(); MAX_GPUS];
    let mut count = 0;
    // SAFETY: igual que en `run`, con la firma de LIST_GPUS. La lista tiene el largo que NVAPI exige y
    // las dos variables viven hasta que termina la llamada.
    let status = unsafe {
        let list = transmute::<*const c_void, Option<ListGpus>>(query(LIST_GPUS));
        list.map(|list| list(handles.as_mut_ptr(), &mut count))
    };
    if status != Some(OK) {
        return Vec::new();
    }
    handles.into_iter().take(count as usize).collect()
}

/// Le pide a una placa que complete `data`.
fn ask<T>(query: QueryInterface, id: u32, gpu: Handle, mut data: T) -> Option<T> {
    // SAFETY: igual que en `run`. Cada `id` se usa con la estructura que le corresponde, que es
    // `repr(C)`, tiene el tamaño comprobado al compilar y vive hasta que termina la llamada. `gpu` salió
    // de `list_gpus`.
    let status = unsafe {
        let getter = transmute::<*const c_void, Option<Getter<T>>>(query(id));
        getter?(gpu, &mut data)
    };
    (status == OK).then_some(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_channels_that_exist_are_used() {
        // Los de una RTX 3090: diez canales, y la memoria es el 9.
        assert_eq!(existing_channel(0x3ff, 1), Some(1));
        assert_eq!(existing_channel(0x3ff, 9), Some(9));
        assert_eq!(existing_channel(0x3ff, 10), None);
        assert_eq!(existing_channel(0x3ff, 255), None);
    }

    #[test]
    fn temperatures_have_a_fraction() {
        assert_eq!(to_celsius(64 * 256 + 128), Some(64.5));
    }

    #[test]
    fn impossible_temperatures_are_discarded() {
        assert_eq!(to_celsius(0), None);
        assert_eq!(to_celsius(255 * 256), None);
    }

    #[test]
    fn the_bus_is_the_second_number_of_the_address() {
        assert_eq!(bus_number("0000:01:00.0"), Some(1));
        assert_eq!(bus_number("0000:0a:00.0"), Some(10));
        assert_eq!(bus_number(""), None);
    }

    #[test]
    fn each_structure_says_its_size_and_version() {
        assert_eq!(version::<Voltage>(1), 0x1_004c);
        assert_eq!(version::<Temperatures>(2), 0x2_00a8);
    }
}
