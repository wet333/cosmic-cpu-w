//! Los paneles que se abren a la derecha: «Preferencias» y «Acerca de».

use crate::app::{App, Message};
use crate::config::{AppTheme, Config, Language};
use crate::fl;
use crate::format::decimal;
use cosmic::widget::about::About;
use cosmic::widget::settings::{self, item};
use cosmic::{Element, widget};

const ICON: &[u8] =
    include_bytes!("../../../packaging/icons/hicolor/scalable/apps/io.github.wet333.CpuW.svg");

/// Las opciones de cada desplegable, en el mismo orden que las listas de [`Config`].
///
/// Se guardan armadas porque el desplegable las toma prestadas.
pub struct Choices {
    intervals: Vec<String>,
    languages: Vec<String>,
    themes: Vec<String>,
}

impl Choices {
    /// En el idioma elegido.
    pub fn new() -> Self {
        let seconds = |ms: u64| {
            let digits = usize::from(!ms.is_multiple_of(1000));
            format!("{} s", decimal(ms as f64 / 1000.0, digits))
        };
        Self {
            intervals: Config::INTERVALS.map(seconds).to_vec(),
            languages: Language::ALL.map(language_name).to_vec(),
            themes: AppTheme::ALL.map(theme_name).to_vec(),
        }
    }
}

/// Cada idioma se escribe en su propio idioma: así lo encuentra quien no entiende el actual.
fn language_name(language: Language) -> String {
    match language {
        Language::System => fl!("same-as-system"),
        Language::English => "English".into(),
        Language::Spanish => "Español".into(),
    }
}

fn theme_name(theme: AppTheme) -> String {
    match theme {
        AppTheme::System => fl!("same-as-system"),
        AppTheme::Dark => fl!("theme-dark"),
        AppTheme::Light => fl!("theme-light"),
    }
}

pub fn about() -> About {
    About::default()
        .name("CPU-W")
        .icon(widget::icon::from_svg_bytes(ICON))
        .version(env!("CARGO_PKG_VERSION"))
        .comments(fl!("about-comments"))
        .license(env!("CARGO_PKG_LICENSE"))
        .license_url("https://spdx.org/licenses/GPL-3.0-only")
        .links([(fl!("about-repository"), env!("CARGO_PKG_REPOSITORY"))])
}

impl App {
    pub fn view_preferences(&self) -> Element<'_, Message> {
        let config = &self.config;
        let interval = Config::INTERVALS
            .iter()
            .position(|ms| *ms == config.interval_ms);
        let language = Language::ALL.iter().position(|l| *l == config.language);
        let theme = AppTheme::ALL.iter().position(|t| *t == config.theme);

        let measuring = settings::section()
            .title(fl!("preferences-measuring"))
            .add(
                item::builder(fl!("preferences-interval")).control(widget::dropdown(
                    &self.choices.intervals,
                    interval,
                    |i| Message::SetInterval(Config::INTERVALS[i]),
                )),
            )
            .add(
                item::builder(fl!("preferences-fahrenheit"))
                    .toggler(config.fahrenheit, Message::SetFahrenheit),
            )
            .add(
                item::builder(fl!("preferences-unofficial"))
                    .description(fl!("preferences-unofficial-detail"))
                    .toggler(config.unofficial_sensors, Message::SetUnofficialSensors),
            );
        let look = settings::section()
            .title(fl!("preferences-look"))
            .add(
                item::builder(fl!("preferences-language")).control(widget::dropdown(
                    &self.choices.languages,
                    language,
                    |i| Message::SetLanguage(Language::ALL[i]),
                )),
            )
            .add(
                item::builder(fl!("preferences-theme")).control(widget::dropdown(
                    &self.choices.themes,
                    theme,
                    |i| Message::SetTheme(AppTheme::ALL[i]),
                )),
            );
        settings::view_column(vec![measuring.into(), look.into()]).into()
    }
}
