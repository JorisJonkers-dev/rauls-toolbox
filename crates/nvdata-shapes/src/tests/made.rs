// SPDX-License-Identifier: GPL-3.0-only
//! Pictures of plants that code draws. No picture of a game or of a mod was looked at for them.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    dead_code,
    reason = "it draws small pictures, and the tests, the example and the benchmark each use a part of it"
)]

use nvdata_shapes::Picture;

type Point = [f64; 2];
type Colour = [f64; 3];

/// A picture with its pixels.
#[derive(Clone)]
pub struct Sheet {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Numbers that look like chance.
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub fn between(&mut self, from: f64, to: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        from + (to - from) * f64::from((self.0 >> 40) as u32) / 16_777_216.0
    }
}

impl Sheet {
    pub fn from(width: u32, height: u32, is_seen: impl Fn(u32, u32) -> bool) -> Self {
        let mut rgba = Vec::new();
        for y in 0..height {
            for x in 0..width {
                rgba.extend([120, 140, 60, if is_seen(x, y) { 255 } else { 0 }]);
            }
        }
        Self {
            width,
            height,
            rgba,
        }
    }

    pub fn empty(width: u32, height: u32) -> Self {
        Self::from(width, height, |_, _| false)
    }

    pub fn picture(&self) -> Picture<'_> {
        Picture::new(self.width, self.height, &self.rgba)
    }

    pub fn is_seen(&self, x: u32, y: u32) -> bool {
        self.rgba[((y * self.width + x) * 4 + 3) as usize] >= 128
    }

    fn dot(&mut self, at: Point, half: f64, colour: impl Fn(Point) -> Colour) {
        let range = |middle: f64, end: u32| {
            let low = (middle - half).floor().max(0.0) as u32;
            low..((middle + half).ceil().max(0.0) as u32).min(end)
        };
        for y in range(at[1], self.height) {
            for x in range(at[0], self.width) {
                let off = [f64::from(x) + 0.5 - at[0], f64::from(y) + 0.5 - at[1]];
                if off[0] * off[0] + off[1] * off[1] > half * half {
                    continue;
                }
                let pixel = ((y * self.width + x) * 4) as usize;
                let colour = colour([off[0] / half, off[1] / half]);
                for (side, value) in colour.iter().enumerate() {
                    self.rgba[pixel + side] = (value * 255.0).clamp(0.0, 255.0) as u8;
                }
                self.rgba[pixel + 3] = 255;
            }
        }
    }

    /// A blade or a branch: a bent line that is as wide as `half` says at each share of it.
    pub fn stroke(&mut self, line: [Point; 3], half: impl Fn(f64) -> f64, colour: Colour) {
        for step in 0..=600 {
            let share = f64::from(step) / 600.0;
            let at = bend(line, share);
            let half = half(share);
            let light = 0.65 + 0.45 * share;
            self.dot(at, half.max(0.5), |off| {
                // A rib in the middle, and a darker side.
                let rib = if off[0].abs() < 0.2 { 1.15 } else { 1.0 };
                colour.map(|side| side * light * rib * (1.0 - 0.18 * off[0]))
            });
        }
    }
}

fn bend([from, over, to]: [Point; 3], share: f64) -> Point {
    let rest = 1.0 - share;
    std::array::from_fn(|side| {
        from[side] * rest * rest + over[side] * 2.0 * rest * share + to[side] * share * share
    })
}

const GREEN: Colour = [0.42, 0.52, 0.20];
const DRY: Colour = [0.70, 0.60, 0.32];
const BARK: Colour = [0.42, 0.32, 0.23];

fn between(one: Colour, other: Colour, share: f64) -> Colour {
    std::array::from_fn(|side| one[side] + (other[side] - one[side]) * share)
}

