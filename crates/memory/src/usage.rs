//! Cuánta memoria se usa, de `/proc/meminfo`.

use std::path::Path;

/// En bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    /// La que puede usar el sistema: un poco menos que la instalada.
    pub total: u64,
    /// La que usan los programas. La caché no cuenta: se libera sola.
    pub used: u64,
    pub available: u64,
    pub cached: u64,
    pub swap_total: u64,
    pub swap_used: u64,
}

pub fn usage(root: &Path) -> Option<Usage> {
    parse(&cpuw_sysfs::text(root.join("proc/meminfo"))?)
}

fn parse(meminfo: &str) -> Option<Usage> {
    let total = bytes(meminfo, "MemTotal")?;
    let available = bytes(meminfo, "MemAvailable")?;
    let swap_total = bytes(meminfo, "SwapTotal")?;
    let swap_free = bytes(meminfo, "SwapFree")?;
    let cached =
        bytes(meminfo, "Buffers")? + bytes(meminfo, "Cached")? + bytes(meminfo, "SReclaimable")?;
    Some(Usage {
        total,
        // Igual que `free`. Con `MemFree` parecería que la caché está ocupada.
        used: total.saturating_sub(available),
        available,
        cached,
        swap_total,
        swap_used: swap_total.saturating_sub(swap_free),
    })
}

/// Un renglón es `MemTotal:       24388948 kB`, y esos «kB» son de 1024 bytes.
fn bytes(meminfo: &str, field: &str) -> Option<u64> {
    for line in meminfo.lines() {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name == field {
            let kib: u64 = value.trim().trim_end_matches(" kB").parse().ok()?;
            return Some(kib * 1024);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEMINFO: &str = "MemTotal: 1000 kB\nMemFree: 100 kB\nMemAvailable: 600 kB\n\
        Buffers: 10 kB\nCached: 300 kB\nSwapCached: 5 kB\nSwapTotal: 200 kB\nSwapFree: 150 kB\n\
        SReclaimable: 40 kB\n";

    #[test]
    fn used_does_not_count_the_cache() {
        let usage = parse(MEMINFO).unwrap();
        assert_eq!(usage.total, 1000 * 1024);
        assert_eq!(usage.used, 400 * 1024);
        assert_eq!(usage.available, 600 * 1024);
        assert_eq!(usage.cached, 350 * 1024);
        assert_eq!((usage.swap_total, usage.swap_used), (200 * 1024, 50 * 1024));
    }

    #[test]
    fn a_missing_field_is_none_and_not_zero() {
        let without_available = MEMINFO.replace("MemAvailable", "Other");
        assert_eq!(parse(&without_available), None);
        assert_eq!(parse(""), None);
    }
}
