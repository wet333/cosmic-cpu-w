//! El mapa de temperaturas: el equipo despiezado, con cada parte del color de sus grados.
//!
//! Hay dos dibujos: una torre y una notebook. Muestran solo lo que este equipo tiene, y una parte de cada
//! tipo: la más caliente, o la que está señalada en la lista. Dónde va cada una está en `map/places.rs`.

mod places;

use super::messages;
use crate::app::Message;
use crate::format::Units;
use crate::live::Kind;
use crate::parts::Part;
use crate::ui::{Balloon, Callout, Drawing, Heat};
use cpuw_memory::Memory;
use places::{BalloonPlace, Modules, Piece, Place, Point, laptop, tower};

/// Lo que hace falta para dibujar el mapa.
pub struct Map<'a> {
    pub parts: &'a [Part<'a>],
    pub memory: &'a Memory,
    pub units: Units,
    /// La parte que está señalada con el puntero, acá o en la lista.
    pub pointed: Option<&'a str>,
}

impl Map<'_> {
    /// De atrás para adelante: cada parte tapa a las anteriores.
    pub fn tower(&self) -> Drawing<Message> {
        let slots = self.memory.slots.iter().take(8);
        let slots: Vec<bool> = slots.map(|slot| slot.module.is_some()).collect();
        let count = slots.len();
        let used: Vec<usize> = (0..count).filter(|i| slots[*i]).collect();
        let (slot, modules) = if count <= 4 { tower::WIDE } else { tower::THIN };
        let slots = (0..count).map(|i| slot.piece(i, count));

        let (width, height) = tower::SIZE;
        let drawing = pieces(Drawing::new(width, height), tower::CASE, Heat::Never);
        let drawing = self.place(drawing, &tower::BOARD);
        let drawing = pieces(drawing, slots, self.heat(Kind::Board));
        let drawing = self.place(drawing, &tower::CPU);
        let drawing = self.memory(drawing, &modules, count, &used, used.last());
        let drawing = self.places(drawing, &tower::OTHERS);
        pieces(drawing, [tower::FANS], self.heat(Kind::Board))
    }

    pub fn laptop(&self) -> Drawing<Message> {
        let room = 2;
        let used: Vec<usize> = (0..self.memory.modules().count().min(room)).collect();

        let (width, height) = laptop::SIZE;
        let drawing = pieces(Drawing::new(width, height), laptop::CASE, Heat::Never);
        let drawing = self.places(drawing, &laptop::BEHIND);
        let drawing = self.memory(drawing, &laptop::MODULES, room, &used, used.first());
        let drawing = self.places(drawing, &laptop::OTHERS);
        pieces(drawing, [laptop::FAN], self.heat(Kind::Board))
    }

    /// El globo de cada parte, con su lugar en la lista como número.
    pub fn balloons(&self) -> Vec<Balloon> {
        let balloon = |(i, part): (usize, &Part)| Balloon {
            number: i + 1,
            heat: celsius(part).into(),
            is_pointed: self.pointed == Some(part.id),
        };
        self.parts.iter().enumerate().map(balloon).collect()
    }

    /// Qué parte de un tipo se dibuja, según su lugar en la lista: la señalada, o la más caliente si no
    /// hay ninguna. Una placa de video integrada ya está adentro de la CPU.
    fn shown(&self, kind: Kind) -> Option<usize> {
        let parts = || {
            let parts = self.parts.iter().enumerate();
            parts.filter(|(_, part)| part.kind == kind && !part.is_inside_cpu)
        };
        let pointed = parts().find(|(_, part)| self.pointed == Some(part.id));
        let shown = pointed
            .or_else(|| parts().reduce(|a, b| if celsius(b.1) > celsius(a.1) { b } else { a }));
        shown.map(|(i, _)| i)
    }

    fn heat(&self, kind: Kind) -> Heat {
        let part = self.shown(kind).map(|i| &self.parts[i]);
        part.and_then(celsius).into()
    }

    fn places(&self, drawing: Drawing<Message>, places: &[Place]) -> Drawing<Message> {
        let places = places.iter();
        places.fold(drawing, |drawing, place| self.place(drawing, place))
    }

    /// Una parte, si este equipo la tiene, con su globo.
    fn place(&self, drawing: Drawing<Message>, place: &Place) -> Drawing<Message> {
        let Some(part) = self.shown(place.kind) else {
            return drawing;
        };
        let drawing = pieces(drawing, [place.piece], self.heat(place.kind));
        let shapes = place.shapes.iter().map(|shape| shape.to_vec()).collect();
        let targets = place.targets.to_vec();
        self.callout(drawing, part, place.balloon, targets, shapes)
    }

    /// Los módulos que están en los lugares `used` de una fila de `count`. El globo señala a uno.
    fn memory(
        &self,
        drawing: Drawing<Message>,
        modules: &Modules,
        count: usize,
        used: &[usize],
        target: Option<&usize>,
    ) -> Drawing<Message> {
        // En una máquina virtual no se sabe qué módulos hay: no se inventan.
        let (Some(part), Some(target)) = (self.shown(Kind::Memory), target) else {
            return drawing;
        };
        // Un punto de un módulo, en el dibujo.
        let point = |i: usize, (x, y): Point| {
            let (_, [left, top, ..]) = modules.row.piece(i, count);
            (left + x, top + y)
        };
        let shape = |i: &usize| modules.shape.iter().map(|at| point(*i, *at)).collect();
        let shapes = used.iter().map(shape).collect();
        let targets = vec![point(*target, modules.target)];
        let used = used.iter().map(|i| modules.row.piece(*i, count));
        let drawing = pieces(drawing, used, self.heat(Kind::Memory));
        self.callout(drawing, part, modules.balloon, targets, shapes)
    }

    /// Agrega el globo de una parte, según su lugar en la lista.
    fn callout(
        &self,
        drawing: Drawing<Message>,
        part: usize,
        (center, side): BalloonPlace,
        targets: Vec<Point>,
        shapes: Vec<Vec<Point>>,
    ) -> Drawing<Message> {
        let balloon = self.balloons()[part];
        let part = &self.parts[part];
        let value = celsius(part).map(|celsius| (self.units.temperature(celsius), side));
        drawing.callout(Callout {
            balloon,
            center,
            targets,
            value,
            shapes,
            messages: messages(part),
        })
    }
}

