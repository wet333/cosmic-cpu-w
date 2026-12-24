//! Las preferencias. Las guarda cosmic-config, un archivo por cada una, en
//! `~/.config/cosmic/io.github.wet333.CpuW/v1/`.

use crate::format::Units;
// El derive escribe rutas que empiezan con `cosmic_config::`: el módulo tiene que estar a mano.
use cosmic::cosmic_config::{self, CosmicConfigEntry, cosmic_config_derive::CosmicConfigEntry};
use cosmic::theme::{self, Theme};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CosmicConfigEntry)]
#[version = 1]
pub struct Config {
    /// Cada cuánto se mide, en milisegundos.
    pub interval_ms: u64,
    pub fahrenheit: bool,
    pub language: Language,
    pub theme: AppTheme,
    /// Los sensores de NVIDIA que no son oficiales (ver `cpuw_gpu::Options`).
    pub unofficial_sensors: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            interval_ms: 1000,
            fahrenheit: false,
            language: Language::System,
            theme: AppTheme::System,
            unofficial_sensors: true,
        }
    }
}

impl Config {
    /// Lo que se puede elegir para `interval_ms`.
    pub const INTERVALS: [u64; 4] = [500, 1000, 2000, 5000];

    /// Lo guardado. Lo que falta o no se entiende queda en su valor de fábrica.
    pub fn load(app_id: &str) -> (Option<cosmic_config::Config>, Self) {
        let handler = match cosmic_config::Config::new(app_id, Self::VERSION) {
            Ok(handler) => handler,
            Err(e) => {
                tracing::warn!("no se pueden guardar las preferencias: {e}");
                return (None, Self::default());
            }
        };
        let config = Self::get_entry(&handler).unwrap_or_else(|(errors, config)| {
            // La primera vez no hay nada guardado, y eso no es un error.
            for e in errors.iter().filter(|e| e.is_err()) {
                tracing::warn!("una preferencia no se entiende: {e}");
            }
            config
        });
        (Some(handler), config)
    }

    /// Nunca menos de medio segundo: el archivo se puede editar a mano, y un 0 mediría sin parar.
    pub fn interval(&self) -> Duration {
        Duration::from_millis(self.interval_ms.max(Self::INTERVALS[0]))
    }

    pub fn units(&self) -> Units {
        Units {
            fahrenheit: self.fahrenheit,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    System,
    English,
    Spanish,
}

impl Language {
    pub const ALL: [Self; 3] = [Self::System, Self::English, Self::Spanish];

    /// `None` es el del sistema.
    pub fn code(self) -> Option<&'static str> {
        match self {
            Self::System => None,
            Self::English => Some("en"),
            Self::Spanish => Some("es"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppTheme {
    #[default]
    System,
    Dark,
    Light,
}

impl AppTheme {
    pub const ALL: [Self; 3] = [Self::System, Self::Dark, Self::Light];

    pub fn theme(self) -> Theme {
        // Como `custom`, un cambio del tema del sistema no pisa lo elegido acá, y libcosmic igual se
        // entera del cambio para cuando se vuelva a elegir «como el sistema».
        let fixed = |theme: Theme| Theme::custom(Arc::new(theme.cosmic().clone()));
        match self {
            Self::System => theme::system_preference(),
            Self::Dark => fixed(theme::system_dark()),
            Self::Light => fixed(theme::system_light()),
        }
    }
}
