//! La ventana: su estado, sus mensajes y qué hace con cada uno.
//!
//! Al abrir, el hardware se lee en segundo plano (`Hardware`). Con eso ya se puede medir, y llega una
//! medición cada tanto (`Sample`). El chip de cada módulo de RAM es lento y llega un poco después
//! (`Spd`).

use crate::config::{AppTheme, Config, Language};
use crate::hardware::{self, Hardware};
use crate::machine::Machine;
use crate::pages::{self, Page};
use crate::panels::{self, Choices};
use crate::sampler::{self, Plan, Sample};
use crate::{fl, i18n, menu, report};
use cosmic::app::context_drawer::{self, ContextDrawer};
use cosmic::app::{Core, Task};
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::{Subscription, keyboard, window};
use cosmic::widget::about::About;
use cosmic::widget::segmented_button::SingleSelectModel;
use cosmic::widget::{self, Toast, ToastId, Toasts, nav_bar};
use cosmic::{Application, ApplicationExt, Element};
use cpuw_gpu::Gpu;
use cpuw_memory::Memory;
use std::collections::HashSet;
use std::time::Instant;

pub const APP_ID: &str = "io.github.wet333.CpuW";

/// Con menos ancho que esto, los paneles tapan la página en vez de achicarla.
const DOCKED_PANEL_WIDTH: f32 = 1300.0;

pub struct App {
    pub core: Core,
    pub config: Config,
    /// `None` si no se pueden guardar las preferencias.
    config_store: Option<cosmic_config::Config>,

    /// `None` hasta que se termina de leer el hardware.
    pub machine: Option<Machine>,
    pub paused: bool,
    /// Desde cuándo cuentan los mínimos y los máximos.
    pub measuring_since: Instant,

    nav: nav_bar::Model,
    pub cpu_tabs: SingleSelectModel,
    pub slots: SingleSelectModel,
    pub gpus: SingleSelectModel,
    /// Los equipos desplegados en la página «Sensores».
    pub open_groups: HashSet<String>,

    panel: Option<Panel>,
    pub choices: Choices,
    about: About,
    toasts: Toasts<Message>,
}

pub struct Flags {
    pub config_store: Option<cosmic_config::Config>,
    pub config: Config,
    pub page: Page,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Preferences,
    About,
}

#[derive(Clone, Debug)]
pub enum Message {
    // Datos del equipo.
    Hardware(Box<Hardware>),
    ReadSpd,
    Spd(Box<Memory>),
    Sample(Box<Sample>),
    /// Las placas de video otra vez, porque una dormía cuando se leyó el hardware.
    Gpus(Vec<Gpu>),
    TogglePause,
    ResetSensors,

    // Navegación.
    SelectPage(Page),
    SelectCpuTab(widget::segmented_button::Entity),
    SelectSlot(widget::segmented_button::Entity),
    SelectGpu(widget::segmented_button::Entity),
    ToggleGroup(String),
    OpenPanel(Panel),
    ClosePanel,

    // Preferencias.
    SetInterval(u64),
    SetFahrenheit(bool),
    SetUnofficialSensors(bool),
    SetLanguage(Language),
    SetTheme(AppTheme),
    /// El archivo cambió: por esta ventana o por otra.
    ConfigChanged(Config),

    // Informe y portapapeles.
    Copy(String),
    CopyReport,
    SaveReport,
    /// `None` si se canceló.
    ReportSaved(Option<Result<(), String>>),

    // Cosas de la ventana.
    OpenUrl(String),
    CloseToast(ToastId),
    Surface(cosmic::surface::Action<Message>),
}

