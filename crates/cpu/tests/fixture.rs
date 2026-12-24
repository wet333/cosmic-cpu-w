//! Lee una máquina entera de mentira: un Ryzen 5 5600G copiado de uno real.

use cpuw_cpu::{Cache, CacheKind, Core, CoreKind, Cpu, Monitor, Power, Sample};
use std::path::Path;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/ryzen-5600g");

fn cpu() -> Cpu {
    cpuw_cpu::read(Path::new(ROOT))
}

fn first_sample() -> Sample {
    Monitor::new(Path::new(ROOT)).sample()
}

#[test]
fn processor_is_identified() {
    let cpu = cpu();
    assert_eq!(cpu.name, "AMD Ryzen 5 5600G");
    assert_eq!(cpu.specification, "AMD Ryzen 5 5600G with Radeon Graphics");
    assert_eq!(cpu.codename, Some("Cezanne"));
    assert_eq!(cpu.architecture, Some("Zen 3"));
    assert_eq!(cpu.process, Some("7 nm"));
    assert_eq!(cpu.socket, Some("AM4"));
    assert_eq!(cpu.tdp, Some(65));
    assert_eq!(cpu.max_temperature, Some(95));
    assert_eq!(cpu.microcode.as_deref(), Some("0xa500012"));
}

#[test]
fn family_and_model_are_split_into_base_and_extended() {
    let signature = cpu().signature;
    assert_eq!(signature.split_family(), (0xF, 0x19));
    assert_eq!(signature.split_model(), (0x0, 0x50));
    assert_eq!(signature.stepping, 0);
}

#[test]
fn instructions_of_zen_3() {
    assert_eq!(
        cpu().instructions.join(", "),
        "MMX(+), SSE, SSE2, SSE3, SSSE3, SSE4.1, SSE4.2, SSE4A, x86-64, AMD-V, AES, AVX, AVX2, \
         FMA3, SHA"
    );
}

#[test]
fn thread_6_is_the_sibling_of_thread_0() {
    let topology = cpu().topology;
    assert_eq!(topology.sockets, 1);
    assert_eq!(topology.cores.len(), 6);
    assert_eq!(topology.threads(), 12);
    assert_eq!(
        topology.cores[0],
        Core {
            number: 0,
            kind: CoreKind::Standard,
            threads: vec![0, 6]
        }
    );
}

#[test]
fn caches_are_counted_once_even_if_threads_share_them() {
    let cache = |level, kind, count, size_kib, ways| Cache {
        level,
        kind,
        count,
        size_kib,
        ways,
        line_size: 64,
    };
    assert_eq!(
        cpu().caches,
        [
            cache(1, CacheKind::Data, 6, 32, 8),
            cache(1, CacheKind::Instruction, 6, 32, 8),
            cache(2, CacheKind::Unified, 6, 512, 8),
            cache(3, CacheKind::Unified, 1, 16384, 16),
        ]
    );
}

#[test]
fn clock_limits_and_who_controls_them() {
    let cpu = cpu();
    assert_eq!(cpu.clock_range, Some((403.552, 4465.973)));
    assert_eq!(cpu.clock_driver.as_deref(), Some("amd-pstate-epp"));
    assert_eq!(cpu.clock_policy.as_deref(), Some("balance_performance"));
}

#[test]
fn headline_clock_is_the_fastest_core() {
    let sample = first_sample();
    assert_eq!(sample.clock, Some(4441.831));
    assert_eq!(sample.multiplier, Some(44.5));
    assert!(sample.bus.is_some_and(|bus| (99.8..99.9).contains(&bus)));
}

#[test]
fn first_sample_has_clocks_but_no_usage() {
    let sample = first_sample();
    assert_eq!(sample.usage, None);
    assert_eq!(sample.cores.len(), 6);
    for core in &sample.cores {
        assert!(core.clock.is_some());
        assert!(core.threads.iter().all(|thread| thread.usage.is_none()));
    }
}

/// La carpeta de prueba no tiene `energy_uj`: git no guarda el permiso que lo hace ilegible.
#[test]
fn power_without_a_counter_is_unsupported() {
    assert_eq!(first_sample().power, Power::Unsupported);
}

#[test]
fn an_empty_machine_has_no_data_and_does_not_fail() {
    let empty = Path::new("/no/existe");
    assert_eq!(cpuw_cpu::read(empty), Cpu::default());
    assert_eq!(Monitor::new(empty).sample(), Sample::default());
}