/// A tuft of so many blades that stand apart at the ground.
pub fn tuft(size: u32, blades: u32, seed: u64) -> Sheet {
    let mut sheet = Sheet::empty(size, size);
    let mut dice = Dice::new(seed);
    let all = f64::from(size);
    for blade in 0..blades {
        let place = (f64::from(blade) + 0.5) / f64::from(blades) - 0.5;
        let root = all * (0.5 + place * 0.55);
        let lean = place * 0.4 + dice.between(-0.03, 0.03);
        let high = all * dice.between(0.45, 0.95);
        let line = [
            [root, all],
            [root + lean * all * 0.2, all - high * 0.6],
            [root + lean * all, all - high],
        ];
        let half = all * dice.between(0.008, 0.013);
        let colour = between(GREEN, DRY, dice.between(0.0, 1.0));
        sheet.stroke(line, |share| half * (1.0 - share * share * 0.95), colour);
    }
    sheet
}

/// A thick tuft: blades from one clump that cross each other, some of them hanging over.
pub fn thick_tuft(size: u32, blades: u32, seed: u64) -> Sheet {
    let mut sheet = Sheet::empty(size, size);
    let mut dice = Dice::new(seed);
    let all = f64::from(size);
    for _ in 0..blades {
        let place = dice.between(-0.5, 0.5);
        let root = all * (0.5 + place * 0.3);
        let lean = place * 0.75 + dice.between(-0.12, 0.12);
        let high = all * dice.between(0.35, 0.93) * (1.0 - lean.abs() * 0.5);
        let hang = if dice.between(0.0, 1.0) < 0.3 {
            0.72
        } else {
            1.0
        };
        let line = [
            [root, all],
            [root + lean * all * 0.35, all - high * 1.05],
            [root + lean * all, all - high * hang],
        ];
        let half = all * dice.between(0.009, 0.017);
        let colour = between(GREEN, DRY, dice.between(0.0, 1.0));
        sheet.stroke(line, |share| half * (1.0 - share * share * 0.92), colour);
    }
    sheet
}

/// Stems with a flower on each, that does not touch its stem.
pub fn flowers(size: u32, stems: u32, seed: u64) -> Sheet {
    let mut sheet = Sheet::empty(size, size);
    let mut dice = Dice::new(seed);
    let all = f64::from(size);
    for stem in 0..stems {
        let place = (f64::from(stem) + 0.5) / f64::from(stems) - 0.5;
        let root = all * (0.5 + place * 0.4);
        let high = all * dice.between(0.55, 0.85);
        let tip = [root + place * all * 0.35, all - high];
        let line = [[root, all], [root, all - high * 0.5], tip];
        sheet.stroke(line, |share| all * (0.011 - 0.005 * share), GREEN);
        let half = all * dice.between(0.03, 0.045);
        let middle = [tip[0], tip[1] - half * 1.5];
        sheet.dot(middle, half, |[x, y]| {
            let far = x * x + y * y;
            if far < 0.12 {
                [0.35, 0.2, 0.1]
            } else {
                [0.95, 0.8 - 0.25 * far, 0.15]
            }
        });
    }
    sheet
}

/// A stem with leaves to both sides.
pub fn twig(size: u32, leaves: u32, seed: u64) -> Sheet {
    let mut sheet = Sheet::empty(size, size);
    let mut dice = Dice::new(seed);
    let all = f64::from(size);
    let stem = [
        [all * 0.5, all],
        [all * 0.45, all * 0.5],
        [all * 0.52, all * 0.12],
    ];
    sheet.stroke(stem, |share| all * (0.014 - 0.008 * share), BARK);
    for leaf in 0..leaves {
        let share = 0.15 + 0.85 * f64::from(leaf) / f64::from(leaves.max(2) - 1);
        let from = bend(stem, share);
        let to_right = if leaf % 2 == 0 { -1.0 } else { 1.0 };
        let long = all * dice.between(0.2, 0.33) * (1.15 - share * 0.5);
        let to = [
            from[0] + to_right * long,
            from[1] - long * dice.between(0.3, 0.9),
        ];
        let over = [from[0] + to_right * long * 0.6, from[1] - long * 0.1];
        let half = long * 0.17;
        let colour = between(GREEN, DRY, dice.between(0.0, 0.35));
        sheet.stroke(
            [from, over, to],
            |share| half * 4.0 * share * (1.0 - share) + 1.0,
            colour,
        );
    }
    sheet
}