impl Application for App {
    type Executor = cosmic::executor::Default;
    type Flags = Flags;
    type Message = Message;

    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, flags: Flags) -> (Self, Task<Message>) {
        let mut nav = nav_bar::Model::default();
        for page in Page::ALL {
            let entry = nav.insert().text(page.title()).icon(page.icon()).data(page);
            if page == flags.page {
                entry.activate();
            }
        }
        let mut app = Self {
            core,
            config: flags.config,
            config_store: flags.config_store,
            machine: None,
            paused: false,
            measuring_since: Instant::now(),
            nav,
            cpu_tabs: pages::cpu::tabs(),
            slots: SingleSelectModel::default(),
            gpus: SingleSelectModel::default(),
            open_groups: HashSet::new(),
            panel: None,
            choices: Choices::new(),
            about: panels::about(),
            toasts: Toasts::new(Message::CloseToast),
        };
        app.set_header_title("CPU-W".into());
        let title = match app.core.main_window_id() {
            Some(id) => app.set_window_title("CPU-W".into(), id),
            None => Task::none(),
        };
        let read = in_background(|| {
            let hardware = Hardware::read(&hardware::root());
            Message::Hardware(Box::new(hardware))
        });
        (app, Task::batch([title, read]))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Hardware(hardware) => {
                self.slots = pages::memory::tabs(&hardware.memory);
                self.gpus = pages::graphics::tabs(&hardware.gpus);
                self.machine = Some(Machine::new(*hardware));
                self.measuring_since = Instant::now();
                return self.read_spd();
            }
            Message::ReadSpd => return self.read_spd(),
            Message::Spd(memory) => {
                // Pueden aparecer módulos que la BIOS no informaba, cada uno con su pestaña.
                replace_tabs(&mut self.slots, pages::memory::tabs(&memory));
                if let Some(machine) = &mut self.machine {
                    machine.hardware.memory = *memory;
                }
            }
            Message::Sample(sample) => {
                if let Some(machine) = &mut self.machine {
                    machine.take(*sample);
                    if machine.a_gpu_woke_up() {
                        return in_background(|| Message::Gpus(cpuw_gpu::read(&hardware::root())));
                    }
                }
            }
            Message::Gpus(gpus) => {
                // Despierta dice su nombre completo: la pestaña también cambia.
                replace_tabs(&mut self.gpus, pages::graphics::tabs(&gpus));
                if let Some(machine) = &mut self.machine {
                    machine.hardware.gpus = gpus;
                }
            }
            Message::TogglePause => self.paused = !self.paused,
            Message::ResetSensors => {
                if let Some(machine) = &mut self.machine {
                    machine.reset_sensors();
                }
                self.measuring_since = Instant::now();
            }

            Message::SelectPage(page) => {
                self.close_narrow_nav();
                let entry = self.nav.iter().find(|id| self.nav.data(*id) == Some(&page));
                if let Some(id) = entry {
                    self.nav.activate(id);
                }
            }
            Message::SelectCpuTab(id) => self.cpu_tabs.activate(id),
            Message::SelectSlot(id) => self.slots.activate(id),
            Message::SelectGpu(id) => self.gpus.activate(id),
            Message::ToggleGroup(device) => {
                if !self.open_groups.remove(&device) {
                    self.open_groups.insert(device);
                }
            }
            Message::OpenPanel(panel) => {
                self.close_narrow_nav();
                self.panel = Some(panel);
                self.core.set_show_context(true);
            }
            Message::ClosePanel => {
                self.panel = None;
                self.core.set_show_context(false);
            }

            Message::SetInterval(ms) => return self.change(|config| config.interval_ms = ms),
            Message::SetFahrenheit(on) => return self.change(|config| config.fahrenheit = on),
            Message::SetUnofficialSensors(on) => {
                return self.change(|config| config.unofficial_sensors = on);
            }
            Message::SetLanguage(language) => {
                return self.change(|config| config.language = language);
            }
            Message::SetTheme(theme) => return self.change(|config| config.theme = theme),
            Message::ConfigChanged(config) => return self.apply(config),

            Message::Copy(text) => return self.copy(text),
            Message::CopyReport => {
                if let Some(report) = self.report() {
                    return self.copy(report);
                }
            }
            Message::SaveReport => {
                if let Some(report) = self.report() {
                    return cosmic::task::future(save_report(report));
                }
            }
            Message::ReportSaved(None) => {}
            Message::ReportSaved(Some(Ok(()))) => return self.toast(fl!("report-saved")),
            Message::ReportSaved(Some(Err(error))) => {
                return self.toast(fl!("report-not-saved", error = error));
            }

            Message::OpenUrl(url) => {
                if let Err(e) = std::process::Command::new("xdg-open").arg(&url).spawn() {
                    tracing::warn!("no se pudo abrir {url}: {e}");
                }
            }
            Message::CloseToast(id) => self.toasts.remove(id),
            // En Wayland los menús son superficies aparte, que maneja libcosmic.
            Message::Surface(action) => {
                return cosmic::task::message(cosmic::Action::Surface(action));
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        widget::toaster(&self.toasts, self.view_page())
    }

    fn nav_model(&self) -> Option<&nav_bar::Model> {
        Some(&self.nav)
    }

    fn on_nav_select(&mut self, id: nav_bar::Id) -> Task<Message> {
        self.nav.activate(id);
        Task::none()
    }

    fn header_start(&self) -> Vec<Element<'_, Message>> {
        vec![self.view_menu()]
    }

    fn header_end(&self) -> Vec<Element<'_, Message>> {
        let (icon, label) = if self.paused {
            ("media-playback-start-symbolic", fl!("menu-resume"))
        } else {
            ("media-playback-pause-symbolic", fl!("menu-pause"))
        };
        let button =
            widget::button::icon(widget::icon::from_name(icon)).on_press(Message::TogglePause);
        let tooltip = widget::text::body(label);
        vec![widget::tooltip(button, tooltip, widget::tooltip::Position::Bottom).into()]
    }

    fn context_drawer(&self) -> Option<ContextDrawer<'_, Message>> {
        // Cuando el panel no tapa la página, libcosmic lo dibuja siempre que sea `Some`: por eso lo
        // decide `self.panel` y no `show_context`.
        Some(match self.panel? {
            Panel::Preferences => {
                context_drawer::context_drawer(self.view_preferences(), Message::ClosePanel)
                    .title(fl!("preferences"))
            }
            Panel::About => context_drawer::about(
                &self.about,
                |url| Message::OpenUrl(url.to_string()),
                Message::ClosePanel,
            )
            .title(fl!("about")),
        })
    }

    fn on_escape(&mut self) -> Task<Message> {
        self.update(Message::ClosePanel)
    }

    fn on_window_resize(&mut self, id: window::Id, width: f32, _height: f32) {
        if self.core.main_window_is(id) {
            self.core.window.context_is_overlay = width < DOCKED_PANEL_WIDTH;
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![
            keyboard::listen().filter_map(menu::on_key),
            self.core
                .watch_config::<Config>(APP_ID)
                .map(|update| Message::ConfigChanged(update.config)),
        ];
        if let Some(plan) = self.plan() {
            let samples = sampler::subscription(plan);
            subscriptions.push(samples.map(|sample| Message::Sample(Box::new(sample))));
        }
        Subscription::batch(subscriptions)
    }
}

