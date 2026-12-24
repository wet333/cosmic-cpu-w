//! Lee un equipo entero de prueba: Ryzen 5 5600G, placa X570 y RTX 3090.
//!
//! Los datos de NVML no están: no salen de un archivo.

use cpuw_gpu::{Details, Finding, Gpu, Link, Monitor, Options, ResizableBar, Status, read};
use std::path::Path;

const MIB: u64 = 1024 * 1024;

fn root() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/ryzen-5600g"
    ))
}

fn gpu() -> Gpu {
    let mut gpus = read(root());
    assert_eq!(gpus.len(), 1);
    gpus.remove(0)
}

#[test]
fn the_card_has_a_name_without_nvml() {
    let gpu = gpu();
    assert_eq!(gpu.address, "0000:01:00.0");
    assert_eq!(gpu.name, "GeForce RTX 3090");
    assert_eq!(gpu.chip.as_deref(), Some("GA102"));
    assert_eq!(gpu.board_maker.as_deref(), Some("MSI"));
    assert_eq!(gpu.device_id, "10DE:2204");
    assert_eq!(gpu.revision, 0xa1);
    assert_eq!(gpu.driver.as_deref(), Some("nvidia"));
    assert!(gpu.primary);
}

#[test]
fn nvml_is_never_asked_about_another_machine() {
    let gpu = gpu();
    assert_eq!(gpu.status, Status::Ready);
    assert_eq!(gpu.details, Details::default());
}

#[test]
fn it_has_something_to_review() {
    let resizable_bar = ResizableBar {
        current: 256 * MIB,
        largest: 32 * 1024 * MIB,
    };
    // El procesador solo llega a PCIe 3.0 y la placa a 4.0: no se avisa, porque no hay nada que hacer.
    assert_eq!(gpu().findings(), [Finding::ResizableBarOff(resizable_bar)]);
}

#[test]
fn a_sample_has_only_what_comes_from_files() {
    let options = Options {
        secondary: true,
        unofficial: true,
    };
    let samples = Monitor::new(root()).sample(options);
    assert_eq!(samples.len(), 1);
    assert_eq!(samples[0].address, "0000:01:00.0");
    assert!(!samples[0].asleep);
    assert_eq!(samples[0].temperature, None);
    // En reposo la conexión baja sola.
    let idle = Link {
        speed: 2.5,
        width: 16,
    };
    assert_eq!(samples[0].link, Some(idle));
}