/// A maze: walls that all hang together, that never lead around and that end everywhere.
pub fn maze(size: u32) -> Sheet {
    let mut dice = Dice::new(3);
    let doors: Vec<bool> = (0..size * size / 16)
        .map(|_| dice.between(0.0, 1.0) < 0.5)
        .collect();
    Sheet::from(size, size, |x, y| match (x % 4 < 2, y % 4 < 2) {
        (true, true) => true,
        (false, false) => false,
        // From each corner there is one wall, down or to the right.
        (is_down, _) => doors[(y / 4 * (size / 4) + x / 4) as usize] == is_down,
    })
}

/// A small branch full of leaves, as it is on each card of a tree.
pub fn leaves(size: u32, seed: u64) -> Sheet {
    let mut sheet = Sheet::empty(size, size);
    let mut dice = Dice::new(seed);
    let all = f64::from(size);
    let middle = [all * 0.5, all * 0.5];
    for twig in 0..7 {
        let way = [
            [0.0, -1.0],
            [0.8, -0.6],
            [-0.8, -0.6],
            [0.95, 0.1],
            [-0.95, 0.1],
            [0.6, 0.75],
            [-0.6, 0.75],
        ][twig];
        let long = all * dice.between(0.3, 0.42);
        let to = [middle[0] + way[0] * long, middle[1] + way[1] * long];
        let line = [
            middle,
            std::array::from_fn(|at| f64::midpoint(middle[at], to[at])),
            to,
        ];
        sheet.stroke(line, |_| all * 0.008, BARK);
        for leaf in 0..7 {
            let from = bend(line, f64::from(leaf + 1) / 7.0);
            let to = [
                from[0] + all * dice.between(-0.12, 0.12),
                from[1] + all * dice.between(-0.12, 0.08),
            ];
            let over = std::array::from_fn(|at| f64::midpoint(from[at], to[at]));
            let half = all * dice.between(0.025, 0.04);
            let colour = between(GREEN, DRY, dice.between(0.0, 0.3));
            sheet.stroke(
                [from, over, to],
                |share| half * 4.0 * share * (1.0 - share) + 0.6,
                colour,
            );
        }
    }
    sheet
}

/// A whole tree: a trunk that forks, and a crown of many leaves with a few holes.
pub fn tree(size: u32, seed: u64) -> Sheet {
    let mut sheet = Sheet::empty(size, size);
    let mut dice = Dice::new(seed);
    let all = f64::from(size);
    let fork = [all * 0.48, all * 0.62];
    let trunk = [[all * 0.5, all], [all * 0.52, all * 0.8], fork];
    sheet.stroke(trunk, |share| all * (0.034 - 0.012 * share), BARK);
    for (side, high) in [(-0.27, 0.42), (0.0, 0.3), (0.25, 0.4)] {
        let to = [fork[0] + all * side, all * high];
        let over = [fork[0] + all * side * 0.4, all * 0.52];
        sheet.stroke(
            [fork, over, to],
            |share| all * (0.018 - 0.012 * share),
            BARK,
        );
    }
    for clump in 0..60 {
        let turn = f64::from(clump) / 60.0;
        let [x, y] = [dice.between(-1.0, 1.0), dice.between(-1.0, 1.0)];
        if x * x + y * y > 1.0 {
            continue;
        }
        let at = [all * (0.49 + 0.36 * x), all * (0.33 + 0.22 * y + 0.03 * x)];
        for _ in 0..26 {
            let leaf = [
                at[0] + all * dice.between(-0.08, 0.08),
                at[1] + all * dice.between(-0.06, 0.06),
            ];
            let light = 1.25 - leaf[1] / all * 0.9;
            let colour = between(GREEN, DRY, turn * 0.3).map(|side| side * light);
            sheet.dot(leaf, all * dice.between(0.008, 0.016), |off| {
                colour.map(|side| side * (1.0 - 0.2 * off[1]))
            });
        }
    }
    sheet
}

