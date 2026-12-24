//! Las ranuras de memoria, de la tabla DMI que udev lee al arrancar.
//!
//! La tabla original solo la puede leer root, pero udev deja una copia que puede leer cualquiera.

use crate::channels::channel_of;
use crate::join::Serial;
use crate::{Memory, Module, Slot, Spd};
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::str::FromStr;

/// Lo que escriben las BIOS y udev cuando no tienen el dato.
const NO_VALUE: [&str; 5] = [
    "",
    "Unknown",
    "Not Specified",
    "<BAD INDEX>",
    "<OUT OF SPEC>",
];

pub(crate) fn read(root: &Path) -> Memory {
    let file = cpuw_sysfs::text(root.join("run/udev/data/+dmi:id"));
    if let Some(memory) = file.and_then(|text| parse(&text)) {
        return memory;
    }
    // Con una carpeta de prueba no hay que mostrar la memoria de esta máquina.
    if root != Path::new("/") {
        return Memory::default();
    }
    udevadm().and_then(|text| parse(&text)).unwrap_or_default()
}

/// Los mismos datos por la vía oficial, por si systemd cambia el formato de su archivo.
fn udevadm() -> Option<String> {
    let output = Command::new("udevadm")
        .args(["info", "--query=property", "--path=/devices/virtual/dmi/id"])
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// `None` si el texto no dice nada de las ranuras.
pub(crate) fn parse(text: &str) -> Option<Memory> {
    let properties = properties(text);
    let count: usize = properties.get("MEMORY_ARRAY_NUM_DEVICES")?.parse().ok()?;
    let max_capacity = properties.get("MEMORY_ARRAY_MAX_CAPACITY");

    let mut slots = Vec::new();
    for index in 0..count {
        let device = Device {
            properties: &properties,
            index,
        };
        slots.push(Slot {
            name: slot_name(&device),
            module: module(&device),
        });
    }
    Some(Memory {
        slots,
        max_capacity: max_capacity.and_then(|bytes| bytes.parse().ok()),
        unlisted: Vec::new(),
    })
}

/// El archivo de udev pone `E:` delante de cada propiedad, y `udevadm` no pone nada.
fn properties(text: &str) -> HashMap<&str, &str> {
    text.lines()
        .map(|line| line.strip_prefix("E:").unwrap_or(line))
        .filter_map(|line| line.split_once('='))
        .collect()
}

/// Una de las ranuras: sus propiedades se llaman `MEMORY_DEVICE_0_SIZE`, `MEMORY_DEVICE_0_TYPE`…
struct Device<'a> {
    properties: &'a HashMap<&'a str, &'a str>,
    index: usize,
}

impl Device<'_> {
    fn text(&self, field: &str) -> Option<&str> {
        let key = format!("MEMORY_DEVICE_{}_{field}", self.index);
        let value = self.properties.get(key.as_str())?.trim();
        (!NO_VALUE.contains(&value)).then_some(value)
    }

    fn owned(&self, field: &str) -> Option<String> {
        self.text(field).map(str::to_string)
    }

    fn number<T: FromStr>(&self, field: &str) -> Option<T> {
        self.text(field)?.parse().ok()
    }
}

/// Muchas placas AMD llaman `DIMM 0` a todas las ranuras, y dicen el canal aparte: `P0 CHANNEL A`.
/// En ese caso van los dos juntos, para no repetir nombres ni perder el canal.
fn slot_name(device: &Device) -> String {
    let name = device.text("LOCATOR");
    let bank = device.text("BANK_LOCATOR");
    match (name, bank) {
        (Some(name), Some(bank)) if channel_of(name).is_none() && channel_of(bank).is_some() => {
            format!("{bank} {name}")
        }
        (Some(name), _) => name.to_string(),
        (None, Some(bank)) => bank.to_string(),
        (None, None) => format!("#{}", device.index + 1),
    }
}

/// `None` si la ranura está vacía: entonces no hay `SIZE`.
fn module(device: &Device) -> Option<Module> {
    let kind = device.owned("TYPE");
    Some(Module {
        size: device.number("SIZE")?,
        speed: speed(device, kind.as_deref()),
        kind,
        form: device.owned("FORM_FACTOR"),
        maker: device.owned("MANUFACTURER"),
        part_number: device.owned("PART_NUMBER"),
        ranks: device.number("RANK"),
        ecc: has_ecc(device),
        spd: Spd::Pending,
        serial: device.text("SERIAL_NUMBER").and_then(Serial::parse),
    })
}

fn speed(device: &Device, kind: Option<&str>) -> Option<u32> {
    let speed: u32 = device.number("CONFIGURED_SPEED_MTS")?;
    // DDR4 no puede andar a menos de 1250 MT/s: esa BIOS informó los MHz, que son la mitad.
    let is_in_mhz = kind == Some("DDR4") && speed < 1250;
    Some(if is_in_mhz { speed * 2 } else { speed })
}

