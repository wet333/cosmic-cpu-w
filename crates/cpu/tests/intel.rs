//! Un Intel híbrido inventado: un núcleo rápido con dos hilos y uno eficiente. Prueba lo que el
//! Ryzen de `fixture.rs` no tiene.

use cpuw_cpu::{CoreKind, Monitor, Power};
use std::fs;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

const CPUINFO: &str = "\
processor : 0
vendor_id : GenuineIntel
cpu family : 6
model : 183
model name : 13th Gen Intel(R) Core(TM) i7-13700K
stepping : 1
cpu MHz : 5287.0
bogomips : 6835.20

processor : 2
cpu MHz : 4100.0
";

/// Se borra sola al terminar cada prueba.
struct FakeRoot(PathBuf);

impl FakeRoot {
    fn new(test: &str) -> Self {
        let dir = format!("cpuw-cpu-{test}-{}", std::process::id());
        let root = Self(std::env::temp_dir().join(dir));
        let cpu = "sys/devices/system/cpu";
        root.write("proc/cpuinfo", CPUINFO);
        root.write(&format!("{cpu}/online"), "0-2");
        root.write(&format!("{cpu}/cpu0/topology/core_cpus_list"), "0-1");
        root.write(&format!("{cpu}/cpu1/topology/core_cpus_list"), "0-1");
        root.write(&format!("{cpu}/cpu2/topology/core_cpus_list"), "2");
        root.write("sys/devices/cpu_core/cpus", "0-1");
        root.write("sys/devices/cpu_atom/cpus", "2");
        // El mismo contador aparece dos veces.
        for zone in ["intel-rapl:0", "intel-rapl-mmio:0"] {
            let zone = format!("sys/class/powercap/{zone}");
            root.write(&format!("{zone}/name"), "package-0");
            root.write(&format!("{zone}/constraint_0_max_power_uw"), "125000000");
            root.write(&format!("{zone}/energy_uj"), "1000000");
        }
        root
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

impl Drop for FakeRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn hybrid_desktop_intel_is_identified() {
    let root = FakeRoot::new("identity");
    let cpu = cpuw_cpu::read(root.path());
    assert_eq!(cpu.name, "Intel Core i7-13700K");
    assert_eq!(cpu.codename, Some("Raptor Lake"));
    assert_eq!(cpu.socket, Some("LGA 1700"));
    assert_eq!(cpu.tdp, Some(125));
    let kinds: Vec<_> = cpu.topology.cores.iter().map(|core| core.kind).collect();
    assert_eq!(kinds, [CoreKind::Performance, CoreKind::Efficient]);
}

#[test]
fn without_cpufreq_the_clocks_come_from_cpuinfo() {
    let root = FakeRoot::new("clocks");
    let sample = Monitor::new(root.path()).sample();
    assert_eq!(sample.clock, Some(5287.0));
    assert_eq!(sample.multiplier, Some(53.0));
    assert_eq!(sample.bus, None);
    assert_eq!(sample.cores[1].clock, Some(4100.0));
}

#[test]
fn a_readable_counter_gives_watts_from_the_second_sample() {
    let root = FakeRoot::new("power");
    let mut monitor = Monitor::new(root.path());
    assert_eq!(monitor.sample().power, Power::Measuring);

    sleep(Duration::from_millis(100));
    // Un joule en al menos 100 ms son 10 vatios como mucho.
    root.write("sys/class/powercap/intel-rapl:0/energy_uj", "2000000");
    let Power::Watts(watts) = monitor.sample().power else {
        panic!("no watts");
    };
    assert!(watts > 0.0 && watts <= 10.0, "{watts}");
}
