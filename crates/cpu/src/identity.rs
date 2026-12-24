//! El nombre, la familia y las instrucciones, de `/proc/cpuinfo`.

use crate::Signature;
use std::path::Path;

/// Lo que dice el primer bloque de `/proc/cpuinfo`. Hay un bloque por hilo, casi iguales.
#[derive(Debug, Default)]
pub struct Identity {
    /// `None` si no es AMD ni Intel: las tablas de este crate no conocen otros.
    pub vendor: Option<Vendor>,
    pub specification: String,
    pub signature: Signature,
    pub microcode: Option<String>,
    /// Los nombres del kernel, separados por espacios: `fpu vme sse sse2…`.
    pub flags: String,
    /// Solo sirve para calcular el reloj base (ver `clocks.rs`).
    pub bogomips: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vendor {
    Amd,
    Intel,
}

pub fn read(root: &Path) -> Identity {
    let cpuinfo = cpuw_sysfs::text(root.join("proc/cpuinfo")).unwrap_or_default();
    parse(&cpuinfo)
}

fn parse(cpuinfo: &str) -> Identity {
    let text = |key| field(cpuinfo, key).unwrap_or_default().to_string();
    let number = |key| field(cpuinfo, key).and_then(|value| value.parse().ok());
    Identity {
        vendor: field(cpuinfo, "vendor_id").and_then(vendor),
        specification: text("model name"),
        signature: Signature {
            family: number("cpu family").unwrap_or_default(),
            model: number("model").unwrap_or_default(),
            stepping: number("stepping").unwrap_or_default(),
        },
        microcode: field(cpuinfo, "microcode").map(str::to_string),
        flags: text("flags"),
        bogomips: field(cpuinfo, "bogomips").and_then(|value| value.parse().ok()),
    }
}

/// El primer valor con ese nombre, o sea el del primer bloque.
fn field<'a>(cpuinfo: &'a str, key: &str) -> Option<&'a str> {
    cpuinfo.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        (name.trim() == key).then(|| value.trim())
    })
}

fn vendor(id: &str) -> Option<Vendor> {
    match id {
        "AuthenticAMD" => Some(Vendor::Amd),
        "GenuineIntel" => Some(Vendor::Intel),
        _ => None,
    }
}

/// El nombre corto: sin marcas registradas, cantidad de núcleos ni gráficos integrados.
pub fn short_name(specification: &str) -> String {
    let clean = specification
        .replace("(R)", "")
        .replace("(TM)", "")
        .replace("(tm)", "");
    // `13th Gen Intel Core i7-13700K`: la generación ya está en el número.
    let clean = match clean.split_once(" Gen ") {
        Some((_, rest)) => rest,
        None => &clean,
    };
    let mut words = Vec::new();
    for word in clean.split_whitespace() {
        // Lo que sigue son los gráficos, la frecuencia o `6-Core Processor` (`32-Cores` en algunos).
        // Los Opteron viejos empiezan con `Quad-Core`: ahí no se corta, o no quedaría nada.
        let is_extra = matches!(word, "with" | "w/" | "@") || word.contains("-Core");
        if is_extra && !words.is_empty() {
            break;
        }
        // En los Xeon viejos está en el medio: `Intel Xeon CPU E5-2680 v3`.
        if word != "CPU" {
            words.push(word);
        }
    }
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_BLOCKS: &str = "\
processor\t: 0
vendor_id\t: AuthenticAMD
cpu family\t: 25
model\t\t: 80
model name\t: AMD Ryzen 5 5600G with Radeon Graphics
stepping\t: 0
microcode\t: 0xa500012
flags\t\t: fpu sse sse2
bogomips\t: 7785.58

processor\t: 1
vendor_id\t: AuthenticAMD
model name\t: another name
";

    #[test]
    fn only_the_first_block_counts() {
        let identity = parse(TWO_BLOCKS);
        assert_eq!(identity.vendor, Some(Vendor::Amd));
        assert_eq!(
            identity.specification,
            "AMD Ryzen 5 5600G with Radeon Graphics"
        );
        assert_eq!(
            identity.signature,
            Signature {
                family: 25,
                model: 80,
                stepping: 0
            }
        );
        assert_eq!(identity.microcode.as_deref(), Some("0xa500012"));
        assert_eq!(identity.flags, "fpu sse sse2");
        assert_eq!(identity.bogomips, Some(7785.58));
    }

    #[test]
    fn empty_text_gives_an_empty_identity() {
        let identity = parse("");
        assert_eq!(identity.vendor, None);
        assert_eq!(identity.specification, "");
        assert_eq!(identity.microcode, None);
    }

    #[test]
    fn amd_names_lose_graphics_and_core_count() {
        let names = [
            (
                "AMD Ryzen 5 5600G with Radeon Graphics",
                "AMD Ryzen 5 5600G",
            ),
            (
                "AMD Ryzen 7 7840HS w/ Radeon 780M Graphics",
                "AMD Ryzen 7 7840HS",
            ),
            ("AMD Ryzen 9 5900X 12-Core Processor", "AMD Ryzen 9 5900X"),
            ("AMD Ryzen 7 1700 Eight-Core Processor", "AMD Ryzen 7 1700"),
            ("AMD FX(tm)-8350 Eight-Core Processor", "AMD FX-8350"),
            (
                "AMD Ryzen Threadripper PRO 5975WX 32-Cores",
                "AMD Ryzen Threadripper PRO 5975WX",
            ),
            (
                "Quad-Core AMD Opteron(tm) Processor 2352",
                "Quad-Core AMD Opteron Processor 2352",
            ),
        ];
        for (specification, name) in names {
            assert_eq!(short_name(specification), name);
        }
    }

    #[test]
    fn intel_names_lose_marks_generation_and_clock() {
        let names = [
            (
                "Intel(R) Core(TM) i7-9750H CPU @ 2.60GHz",
                "Intel Core i7-9750H",
            ),
            (
                "13th Gen Intel(R) Core(TM) i7-13700K",
                "Intel Core i7-13700K",
            ),
            ("Intel(R) Core(TM) Ultra 7 155H", "Intel Core Ultra 7 155H"),
            (
                "Intel(R) Xeon(R) CPU E5-2680 v3 @ 2.50GHz",
                "Intel Xeon E5-2680 v3",
            ),
        ];
        for (specification, name) in names {
            assert_eq!(short_name(specification), name);
        }
    }
}
