//! Dónde va cada parte en los dibujos de la torre y de la notebook.
//!
//! Las medidas son de los archivos de `res/drawings`. En los dos dibujos las cosas están en el orden en
//! que se pintan.

use crate::live::Kind;
use crate::ui::{Area, Side, svg};

pub type Point = (f32, f32);

/// Un archivo de `res/drawings` y dónde va.
pub type Piece = (&'static str, Area);

/// El centro de un globo, y de qué lado se escribe su temperatura.
pub type BalloonPlace = (Point, Side);

/// Dónde va una parte.
pub struct Place {
    pub kind: Kind,
    pub piece: Piece,
    pub balloon: BalloonPlace,
    /// Los lugares que señala el globo.
    pub targets: &'static [Point],
    /// Los contornos de la parte, para saber si el puntero está encima.
    pub shapes: &'static [&'static [Point]],
}

/// Piezas iguales, una al lado de la otra.
pub struct Row {
    pub svg: &'static str,
    pub size: (f32, f32),
    /// Dónde iría si fuera una sola.
    pub corner: Point,
    /// Cuánto se corre cada una de la anterior.
    pub step: Point,
}

/// Los módulos de memoria: una fila con un solo globo.
pub struct Modules {
    pub row: Row,
    pub balloon: BalloonPlace,
    /// El punto de un módulo que señala el globo, y su contorno, desde la esquina del módulo.
    pub target: Point,
    pub shape: &'static [Point],
}

impl Row {
    /// La pieza `i` de una fila de `count`, que queda centrada.
    pub fn piece(&self, i: usize, count: usize) -> Piece {
        let from_center = i as f32 - (count as f32 - 1.0) / 2.0;
        let x = self.corner.0 + from_center * self.step.0;
        let y = self.corner.1 + from_center * self.step.1;
        (self.svg, [x, y, self.size.0, self.size.1])
    }
}

pub mod tower {
    use super::*;