impl App {
    /// La página elegida.
    pub fn page(&self) -> Page {
        self.nav.active_data().copied().unwrap_or_default()
    }

    /// Qué hay que medir ahora. `None` si está en pausa: el hilo que mide termina.
    fn plan(&self) -> Option<Plan> {
        let machine = self.machine.as_ref().filter(|_| !self.paused)?;
        // Las placas de video secundarias se miden solo si se están viendo: así pueden dormir.
        let shows_all_gpus = matches!(self.page(), Page::Graphics | Page::Sensors);
        Some(Plan {
            root: hardware::root(),
            interval: self.config.interval(),
            secondary_gpus: machine.hardware.gpus.len() > 1 && shows_all_gpus,
            unofficial_sensors: self.config.unofficial_sensors,
        })
    }

    /// En una ventana angosta la lista de páginas tapa todo: se cierra para ver lo que se eligió.
    fn close_narrow_nav(&mut self) {
        if self.core.is_condensed() && self.core.nav_bar_active() {
            self.core.nav_bar_toggle_condensed();
        }
    }

    /// Lee el chip de cada módulo de RAM. Mientras tanto, los que habían fallado dicen que se están
    /// leyendo.
    fn read_spd(&mut self) -> Task<Message> {
        let Some(machine) = &mut self.machine else {
            return Task::none();
        };
        machine.hardware.memory.forget_failed_reads();
        let mut memory = machine.hardware.memory.clone();
        in_background(move || {
            memory.read_spd(&hardware::root());
            Message::Spd(Box::new(memory))
        })
    }