/// Con ECC cada dato lleva bits de más para corregir errores.
fn has_ecc(device: &Device) -> bool {
    let total: Option<u32> = device.number("TOTAL_WIDTH");
    let data: Option<u32> = device.number("DATA_WIDTH");
    matches!((total, data), (Some(total), Some(data)) if total > data)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_SLOTS: &str = "I:872959
E:ID_VENDOR=ASUSTeK COMPUTER INC.
E:MEMORY_ARRAY_MAX_CAPACITY=137438953472
E:MEMORY_DEVICE_0_PRESENT=0
E:MEMORY_DEVICE_0_LOCATOR=DIMM_A1
E:MEMORY_DEVICE_0_BANK_LOCATOR=BANK 0
E:MEMORY_DEVICE_0_TYPE=Unknown
E:MEMORY_DEVICE_1_TOTAL_WIDTH=72
E:MEMORY_DEVICE_1_DATA_WIDTH=64
E:MEMORY_DEVICE_1_SIZE=8589934592
E:MEMORY_DEVICE_1_FORM_FACTOR=DIMM
E:MEMORY_DEVICE_1_LOCATOR=DIMM_A2
E:MEMORY_DEVICE_1_BANK_LOCATOR=BANK 1
E:MEMORY_DEVICE_1_TYPE=DDR4
E:MEMORY_DEVICE_1_MANUFACTURER=Kingston
E:MEMORY_DEVICE_1_PART_NUMBER=Not Specified
E:MEMORY_DEVICE_1_RANK=1
E:MEMORY_DEVICE_1_CONFIGURED_SPEED_MTS=2400
E:MEMORY_ARRAY_NUM_DEVICES=2
V:1";

    #[test]
    fn slots_are_in_the_order_of_the_board() {
        let memory = parse(TWO_SLOTS).unwrap();
        assert_eq!(memory.max_capacity, Some(128 * 1024 * 1024 * 1024));
        assert_eq!(memory.slots.len(), 2);
        assert_eq!(memory.slots[0].name, "DIMM_A1");
        assert_eq!(memory.slots[0].module, None);
        assert_eq!(memory.slots[1].name, "DIMM_A2");
    }

    #[test]
    fn different_kinds_are_not_one_kind() {
        let mut memory = parse(TWO_SLOTS).unwrap();
        let mut other = memory.slots[1].clone();
        other.module.as_mut().unwrap().kind = Some("DDR5".to_string());
        memory.slots.push(other);
        assert_eq!(memory.kind(), None);
    }

    #[test]
    fn memory_is_soldered_only_if_no_slot_is_left() {
        assert!(!Memory::default().is_soldered());
        assert!(!parse(TWO_SLOTS).unwrap().is_soldered());

        let laptop = TWO_SLOTS.replace("FORM_FACTOR=DIMM", "FORM_FACTOR=Row Of Chips");
        let mut laptop = parse(&laptop).unwrap();
        assert!(!laptop.is_soldered(), "queda una ranura vacía");
        laptop.slots.retain(|slot| slot.module.is_some());
        assert!(laptop.is_soldered());
    }

    #[test]
    fn a_failed_read_can_be_tried_again() {
        let mut memory = parse(TWO_SLOTS).unwrap();
        let spd = |memory: &Memory| memory.slots[1].module.as_ref().unwrap().spd.clone();
        memory.slots[1].module.as_mut().unwrap().spd = Spd::Failed;
        memory.forget_failed_reads();
        assert_eq!(spd(&memory), Spd::Pending);
    }

    #[test]
    fn placeholders_are_none() {
        let memory = parse(TWO_SLOTS).unwrap();
        let module = memory.slots[1].module.as_ref().unwrap();
        assert_eq!(module.size, 8 * 1024 * 1024 * 1024);
        assert_eq!(module.kind.as_deref(), Some("DDR4"));
        assert_eq!(module.maker.as_deref(), Some("Kingston"));
        assert_eq!(module.part_number, None);
        assert_eq!((module.ranks, module.speed), (Some(1), Some(2400)));
        assert!(module.ecc);
    }

    #[test]
    fn udevadm_says_the_same_without_the_prefix() {
        let udevadm = TWO_SLOTS.replace("E:", "");
        assert_eq!(parse(&udevadm), parse(TWO_SLOTS));
    }

    #[test]
    fn a_ddr4_speed_in_mhz_is_doubled() {
        let in_mhz = TWO_SLOTS.replace("SPEED_MTS=2400", "SPEED_MTS=1200");
        assert_eq!(parse(&in_mhz).unwrap().speed(), Some(2400));
    }

    #[test]
    fn the_bank_completes_a_name_without_a_channel() {
        let generic = TWO_SLOTS
            .replace("LOCATOR=DIMM_A2", "LOCATOR=DIMM 0")
            .replace("BANK 1", "P0 CHANNEL B");
        assert_eq!(
            parse(&generic).unwrap().slots[1].name,
            "P0 CHANNEL B DIMM 0"
        );
    }

    #[test]
    fn a_text_without_slots_is_useless() {
        assert_eq!(parse("E:ID_VENDOR=QEMU"), None);
        assert_eq!(parse(""), None);
    }
}
