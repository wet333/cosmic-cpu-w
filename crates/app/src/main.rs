//! CPU-W: qué hay adentro del equipo y cómo está trabajando.
//!
//! De los datos a la pantalla, en orden:
//! - `hardware`: lo que no cambia (qué piezas hay), leído una vez.
//! - `sampler`: lo que cambia, medido cada tanto en un hilo aparte.
//! - `live`: de una medición a la lista de sensores, con sus nombres.
//! - `machine`: las tres cosas juntas. Es lo que miran las páginas.
//! - `parts`: cada parte del equipo con sus temperaturas. `heat`: qué color le toca a cada una.
//! - `sheet`, `format`, `advice`: datos convertidos en texto, sin nada de la ventana.
//! - `pages`: las páginas, cada una con su archivo y su carpeta. `report`: lo mismo, como texto.
//! - `glass`: que se lea en una ventana de vidrio.
//! - `ui`: las piezas de las páginas, los gráficos y los dibujos. `app`, `menu`, `tabs`, `panels`: la ventana.
//! - `config`, `i18n`: las preferencias y los idiomas.

mod advice;
mod app;
mod config;
mod format;
mod glass;
mod hardware;
mod heat;
mod i18n;
mod live;
mod machine;
mod menu;
mod pages;
mod panels;
mod parts;
mod report;
mod sampler;
mod sheet;
mod tabs;
mod ui;

use app::WINDOW_SIZE;
use config::Config;
use cosmic::iced::Limits;
use hardware::Hardware;
use machine::Machine;
use pages::Page;
use sampler::{Plan, Sampler};
use std::io::Write;
use std::process::ExitCode;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::prelude::*;

const HELP: &str = "\
CPU-W: see what is inside your computer

Usage: cpu-w [option]

  --page <name>   open the window on a page: summary, cpu, board, memory, graphics or sensors
  --report        print everything as text and exit
  --version       print the version and exit
  --help          print this help and exit
";

/// Lo que se pidió por la línea de comandos.
#[derive(Debug, PartialEq)]
enum Command {
    Window(Page),
    Report,
    Version,
    Help,
}

fn main() -> ExitCode {
    start_log();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match parse(&args) {
        Ok(command) => command,
        Err(problem) => {
            eprintln!("{problem}\n\n{HELP}");
            return ExitCode::from(2);
        }
    };
    match command {
        Command::Help => print!("{HELP}"),
        Command::Version => println!("cpu-w {}", env!("CARGO_PKG_VERSION")),
        Command::Report => print_report(),
        Command::Window(page) => {
            if let Err(e) = open_window(page) {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

fn parse(args: &[String]) -> Result<Command, String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        [] => Ok(Command::Window(Page::default())),
        ["--page", name] => match Page::from_name(name) {
            Some(page) => Ok(Command::Window(page)),
            None => Err(format!("unknown page: {name}")),
        },
        ["--report"] => Ok(Command::Report),
        ["--version" | "-V"] => Ok(Command::Version),
        ["--help" | "-h"] => Ok(Command::Help),
        _ => Err(format!("unknown option: {}", args.join(" "))),
    }
}

fn open_window(page: Page) -> cosmic::iced::Result {
    let (config_store, config) = Config::load(app::APP_ID);
    i18n::select(config.language.code());
    let settings = cosmic::app::Settings::default()
        .size(WINDOW_SIZE)
        .size_limits(Limits::NONE.min_width(360.0).min_height(320.0))
        .theme(config.theme.theme());
    let flags = app::Flags {
        config_store,
        config,
        page,
    };
    cosmic::app::run::<app::App>(settings, flags)
}

fn print_report() {
    let (_, config) = Config::load(app::APP_ID);
    i18n::select(config.language.code());
    let root = hardware::root();
    let mut hardware = Hardware::read(&root);
    hardware.memory.read_spd(&root);
    let plan = Plan {
        root,
        interval: config.interval(),
        secondary_gpus: true,
        unofficial_sensors: config.unofficial_sensors,
    };
    let mut machine = Machine::new(hardware);
    machine.take(Sampler::start(&plan).sample());
    let text = report::text(&machine, config.units());
    // `print!` termina mal si quien lee corta antes, como en `cpu-w --report | head`.
    let _ = std::io::stdout().write_all(text.as_bytes());
}

/// Los avisos van a la terminal. `RUST_LOG=cpu_w=debug` muestra más.
fn start_log() {
    let filter = std::env::var("RUST_LOG")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or_else(|| Targets::new().with_default(LevelFilter::WARN));
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .with(filter)
        .init();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_line(line: &str) -> Result<Command, String> {
        let args: Vec<String> = line.split_whitespace().map(String::from).collect();
        parse(&args)
    }

    #[test]
    fn without_options_it_opens_the_window() {
        assert_eq!(parse_line(""), Ok(Command::Window(Page::Summary)));
        assert_eq!(
            parse_line("--page sensors"),
            Ok(Command::Window(Page::Sensors))
        );
    }

    #[test]
    fn the_help_names_every_page() {
        for page in Page::ALL {
            assert!(HELP.contains(page.name()), "falta {page:?}");
        }
    }

    #[test]
    fn unknown_options_are_an_error() {
        assert!(parse_line("--page nothing").is_err());
        assert!(parse_line("--page").is_err());
        assert!(parse_line("--what").is_err());
    }
}