    /// Cambia una preferencia: la guarda y la aplica.
    fn change(&mut self, change: impl FnOnce(&mut Config)) -> Task<Message> {
        let mut config = self.config.clone();
        change(&mut config);
        if let Some(store) = &self.config_store
            && let Err(e) = config.write_entry(store)
        {
            tracing::warn!("no se guardaron las preferencias: {e}");
        }
        self.apply(config)
    }

    fn apply(&mut self, config: Config) -> Task<Message> {
        let old = std::mem::replace(&mut self.config, config);
        if old.language != self.config.language {
            i18n::select(self.config.language.code());
            self.translate();
        }
        if old.theme != self.config.theme {
            return cosmic::command::set_theme(self.config.theme.theme());
        }
        Task::none()
    }

    /// Vuelve a armar los textos que se guardan. Los demás se arman cada vez que se dibuja la ventana.
    fn translate(&mut self) {
        for id in self.nav.iter().collect::<Vec<_>>() {
            if let Some(page) = self.nav.data::<Page>(id).copied() {
                self.nav.text_set(id, page.title());
            }
        }
        replace_tabs(&mut self.cpu_tabs, pages::cpu::tabs());
        self.choices = Choices::new();
        self.about = panels::about();
        if let Some(machine) = &mut self.machine {
            machine.translate();
        }
    }

    fn report(&self) -> Option<String> {
        let machine = self.machine.as_ref()?;
        Some(report::text(machine, self.config.units()))
    }

    fn copy(&mut self, text: String) -> Task<Message> {
        let copy = cosmic::iced::clipboard::write(text);
        Task::batch([copy, self.toast(fl!("copied"))])
    }

    fn toast(&mut self, text: String) -> Task<Message> {
        self.toasts.push(Toast::new(text)).map(cosmic::Action::App)
    }
}

/// Cambia las pestañas sin mover la elegida.
fn replace_tabs(tabs: &mut SingleSelectModel, new: SingleSelectModel) {
    let chosen = tabs.position(tabs.active());
    *tabs = new;
    if let Some(position) = chosen {
        tabs.activate_position(position);
    }
}

/// Hace un trabajo lento en otro hilo, sin congelar la ventana, y manda el mensaje que devuelve.
fn in_background(work: impl FnOnce() -> Message + Send + 'static) -> Task<Message> {
    cosmic::Task::future(tokio::task::spawn_blocking(work)).then(|result| match result {
        Ok(message) => cosmic::task::message(message),
        Err(e) => {
            tracing::error!("falló un trabajo en segundo plano: {e}");
            Task::none()
        }
    })
}

/// Pregunta dónde guardar el informe y lo escribe.
async fn save_report(report: String) -> Message {
    use cosmic::dialog::file_chooser::{self, FileFilter};
    let dialog = file_chooser::save::Dialog::new()
        .title(fl!("menu-save-report"))
        .file_name("cpu-w.txt".into())
        .filter(FileFilter::new(&fl!("report-file-type")).glob("*.txt"));
    let url = match dialog.save_file().await {
        Ok(response) => response.url().cloned(),
        Err(file_chooser::Error::Cancelled) => None,
        Err(e) => return Message::ReportSaved(Some(Err(e.to_string()))),
    };
    let result = url.map(|url| match url.to_file_path() {
        Ok(path) => std::fs::write(path, report).map_err(|e| e.to_string()),
        Err(()) => Err(fl!("report-not-local")),
    });
    Message::ReportSaved(result)
}
