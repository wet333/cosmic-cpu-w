//! Los textos en varios idiomas, con Fluent. Están en `i18n/<idioma>/cpuw.ftl`.
//!
//! `fl!("clave")` devuelve el texto en el idioma elegido. Si la clave no existe en inglés, no compila.

use i18n_embed::fluent::{FluentLanguageLoader, fluent_language_loader};
use i18n_embed::unic_langid::LanguageIdentifier;
use i18n_embed::{DesktopLanguageRequester, LanguageLoader};
use rust_embed::RustEmbed;
use std::sync::LazyLock;

#[derive(RustEmbed)]
#[folder = "i18n/"]
struct Texts;

pub static LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    let loader: FluentLanguageLoader = fluent_language_loader!();
    if let Err(e) = loader.load_fallback_language(&Texts) {
        tracing::error!("no se pudieron cargar los textos en inglés: {e}");
    }
    loader.set_use_isolating(false);
    loader
});

#[macro_export]
macro_rules! fl {
    ($id:literal) => {
        i18n_embed_fl::fl!($crate::i18n::LOADER, $id)
    };
    ($id:literal, $($args:tt)*) => {
        i18n_embed_fl::fl!($crate::i18n::LOADER, $id, $($args)*)
    };
}

/// Elige el idioma: `es`, `en`, o `None` para usar el del sistema.
pub fn select(code: Option<&str>) {
    let languages: Vec<LanguageIdentifier> = match code {
        Some(code) => code.parse().into_iter().collect(),
        None => DesktopLanguageRequester::requested_languages(),
    };
    if let Err(e) = i18n_embed::select(&*LOADER, &Texts, &languages) {
        tracing::warn!("no se pudo cargar el idioma {languages:?}: {e}");
    }
    // Sin esto Fluent rodea cada dato con marcas invisibles, que molestan al copiar el informe. Cargar
    // un idioma las vuelve a activar.
    LOADER.set_use_isolating(false);
}

/// Si en el idioma elegido se escribe `1,35` y no `1.35`.
pub fn uses_decimal_comma() -> bool {
    LOADER.current_language().language.as_str() == "es"
}

/// El idioma es uno solo para todo el programa: los tests que lo cambian se turnan con esto.
#[cfg(test)]
pub fn test_language(code: &str) -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let guard = TURN.lock().unwrap_or_else(|e| e.into_inner());
    select(Some(code));
    guard
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn keys(language: &str) -> BTreeSet<String> {
        let file = Texts::get(&format!("{language}/cpuw.ftl")).unwrap();
        let text = String::from_utf8(file.data.to_vec()).unwrap();
        text.lines()
            .filter(|line| line.starts_with(|c: char| c.is_ascii_lowercase()))
            .filter_map(|line| Some(line.split_once('=')?.0.trim().to_string()))
            .collect()
    }

    #[test]
    fn spanish_has_every_text() {
        assert_eq!(keys("en"), keys("es"));
    }
}
