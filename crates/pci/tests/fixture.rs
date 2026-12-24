//! Lee un equipo entero de prueba: Ryzen 5 5600G, placa X570 y RTX 3090.

use cpuw_pci::{Device, Link, Names, devices};
use std::path::Path;

fn root() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/ryzen-5600g"
    ))
}

fn device(address: &str) -> Device {
    devices(root())
        .into_iter()
        .find(|device| device.address == address)
        .unwrap()
}

fn link(speed: f32, width: u8) -> Option<Link> {
    Some(Link { speed, width })
}

#[test]
fn devices_are_in_order() {
    let addresses: Vec<String> = devices(root()).into_iter().map(|d| d.address).collect();
    assert_eq!(addresses.first().map(String::as_str), Some("0000:00:00.0"));
    assert!(addresses.is_sorted());
}

#[test]
fn the_graphics_card_is_complete() {
    let gpu = device("0000:01:00.0");
    assert!(gpu.is_display());
    assert!(gpu.boot_vga);
    assert_eq!((gpu.vendor, gpu.device), (0x10de, 0x2204));
    assert_eq!(
        (gpu.subsystem_vendor, gpu.subsystem_device),
        (0x1462, 0x3881)
    );
    assert_eq!(gpu.revision, 0xa1);
    assert_eq!(gpu.driver.as_deref(), Some("nvidia"));
}

#[test]
fn only_the_graphics_card_is_a_display() {
    let displays = devices(root()).into_iter().filter(Device::is_display);
    assert_eq!(displays.count(), 1);
}

#[test]
fn a_device_without_a_driver_says_so() {
    let host_bridge = device("0000:00:00.0");
    assert_eq!(host_bridge.driver, None);
    assert!(!host_bridge.boot_vga);
}

#[test]
fn the_card_is_faster_than_the_port_where_it_is_plugged() {
    let gpu = device("0000:01:00.0");
    let port = gpu.root_port(root()).unwrap();
    assert_eq!(port.address, "0000:00:01.1");
    assert_eq!(gpu.max_link(), link(16.0, 16));
    assert_eq!(port.max_link(), link(8.0, 16));
    // En reposo.
    assert_eq!(gpu.link(), link(2.5, 16));
}

#[test]
fn a_device_on_the_root_bus_has_no_root_port_or_link() {
    let host_bridge = device("0000:00:00.0");
    assert_eq!(host_bridge.root_port(root()), None);
    assert_eq!(host_bridge.link(), None);
    assert_eq!(host_bridge.max_link(), None);
}

#[test]
fn the_links_of_a_sleeping_device_are_not_read() {
    let audio = device("0000:0a:00.6");
    assert!(!audio.is_awake());
    assert_eq!(audio.link(), None);
    assert_eq!(audio.max_link(), None);
    assert!(device("0000:01:00.0").is_awake());
}

#[test]
fn chips_and_board_makers_have_names() {
    let names = Names::load(root(), &devices(root()));
    let gpu = names.device(0x10de, 0x2204);
    assert_eq!(gpu, Some("GA102 [GeForce RTX 3090]"));
    let board_maker = names.vendor(0x1462);
    assert_eq!(
        board_maker,
        Some("Micro-Star International Co., Ltd. [MSI]")
    );
    let chipset = names.device(0x1022, 0x57ad);
    assert_eq!(chipset, Some("Matisse Switch Upstream"));
}
