//! El informe en texto: lo mismo que muestran las páginas, para guardar o mandar a alguien.
//!
//! No lleva números de serie, ni el nombre del equipo o del usuario.

use crate::format::Units;
use crate::machine::Machine;
use crate::pages::Page;
use crate::sheet::Section;
use crate::{advice, fl};
use std::fmt::Write;

/// El ancho de la columna de los nombres.
const LABEL: usize = 34;
/// El ancho de cada columna de la tabla de sensores.
const VALUE: usize = 12;

pub fn text(machine: &Machine, units: Units) -> String {
    let mut out = format!("CPU-W {}\n", env!("CARGO_PKG_VERSION"));
    for page in Page::ALL {
        for section in page.sections(machine, units) {
            write_section(&mut out, &section);
        }
    }
    write_advice(&mut out, machine);
    write_sensors(&mut out, machine, units);
    out
}

/// Escribir en un `String` no puede fallar: por eso los resultados se descartan.
fn write_title(out: &mut String, title: &str) {
    let _ = writeln!(out, "\n{title}\n{}", "-".repeat(title.chars().count()));
}

fn write_section(out: &mut String, section: &Section) {
    write_title(out, &section.title);
    for row in &section.rows {
        let _ = writeln!(out, "{:LABEL$}{}", row.label, row.value);
    }
    if let Some(note) = &section.note {
        let _ = writeln!(out, "({note})");
    }
}

fn write_advice(out: &mut String, machine: &Machine) {
    let list = advice::all(&machine.hardware);
    if list.is_empty() {
        return;
    }
    write_title(out, &fl!("advice-title"));
    for advice in list {
        let _ = writeln!(out, "* {}. {}", advice.title, advice.detail);
    }
}

fn write_sensors(out: &mut String, machine: &Machine, units: Units) {
    write_title(out, &fl!("page-sensors"));
    let columns = [
        fl!("column-value"),
        fl!("column-min"),
        fl!("column-max"),
        fl!("column-average"),
    ];
    write_line(out, "", &columns);
    for group in &machine.groups {
        let tracks = group
            .all()
            .filter_map(|sensor| Some((&sensor.label, machine.track(&sensor.id)?)));
        // Un equipo del que no se pudo leer nada no deja un título suelto.
        for (index, (label, track)) in tracks.enumerate() {
            if index == 0 {
                let _ = writeln!(out, "{}", group.title);
            }
            write_line(out, &format!("  {label}"), &units.columns(track));
        }
    }
}

fn write_line(out: &mut String, label: &str, values: &[String; 4]) {
    let _ = write!(out, "{label:LABEL$}");
    for value in values {
        let _ = write!(out, "{value:>VALUE$}");
    }
    out.push('\n');
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardware::Hardware;
    use crate::i18n::test_language;
    use crate::sampler::{Plan, Sampler};
    use std::path::Path;
    use std::time::Duration;

    fn report(root: &Path) -> String {
        let mut hardware = Hardware::read(root);
        hardware.memory.read_spd(root);
        let mut machine = Machine::new(hardware);
        let plan = Plan {
            root: root.to_path_buf(),
            interval: Duration::from_secs(1),
            secondary_gpus: true,
            unofficial_sensors: false,
        };
        machine.take(Sampler::start(&plan).sample());
        text(&machine, Units::default())
    }

    #[test]
    fn describes_the_example_machine() {
        let _language = test_language("es");
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/ryzen-5600g");
        let report = report(Path::new(root));
        for expected in [
            "AMD Ryzen 5 5600G",
            "Cezanne",
            "TUF GAMING X570-PLUS (WI-FI)",
            "24 GB",
            "KF3200C16D4/8GX",
            "GA102",
            "XMP",
        ] {
            assert!(
                report.contains(expected),
                "falta «{expected}» en:\n{report}"
            );
        }
    }

    /// Un contenedor, una máquina virtual o un kernel raro: no hay datos, pero la app abre igual.
    #[test]
    fn an_empty_machine_does_not_fail() {
        let _language = test_language("en");
        assert!(report(Path::new("/no/existe")).contains("Unknown"));
    }
}
