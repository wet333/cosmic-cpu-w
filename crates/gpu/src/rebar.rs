//! Resizable BAR: si el procesador puede ver toda la memoria de la placa de una vez, o de a 256 MB.

use cpuw_pci::Device;

const MIB: u64 = 1024 * 1024;

/// En bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResizableBar {
    /// Lo que el procesador ve de una vez.
    pub current: u64,
    /// Lo máximo que admite la placa.
    pub largest: u64,
}

impl ResizableBar {
    pub fn is_on(self) -> bool {
        self.current >= self.largest
    }
}

/// `None` si la placa no admite cambiar el tamaño, o si está dormida: preguntarle cuáles admite la
/// despierta.
pub(crate) fn read(device: &Device) -> Option<ResizableBar> {
    if !device.is_awake() {
        return None;
    }
    let bar = memory_bar(device.vendor)?;
    let resource = cpuw_sysfs::text(device.path.join("resource"))?;
    // El kernel solo crea este archivo si la placa admite cambiar el tamaño.
    let sizes = cpuw_sysfs::hex(device.path.join(format!("resource{bar}_resize")))?;
    Some(ResizableBar {
        current: size(&resource, bar)?,
        largest: largest(sizes)?,
    })
}

/// Una placa le muestra al procesador varias zonas (BAR), numeradas. Cada marca pone su memoria en una
/// distinta.
fn memory_bar(vendor: u16) -> Option<usize> {
    match vendor {
        0x10de => Some(1), // NVIDIA
        0x1002 => Some(0), // AMD
        _ => None,
    }
}

/// El tamaño de una zona. `resource` tiene un renglón por cada una: dónde empieza, dónde termina y sus
/// opciones, en hexadecimal.
fn size(resource: &str, bar: usize) -> Option<u64> {
    let mut columns = resource.lines().nth(bar)?.split_whitespace();
    let start = address(columns.next()?)?;
    let end = address(columns.next()?)?;
    // Una zona sin usar está toda en cero.
    if end <= start {
        return None;
    }
    (end - start).checked_add(1)
}

fn address(text: &str) -> Option<u64> {
    u64::from_str_radix(text.trim_start_matches("0x"), 16).ok()
}

/// El mayor de los tamaños admitidos. Cada bit es un tamaño: el bit 0 es 1 MiB, el 1 es 2 MiB, el 2 es
/// 4 MiB…
fn largest(sizes: u32) -> Option<u64> {
    let highest_bit = sizes.checked_ilog2()?;
    Some(MIB << highest_bit)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * MIB;

    /// Las primeras zonas de una RTX 3090.
    const RESOURCE: &str = "\
0x00000000fb000000 0x00000000fbffffff 0x0000000000040200
0x00000000d0000000 0x00000000dfffffff 0x000000000014220c
0x0000000000000000 0x0000000000000000 0x0000000000000000
";

    #[test]
    fn each_line_is_one_bar() {
        assert_eq!(size(RESOURCE, 0), Some(16 * MIB));
        assert_eq!(size(RESOURCE, 1), Some(256 * MIB));
    }

    #[test]
    fn an_unused_or_missing_bar_has_no_size() {
        assert_eq!(size(RESOURCE, 2), None);
        assert_eq!(size(RESOURCE, 9), None);
        assert_eq!(size("0x0 0xffffffffffffffff 0x0", 0), None);
    }

    #[test]
    fn the_highest_bit_is_the_largest_size() {
        assert_eq!(largest(0xffc0), Some(32 * GIB));
        assert_eq!(largest(0b1), Some(MIB));
        assert_eq!(largest(0), None);
    }

    #[test]
    fn it_is_on_when_the_whole_size_is_in_use() {
        let bar = |current| ResizableBar {
            current,
            largest: 32 * GIB,
        };
        assert!(bar(32 * GIB).is_on());
        assert!(!bar(256 * MIB).is_on());
    }
}
