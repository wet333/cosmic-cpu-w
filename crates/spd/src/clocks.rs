//! De picosegundos a ciclos de reloj, con el redondeo de cada generación.

use crate::{Generation, Timings};

/// Los tiempos como están escritos en el SPD: en picosegundos.
pub(crate) struct Times {
    /// Lo que dura un ciclo a la velocidad más alta.
    pub tck: u32,
    /// De acá sale el CL.
    pub taa: u32,
    pub trcd: u32,
    pub trp: u32,
    pub tras: u32,
    pub trc: u32,
}

/// Un reloj que hace `cycles` ciclos en `ps` picosegundos. Es una fracción porque en las velocidades
/// lentas un ciclo no dura un número entero de picosegundos.
#[derive(Clone, Copy)]
struct Clock {
    cycles: u16,
    ps: u32,
}

/// La tabla de velocidades estándar, de la más lenta a la más rápida.
///
/// El SPD no la trae hecha: solo dice los tiempos mínimos y qué CL admite. Con un CL bajo hay que
/// bajar la frecuencia para respetar esos tiempos, y así sale una fila por cada CL.
pub(crate) fn jedec_table(
    generation: Generation,
    times: &Times,
    supported_cl: &[u16],
    volts: f32,
) -> Vec<Timings> {
    if times.tck == 0 {
        return Vec::new();
    }
    let top = Clock {
        cycles: 1,
        ps: times.tck,
    };
    let top_cl = cycles(generation, times.taa, top);

    let mut table = Vec::new();
    for &cl in supported_cl {
        if cl >= top_cl {
            let speed = commercial_speed(generation, times.tck);
            table.push(timings(generation, times, top, speed, cl, volts));
        } else {
            let slower = Clock {
                cycles: cl,
                ps: times.taa,
            };
            let mhz = u32::from(cl) * 1_000_000 / times.taa;
            table.push(timings(generation, times, slower, 2 * mhz, cl, volts));
        }
    }
    // Varios CL llegan a la velocidad máxima. El primero es el más bajo, que es el mejor.
    table.dedup_by_key(|row| row.speed);
    table
}

/// Los ciclos de un perfil XMP o EXPO. `None` si está vacío: hay módulos que marcan como activo un
/// perfil que no escribieron.
pub(crate) fn profile(
    generation: Generation,
    times: &Times,
    supported_cl: &[u16],
    volts: f32,
) -> Option<Timings> {
    if times.tck == 0 {
        return None;
    }
    let clock = Clock {
        cycles: 1,
        ps: times.tck,
    };
    let speed = commercial_speed(generation, times.tck);
    let cl = cycles(generation, times.taa, clock);
    let cl = match generation {
        Generation::Ddr4 => cl,
        Generation::Ddr5 => next_ddr5_cl(cl, supported_cl),
    };
    Some(timings(generation, times, clock, speed, cl, volts))
}

/// En DDR5 el CL siempre es par, y además tiene que ser uno de los que admite el módulo.
fn next_ddr5_cl(cl: u16, supported: &[u16]) -> u16 {
    let even = cl.next_multiple_of(2);
    let next = supported.iter().find(|supported| **supported >= even);
    next.copied().unwrap_or(even)
}

fn timings(
    generation: Generation,
    times: &Times,
    clock: Clock,
    speed: u32,
    cl: u16,
    volts: f32,
) -> Timings {
    Timings {
        speed,
        cl,
        trcd: cycles(generation, times.trcd, clock),
        trp: cycles(generation, times.trp, clock),
        tras: cycles(generation, times.tras, clock),
        trc: cycles(generation, times.trc, clock),
        volts,
    }
}

/// Cuántos ciclos hacen falta para esperar `ps`. No alcanza con redondear para arriba: los tiempos
/// del SPD ya vienen redondeados, y JEDEC manda perdonar una diferencia mínima (2,6 % de un ciclo en
/// DDR4, 0,3 % del tiempo en DDR5). Sin eso, muchos valores darían un ciclo de más.
fn cycles(generation: Generation, ps: u32, clock: Clock) -> u16 {
    let ps = u64::from(ps) * u64::from(clock.cycles);
    let clock_ps = u64::from(clock.ps);
    let cycles = match generation {
        Generation::Ddr4 => (ps * 1000 / clock_ps + 974) / 1000,
        Generation::Ddr5 => (ps * 997 / clock_ps + 1000) / 1000,
    };
    u16::try_from(cycles).unwrap_or(u16::MAX)
}

/// El número comercial, en MT/s. La cuenta directa no lo da, porque un ciclo de 833 ps serían 2401:
/// hay que ir al escalón más cercano, que en DDR4 es de 33,33 (2133, 2400, 2666) y en DDR5 de 100.
fn commercial_speed(generation: Generation, tck: u32) -> u32 {
    match generation {
        Generation::Ddr4 => divide_to_nearest(60_000, tck) * 100 / 3,
        Generation::Ddr5 => divide_to_nearest(20_000, tck) * 100,
    }
}

fn divide_to_nearest(number: u32, by: u32) -> u32 {
    (number + by / 2) / by
}

#[cfg(test)]
mod tests {
    use super::*;
    use Generation::{Ddr4, Ddr5};

    fn clock(ps: u32) -> Clock {
        Clock { cycles: 1, ps }
    }

    #[test]
    fn ddr4_forgives_a_small_excess() {
        // 5000 / 833 = 6,002: redondear para arriba daría 7.
        assert_eq!(cycles(Ddr4, 5000, clock(833)), 6);
        assert_eq!(cycles(Ddr4, 13750, clock(833)), 17);
        assert_eq!(cycles(Ddr4, 10000, clock(625)), 16);
    }

    #[test]
    fn ddr5_forgives_a_small_excess() {
        // 16428 / 357 = 46,02.
        assert_eq!(cycles(Ddr5, 16428, clock(357)), 46);
        assert_eq!(cycles(Ddr5, 32000, clock(357)), 90);
    }

    #[test]
    fn speeds_have_their_commercial_name() {
        let ddr4 = [937, 833, 750, 682, 666, 625, 555].map(|tck| commercial_speed(Ddr4, tck));
        assert_eq!(ddr4, [2133, 2400, 2666, 2933, 3000, 3200, 3600]);
        let ddr5 = [416, 384, 357, 333, 312, 250].map(|tck| commercial_speed(Ddr5, tck));
        assert_eq!(ddr5, [4800, 5200, 5600, 6000, 6400, 8000]);
    }

    #[test]
    fn ddr5_cl_is_even_and_supported() {
        assert_eq!(next_ddr5_cl(37, &[36, 40, 42]), 40);
        assert_eq!(next_ddr5_cl(37, &[]), 38);
    }

    #[test]
    fn an_empty_spd_has_no_speeds() {
        let empty = Times {
            tck: 0,
            taa: 0,
            trcd: 0,
            trp: 0,
            tras: 0,
            trc: 0,
        };
        assert!(jedec_table(Ddr4, &empty, &[10, 11], 1.2).is_empty());
        assert_eq!(profile(Ddr4, &empty, &[], 1.35), None);
    }
}
