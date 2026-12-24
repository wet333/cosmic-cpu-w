//! El uso del procesador, de `/proc/stat`.
//!
//! El kernel no da el uso, sino cuánto tiempo trabajó cada CPU desde que se encendió la máquina. El
//! uso es la diferencia entre dos lecturas.

use std::collections::HashMap;
use std::path::Path;

/// En centésimas de segundo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Times {
    busy: u64,
    total: u64,
}

/// Los tiempos por nombre: `cpu6` es una CPU, y `cpu` a secas es la suma de todas.
pub type Stat = HashMap<String, Times>;

pub fn read(root: &Path) -> Stat {
    parse(&cpuw_sysfs::text(root.join("proc/stat")).unwrap_or_default())
}

pub fn parse(stat: &str) -> Stat {
    stat.lines().filter_map(parse_line).collect()
}

/// `cpu0 user nice system idle iowait irq softirq steal guest guest_nice`.
fn parse_line(line: &str) -> Option<(String, Times)> {
    let mut fields = line.split_whitespace();
    let name = fields.next().filter(|name| name.starts_with("cpu"))?;
    // Los dos últimos (`guest`) no se suman: el kernel ya los contó dentro de `user` y `nice`.
    let times: Vec<u64> = fields.take(8).map_while(|time| time.parse().ok()).collect();
    let idle = times.get(3)?;
    let waiting_for_disk = times.get(4)?;
    let total = times.iter().copied().fold(0, u64::saturating_add);
    let busy = total
        .saturating_sub(*idle)
        .saturating_sub(*waiting_for_disk);
    Some((name.to_string(), Times { busy, total }))
}

/// El uso entre dos lecturas, de 0 a 100. `None` si falta una o si no pasó tiempo entre las dos.
pub fn percent(name: &str, before: &Stat, now: &Stat) -> Option<f64> {
    let (before, now) = (before.get(name)?, now.get(name)?);
    // Con resta común daría error: el tiempo de espera del disco a veces retrocede.
    let total = now.total.saturating_sub(before.total);
    let busy = now.busy.saturating_sub(before.busy).min(total);
    (total > 0).then(|| busy as f64 * 100.0 / total as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(before: &str, now: &str) -> Option<f64> {
        percent("cpu0", &parse(before), &parse(now))
    }

    #[test]
    fn usage_from_two_real_readings() {
        let before = parse("cpu  7464325 612244 2334997 100882649 27971 0 46182 0 0 0");
        let now = parse("cpu  7464485 612247 2335086 100883573 27971 0 46183 0 0 0");
        let usage = percent("cpu", &before, &now).unwrap();
        assert!((usage - 21.495).abs() < 0.01, "{usage}");
    }

    #[test]
    fn guest_time_is_not_counted_twice() {
        assert_eq!(
            usage("cpu0 0 0 0 0 0 0 0 0 0 0", "cpu0 50 0 0 50 0 0 0 0 50 0"),
            Some(50.0)
        );
    }

    #[test]
    fn disk_wait_going_backwards_is_not_an_error() {
        assert_eq!(
            usage(
                "cpu0 100 0 0 100 50 0 0 0 0 0",
                "cpu0 100 0 0 160 40 0 0 0 0 0"
            ),
            Some(0.0)
        );
    }

    #[test]
    fn usage_is_unknown_without_a_previous_reading_or_time_between_them() {
        let line = "cpu0 100 0 0 100 50 0 0 0 0 0";
        assert_eq!(usage("", line), None);
        assert_eq!(usage(line, line), None);
    }

    #[test]
    fn absurd_numbers_do_not_overflow() {
        let max = u64::MAX;
        let stat = parse(&format!("cpu0 1 1 1 {max} {max}"));
        assert_eq!(stat["cpu0"].busy, 0);
    }

    #[test]
    fn lines_that_are_not_a_cpu_are_ignored() {
        let stat = parse("cpu0 1 2 3 4 5 6 7 8 9 10\nintr 1 2 3 4 5\nctxt 7");
        assert_eq!(stat.len(), 1);
        assert_eq!(
            stat["cpu0"],
            Times {
                busy: 27,
                total: 36
            }
        );
    }
}