    pub const SIZE: (f32, f32) = (472.0, 423.0);
    pub const CASE: [Piece; 3] = [
        (svg!("tower/case-back"), [49.0, 162.0, 362.0, 257.0]),
        (svg!("tower/power-supply"), [56.0, 263.0, 118.0, 110.0]),
        (svg!("tower/case-front"), [42.0, 159.0, 376.0, 264.0]),
    ];
    pub const BOARD: Place = Place {
        kind: Kind::Board,
        piece: (svg!("tower/board"), [92.0, 108.0, 280.0, 216.0]),
        balloon: ((386.0, 188.0), Side::Right),
        targets: &[(445.0, 273.0), (346.0, 184.0)],
        shapes: &[
            &[
                (94.0, 195.0),
                (144.0, 138.0),
                (181.0, 111.0),
                (202.0, 114.0),
                (369.0, 175.0),
                (369.0, 178.0),
                (261.0, 259.0),
                (94.0, 198.0),
            ],
            &[
                (359.0, 330.0),
                (445.0, 266.0),
                (456.0, 270.0),
                (456.0, 330.0),
                (370.0, 393.0),
                (359.0, 389.0),
            ],
        ],
    };
    pub const CPU: Place = Place {
        kind: Kind::Cpu,
        piece: (svg!("tower/cpu"), [185.0, 0.0, 87.0, 156.0]),
        balloon: ((140.0, 52.0), Side::Left),
        targets: &[(200.0, 52.0)],
        shapes: &[&[
            (187.0, 23.0),
            (196.0, 10.0),
            (214.0, 3.0),
            (243.0, 3.0),
            (261.0, 10.0),
            (270.0, 23.0),
            (270.0, 52.0),
            (263.0, 98.0),
            (234.0, 119.0),
            (194.0, 104.0),
        ]],
    };
    /// Las ranuras, que se pintan antes que la CPU, y los módulos. Hasta cuatro van anchos.
    pub const WIDE: (Row, Modules) = (
        Row {
            svg: svg!("tower/slot"),
            size: (65.0, 53.0),
            corner: (261.0, 152.0),
            step: (11.0, 4.0),
        },
        Modules {
            row: Row {
                svg: svg!("tower/ram"),
                size: (61.0, 93.0),
                corner: (263.0, 86.0),
                step: (11.0, 4.0),
            },
            balloon: ((360.0, 69.0), Side::Right),
            target: (51.0, 23.0),
            shape: &[
                (2.0, 41.0),
                (54.0, 3.0),
                (59.0, 5.0),
                (59.0, 36.0),
                (7.0, 74.0),
                (2.0, 73.0),
            ],
        },
    );
    /// Hasta ocho, finitos.
    pub const THIN: (Row, Modules) = (
        Row {
            svg: svg!("tower/slot-thin"),
            size: (65.0, 51.0),
            corner: (261.0, 153.0),
            step: (7.0, 2.5),
        },
        Modules {
            row: Row {
                svg: svg!("tower/ram-thin"),
                size: (59.0, 92.0),
                corner: (264.0, 87.0),
                step: (7.0, 2.5),
            },
            balloon: ((360.0, 69.0), Side::Right),
            target: (49.0, 22.0),
            shape: &[
                (2.0, 40.0),
                (53.0, 2.0),
                (57.0, 4.0),
                (57.0, 35.0),
                (5.0, 73.0),
                (2.0, 72.0),
            ],
        },
    );
    pub const OTHERS: [Place; 4] = [
        Place {
            kind: Kind::Ssd,
            piece: (svg!("tower/ssd"), [57.0, 179.0, 134.0, 81.0]),
            balloon: ((94.0, 179.0), Side::Left),
            targets: &[(79.0, 222.0)],
            shapes: &[&[
                (59.0, 224.0),
                (75.0, 213.0),
                (156.0, 242.0),
                (156.0, 246.0),
                (140.0, 257.0),
                (59.0, 228.0),
            ]],
        },
        Place {
            kind: Kind::Graphics,
            piece: (svg!("tower/graphics"), [104.0, 78.0, 196.0, 153.0]),
            balloon: ((94.0, 89.0), Side::Left),
            targets: &[(135.0, 97.0)],
            shapes: &[&[
                (107.0, 96.0),
                (128.0, 80.0),
                (297.0, 149.0),
                (297.0, 215.0),
                (279.0, 228.0),
                (107.0, 176.0),
            ]],
        },
        Place {
            kind: Kind::Wifi,
            piece: (svg!("tower/wifi"), [351.0, 124.0, 78.0, 56.0]),
            balloon: ((384.0, 103.0), Side::Right),
            targets: &[(410.0, 140.0)],
            shapes: &[&[
                (367.0, 143.0),
                (390.0, 126.0),
                (426.0, 139.0),
                (426.0, 142.0),
                (403.0, 159.0),
                (367.0, 146.0),
            ]],
        },
        Place {
            kind: Kind::Disk,
            piece: (svg!("tower/disks"), [173.0, 256.0, 112.0, 95.0]),
            balloon: ((306.0, 251.0), Side::Right),
            targets: &[(267.0, 287.0)],
            shapes: &[&[
                (175.0, 281.0),
                (205.0, 259.0),
                (282.0, 287.0),
                (282.0, 302.0),
                (252.0, 324.0),
                (175.0, 296.0),
            ]],
        },
    ];
    /// Van adelante de todo, pero son de «Placa madre y ventiladores».
    pub const FANS: Piece = (svg!("tower/fans"), [336.0, 264.0, 122.0, 131.0]);
}

pub mod laptop {
    use super::*;

