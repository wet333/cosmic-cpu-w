//! Un equipo de mentira para los tests, con las placas de video que cada uno necesita.

use std::fs;
use std::path::{Path, PathBuf};

/// Se borra solo al terminar el test.
pub struct TestRoot(PathBuf);

impl TestRoot {
    /// `test` tiene que ser distinto en cada test, porque corren a la vez.
    pub fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("cpuw-gpu-{}-{test}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Agrega una placa: `files` son los nombres y los textos de sus archivos en `/sys`.
    pub fn add_card(&self, address: &str, files: &[(&str, &str)]) {
        let card = self.0.join("sys/bus/pci/devices").join(address);
        fs::create_dir_all(card.join("power")).unwrap();
        fs::write(card.join("class"), "0x030000").unwrap();
        for (name, text) in files {
            fs::write(card.join(name), text).unwrap();
        }
    }
}

impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
