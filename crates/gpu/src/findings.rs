//! Lo que conviene revisar en una placa de video.

use crate::{Gpu, Link, ResizableBar, Status};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Finding {
    /// La placa admite Resizable BAR y está apagado.
    ResizableBarOff(ResizableBar),
    /// La placa está en una ranura angosta, y admite más. Que la ranura sea de una generación
    /// anterior no se avisa: suele ser el límite del procesador, y no hay nada para hacer.
    LinkLimited { card: Link, system: Link },
}

pub(crate) fn all(gpu: &Gpu) -> Vec<Finding> {
    let findings = [resizable_bar_off(gpu), link_limited(gpu)];
    findings.into_iter().flatten().collect()
}

fn resizable_bar_off(gpu: &Gpu) -> Option<Finding> {
    // En una placa integrada en el procesador no importa, y sin los detalles de su marca no se sabe
    // si lo es.
    if gpu.status == Status::Basic {
        return None;
    }
    let bar = gpu.resizable_bar?;
    // Hay placas que admiten un tamaño mayor que su memoria: alcanza con que entre toda.
    let shows_everything = gpu
        .details
        .memory
        .is_some_and(|memory| bar.current >= memory);
    if bar.is_on() || shows_everything {
        return None;
    }
    Some(Finding::ResizableBarOff(bar))
}

/// Las ranuras secundarias suelen tener 4 líneas o menos. Con 8 una placa de video anda casi igual.
const NARROW_SLOT: u8 = 4;

fn link_limited(gpu: &Gpu) -> Option<Finding> {
    let card = gpu.card_link?;
    let system = gpu.system_link?;
    let is_limited = system.width < card.width && system.width <= NARROW_SLOT;
    (is_limited && !is_mobile(gpu)).then_some(Finding::LinkLimited { card, system })
}

/// Es de una notebook: está soldada, y no hay otra ranura donde ponerla. NVIDIA termina en M el nombre
/// de esos chips, como `GA106M`.
fn is_mobile(gpu: &Gpu) -> bool {
    gpu.chip.as_deref().is_some_and(|chip| chip.ends_with('M'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Details;

    const GIB: u64 = 1024 * 1024 * 1024;

    /// Una placa de 24 GB con todo bien.
    fn gpu() -> Gpu {
        let link = Link {
            speed: 16.0,
            width: 16,
        };
        Gpu {
            address: "0000:01:00.0".to_string(),
            name: "NVIDIA GeForce RTX 3090".to_string(),
            chip: None,
            board_maker: None,
            device_id: "10DE:2204".to_string(),
            revision: 0xa1,
            driver: Some("nvidia".to_string()),
            primary: true,
            is_integrated: false,
            card_link: Some(link),
            system_link: Some(link),
            resizable_bar: Some(bar(32 * GIB)),
            details: Details {
                memory: Some(24 * GIB),
                ..Details::default()
            },
            status: Status::Ready,
        }
    }

    fn bar(current: u64) -> ResizableBar {
        ResizableBar {
            current,
            largest: 32 * GIB,
        }
    }

    #[test]
    fn a_card_at_its_best_has_nothing_to_review() {
        assert!(all(&gpu()).is_empty());
    }

    #[test]
    fn resizable_bar_is_off_when_only_a_part_is_visible() {
        let mut gpu = gpu();
        gpu.resizable_bar = Some(bar(GIB / 4));
        assert_eq!(all(&gpu), [Finding::ResizableBarOff(bar(GIB / 4))]);
        // También cuando no se sabe cuánta memoria tiene.
        gpu.details.memory = None;
        assert_eq!(all(&gpu), [Finding::ResizableBarOff(bar(GIB / 4))]);
    }

    #[test]
    fn seeing_the_whole_memory_is_enough() {
        let mut gpu = gpu();
        gpu.details.memory = Some(16 * GIB);
        gpu.resizable_bar = Some(bar(16 * GIB));
        assert!(all(&gpu).is_empty());
    }

    #[test]
    fn resizable_bar_is_not_judged_on_unknown_brands() {
        let mut gpu = gpu();
        gpu.status = Status::Basic;
        gpu.resizable_bar = Some(bar(GIB / 4));
        assert!(all(&gpu).is_empty());
    }

    #[test]
    fn a_narrow_slot_limits_the_card() {
        let mut gpu = gpu();
        let system = Link {
            speed: 16.0,
            width: 4,
        };
        gpu.system_link = Some(system);
        let card = gpu.card_link.unwrap();
        assert_eq!(all(&gpu), [Finding::LinkLimited { card, system }]);

        // En una notebook no hay otra ranura donde ponerla.
        gpu.chip = Some("GA106M".to_string());
        assert!(all(&gpu).is_empty());
    }

    #[test]
    fn what_nobody_can_change_is_not_a_finding() {
        // Un procesador con PCIe 3.0, una notebook con 8 líneas, y un puerto mejor que la placa.
        for (speed, width) in [(8.0, 16), (16.0, 8), (32.0, 16)] {
            let mut gpu = gpu();
            gpu.system_link = Some(Link { speed, width });
            assert!(all(&gpu).is_empty());
        }
    }
}