    pub const SIZE: (f32, f32) = (470.0, 392.0);
    pub const CASE: [Piece; 4] = [
        (svg!("laptop/case-back"), [123.0, 0.0, 346.0, 332.0]),
        (svg!("laptop/battery"), [131.0, 223.0, 167.0, 82.0]),
        (svg!("laptop/case-front"), [118.0, 154.0, 327.0, 180.0]),
        (svg!("laptop/keyboard"), [73.0, 251.0, 245.0, 117.0]),
    ];
    pub const BEHIND: [Place; 3] = [
        Place {
            kind: Kind::Disk,
            piece: (svg!("laptop/disks"), [342.0, 299.0, 120.0, 66.0]),
            balloon: ((375.0, 374.0), Side::Right),
            targets: &[(397.0, 335.0)],
            shapes: &[&[
                (364.0, 331.0),
                (395.0, 308.0),
                (460.0, 332.0),
                (460.0, 339.0),
                (429.0, 362.0),
                (364.0, 339.0),
            ]],
        },
        Place {
            kind: Kind::Ssd,
            piece: (svg!("laptop/ssd"), [113.0, 43.0, 116.0, 82.0]),
            balloon: ((143.0, 24.0), Side::Left),
            targets: &[(161.0, 65.0)],
            shapes: &[&[
                (115.0, 56.0),
                (129.0, 46.0),
                (202.0, 72.0),
                (202.0, 76.0),
                (188.0, 86.0),
                (115.0, 59.0),
            ]],
        },
        Place {
            kind: Kind::Board,
            piece: (svg!("laptop/board"), [134.0, 114.0, 259.0, 147.0]),
            balloon: ((127.0, 212.0), Side::Left),
            targets: &[(175.0, 182.0)],
            shapes: &[
                &[
                    (155.0, 173.0),
                    (230.0, 117.0),
                    (236.0, 119.0),
                    (366.0, 172.0),
                    (390.0, 228.0),
                    (390.0, 235.0),
                    (357.0, 259.0),
                    (150.0, 183.0),
                ],
                &[
                    (327.0, 161.0),
                    (355.0, 140.0),
                    (365.0, 139.0),
                    (410.0, 155.0),
                    (408.0, 171.0),
                    (384.0, 189.0),
                    (373.0, 190.0),
                    (332.0, 175.0),
                ],
            ],
        },
    ];
    /// Hay lugar para dos. Si hay uno solo, va en el primero.
    pub const MODULES: Modules = Modules {
        row: Row {
            svg: svg!("laptop/ram"),
            size: (65.0, 42.0),
            corner: (111.5, 104.0),
            step: (33.0, 12.0),
        },
        balloon: ((97.0, 84.0), Side::Left),
        target: (27.0, 22.0),
        shape: &[
            (2.0, 27.0),
            (36.0, 2.0),
            (63.0, 12.0),
            (63.0, 14.0),
            (29.0, 40.0),
            (2.0, 30.0),
        ],
    };
    pub const OTHERS: [Place; 3] = [
        Place {
            kind: Kind::Wifi,
            piece: (svg!("laptop/wifi"), [93.0, 138.0, 69.0, 35.0]),
            balloon: ((95.0, 178.0), Side::Left),
            targets: &[(112.0, 153.0)],
            shapes: &[&[
                (96.0, 153.0),
                (113.0, 141.0),
                (151.0, 154.0),
                (151.0, 157.0),
                (134.0, 170.0),
                (96.0, 156.0),
            ]],
        },
        Place {
            kind: Kind::Cpu,
            piece: (svg!("laptop/cpu"), [250.0, 107.0, 184.0, 72.0]),
            balloon: ((351.0, 89.0), Side::Right),
            targets: &[(292.0, 125.0)],
            shapes: &[&[
                (253.0, 127.0),
                (276.0, 110.0),
                (279.0, 110.0),
                (318.0, 124.0),
                (319.0, 126.0),
                (315.0, 156.0),
                (295.0, 170.0),
                (256.0, 156.0),
            ]],
        },
        Place {
            kind: Kind::Graphics,
            piece: (svg!("laptop/graphics"), [195.0, 87.0, 83.0, 71.0]),
            balloon: ((267.0, 59.0), Side::Right),
            targets: &[(245.0, 108.0)],
            shapes: &[&[
                (197.0, 107.0),
                (220.0, 90.0),
                (223.0, 89.0),
                (260.0, 103.0),
                (261.0, 105.0),
                (257.0, 134.0),
                (235.0, 150.0),
                (201.0, 137.0),
            ]],
        },
    ];
    /// Va adelante de todo, pero es de «Placa madre y ventiladores».
    pub const FAN: Piece = (svg!("laptop/fan"), [325.0, 137.0, 89.0, 55.0]);
}