/// A tree without leaves.
pub fn bare_tree(size: u32) -> Sheet {
    let mut sheet = Sheet::empty(size, size);
    let all = f64::from(size);
    let point = |x: f64, y: f64| [all * x, all * y];
    let mut branch = |from: Point, over: Point, to: Point, half: f64| {
        sheet.stroke(
            [from, over, to],
            |share| all * half * (1.0 - 0.8 * share),
            BARK,
        );
    };
    branch(point(0.5, 1.0), point(0.53, 0.6), point(0.47, 0.08), 0.035);
    branch(
        point(0.505, 0.68),
        point(0.62, 0.52),
        point(0.82, 0.34),
        0.018,
    );
    branch(
        point(0.51, 0.55),
        point(0.36, 0.42),
        point(0.16, 0.3),
        0.016,
    );
    branch(point(0.5, 0.4), point(0.58, 0.28), point(0.7, 0.12), 0.012);
    sheet
}

/// The flat card of a picture.
pub fn card([width, height]: [f32; 2]) -> nvdata_shapes::Shape {
    let corner = |right: f32, up: f32| nvdata_shapes::Corner {
        place: [(right - 0.5) * width, up * height, 0.0],
        normal: [0.0, 0.0, 1.0],
        picture: [right, 1.0 - up],
        tint: [1.0; 3],
        from_root: up * height,
        loose: up,
        own: 0.0,
    };
    nvdata_shapes::Shape {
        corners: vec![
            corner(0.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 1.0),
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    }
}

/// How the cards of a made-up bush stand: the turn to the right as its cosine and sine, and how far each leans out.
pub const AROUND: [([f32; 2], f32); 9] = [
    ([1.0, 0.0], 0.35),
    ([0.5, 0.866], 0.45),
    ([-0.5, 0.866], 0.3),
    ([-1.0, 0.0], 0.5),
    ([-0.5, -0.866], 0.35),
    ([0.5, -0.866], 0.45),
    ([0.866, 0.5], 0.05),
    ([-0.866, 0.5], 0.0),
    ([0.0, -1.0], 0.08),
];

/// Adds a card to a bush. It stands in the middle, is turned, and leans out.
pub fn place(
    bush: &mut nvdata_shapes::Shape,
    card: &nvdata_shapes::Shape,
    [cos, sin]: [f32; 2],
    lean: f32,
) {
    let long = (1.0 + lean * lean).sqrt();
    let turned = |[x, y, z]: [f32; 3]| {
        let (y, z) = ((y - lean * z) / long, (z + lean * y) / long);
        [x * cos + z * sin, y, z * cos - x * sin]
    };
    let first = bush.corners.len() as u32;
    bush.corners
        .extend(card.corners.iter().map(|corner| nvdata_shapes::Corner {
            place: turned(corner.place),
            normal: turned(corner.normal),
            ..*corner
        }));
    let triangles = card.triangles.iter();
    bush.triangles
        .extend(triangles.map(|triangle| triangle.map(|corner| corner + first)));
}

/// A tree whose leaves begin at the ground.
pub fn fir(size: u32) -> Sheet {
    let mut sheet = Sheet::empty(size, size);
    let mut dice = Dice::new(3);
    let all = f64::from(size);
    for _ in 0..1500 {
        let down = dice.between(0.05, 0.98);
        let half = down * 0.33 * (0.75 + 0.25 * (down * 9.0).fract());
        let at = [all * (0.5 + dice.between(-half, half)), all * down];
        let light = 1.2 - 0.6 * down;
        sheet.dot(at, all * 0.013, |[_, y]| {
            GREEN.map(|side| side * light * (1.0 - 0.2 * y))
        });
    }
    sheet
}
