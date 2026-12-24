//! Lee archivos chicos de texto, como los de `/sys` y `/proc`.
//!
//! Lo usan casi todos los crates de hardware. No sabe qué significa lo que lee: solo abre, recorta los
//! espacios y convierte. Lo que falta o no se puede leer es `None`, nunca un error: en
//! `/sys` es normal que un archivo no exista en otra máquina.

use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// El texto de un archivo, sin espacios alrededor. `None` si no se puede leer o está vacío.
pub fn text(path: impl AsRef<Path>) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_matches(|c: char| c.is_whitespace() || c == '\0');
    (!text.is_empty()).then(|| text.to_string())
}

/// Un archivo que tiene un solo número en decimal.
pub fn number<T: FromStr>(path: impl AsRef<Path>) -> Option<T> {
    text(path)?.parse().ok()
}

/// Un archivo que tiene un solo número en hexadecimal, con o sin `0x`.
pub fn hex(path: impl AsRef<Path>) -> Option<u32> {
    let text = text(path)?;
    u32::from_str_radix(text.trim_start_matches("0x"), 16).ok()
}

/// Lo que hay dentro de una carpeta, ordenado por nombre. Vacío si la carpeta no existe.
pub fn entries(dir: impl AsRef<Path>) -> Vec<PathBuf> {
    let Ok(read) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = read.flatten().map(|entry| entry.path()).collect();
    // `cpu2` va antes que `cpu10`: primero el largo y después el texto.
    paths.sort_by_key(|path| (path.as_os_str().len(), path.clone()));
    paths
}

/// El nombre de un archivo o carpeta, como texto.
pub fn name(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or("")
}

/// Una lista de CPUs como las escribe el kernel: `0-3,8` es `[0, 1, 2, 3, 8]`.
pub fn parse_list(text: &str) -> Vec<usize> {
    text.trim()
        .split(',')
        .filter_map(|part| {
            let (first, last) = part.split_once('-').unwrap_or((part, part));
            Some(first.trim().parse().ok()?..=last.trim().parse().ok()?)
        })
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_mixes_ranges_and_single_numbers() {
        assert_eq!(parse_list("0-3,8\n"), [0, 1, 2, 3, 8]);
        assert_eq!(parse_list("5"), [5]);
        assert!(parse_list("").is_empty());
    }

    #[test]
    fn missing_files_are_none() {
        assert_eq!(text("/no/existe"), None);
        assert_eq!(number::<u32>("/no/existe"), None);
        assert!(entries("/no/existe").is_empty());
    }

    #[test]
    fn entries_are_in_natural_order() {
        let dir = std::env::temp_dir().join(format!("cpuw-sysfs-{}", std::process::id()));
        for name in ["cpu10", "cpu2", "cpu1"] {
            fs::create_dir_all(dir.join(name)).unwrap();
        }
        let names: Vec<_> = entries(&dir).iter().map(|p| name(p).to_string()).collect();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(names, ["cpu1", "cpu2", "cpu10"]);
    }
}
