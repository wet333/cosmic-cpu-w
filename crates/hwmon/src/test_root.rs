//! Una carpeta temporal para los tests, con los archivos que cada uno necesita.

use std::fs;
use std::path::{Path, PathBuf};

/// Se borra sola al terminar el test.
pub struct TestRoot(PathBuf);

impl TestRoot {
    /// `test` tiene que ser distinto en cada test, porque corren a la vez.
    pub fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("cpuw-hwmon-{}-{test}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Crea un archivo, y las carpetas que hagan falta.
    pub fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Crea un enlace. `target` es relativo a la carpeta del enlace, como en `/sys`.
    pub fn link(&self, path: &str, target: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(target, path).unwrap();
    }
}

impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