fn pieces(
    drawing: Drawing<Message>,
    pieces: impl IntoIterator<Item = Piece>,
    heat: Heat,
) -> Drawing<Message> {
    let pieces = pieces.into_iter();
    pieces.fold(drawing, |drawing, (svg, area)| {
        drawing.picture(svg, area, heat)
    })
}

/// La temperatura que representa a una parte. `None` es menor que cualquiera.
fn celsius(part: &Part) -> Option<f64> {
    part.main().map(|reading| reading.celsius)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::test_language;
    use crate::parts::{self, tests};

    #[test]
    fn of_two_ssds_the_hottest_is_drawn_unless_the_other_is_pointed_at() {
        let _language = test_language("es");
        // El primero está a 47,85 °C.
        let machine = tests::example(|chips| tests::add_ssd(chips, 80.0));
        let parts = parts::all(&machine);
        let shown = |pointed| {
            let map = Map {
                parts: &parts,
                memory: &machine.hardware.memory,
                units: Units::default(),
                pointed,
            };
            parts[map.shown(Kind::Ssd).unwrap()].id.to_string()
        };
        assert_eq!(shown(None), "nvme-nvme1");
        assert_eq!(shown(Some("nvme-nvme0")), "nvme-nvme0");
        assert_eq!(shown(Some("cpu")), "nvme-nvme1");
    }

    #[test]
    fn a_part_has_the_same_number_everywhere() {
        let _language = test_language("es");
        let machine = tests::example(|_| {});
        let parts = parts::all(&machine);
        let map = Map {
            parts: &parts,
            memory: &machine.hardware.memory,
            units: Units::default(),
            pointed: Some("cpu"),
        };
        let balloons = map.balloons();
        for (i, balloon) in balloons.iter().enumerate() {
            assert_eq!(balloon.number, i + 1);
            assert_eq!(balloon.is_pointed, parts[i].id == "cpu");
        }
        // La CPU se mide y la memoria no.
        assert_eq!(map.heat(Kind::Cpu), Heat::Celsius(75.0));
        assert_eq!(map.heat(Kind::Memory), Heat::Unknown);
    }
}
