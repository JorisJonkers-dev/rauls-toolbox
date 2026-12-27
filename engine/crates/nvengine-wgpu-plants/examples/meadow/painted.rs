// SPDX-License-Identifier: GPL-3.0-only

//! Grass, flowers and trees, painted by code: their pictures and the models of the tufts.

use std::f32::consts::{PI, TAU};

use bevy::math::{FloatExt, Vec2, Vec3};
use nvdata_nif::model::{Alpha, AlphaTest, Model, ModelPart};
use nvdata_testkit::dds::{Layout, masked_file};

/// A file of the archive: its path and its bytes.
pub type File = (String, Vec<u8>);

/// The picture of all trees. It has two rows of two.
pub const TREES: &str = "textures/made/meadow/trees.dds";

/// How many pixels a picture has along each side: that of a tuft, and that of all trees.
const TUFT: u32 = 512;
const ATLAS: u32 = 2048;

/// Numbers from 0 to 1 that look like chance and are always the same.
pub struct Chance(pub u32);

impl Chance {
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(0x9e37_79b1).wrapping_add(0x7f4a_7c15);
        let mixed = (self.0 ^ (self.0 >> 15)).wrapping_mul(0x85eb_ca77);
        let [.., high, low] = (mixed ^ (mixed >> 13)).to_le_bytes();
        f32::from(u16::from_le_bytes([high, low])) / f32::from(u16::MAX)
    }

    pub fn between(&mut self, from: f32, to: f32) -> f32 {
        from.lerp(to, self.next())
    }
}

/// A picture that is being painted. Places on it go from 0 to 1, to the right and up.
struct Canvas {
    side: u32,
    pixels: Vec<[f32; 4]>,
}

impl Canvas {
    /// Nothing is on it. Where nothing comes it has this colour, so that no edge has a rim.
    fn new(side: u32, rim: Vec3) -> Self {
        let pixels = vec![rim.extend(0.0).to_array(); (side * side) as usize];
        Self { side, pixels }
    }

    /// A stroke with round ends, with a width and a colour that change along the way.
    fn stroke(&mut self, way: impl Fn(f32) -> Vec2, width: [f32; 2], colour: impl Fn(f32) -> Vec3) {
        #[expect(clippy::cast_precision_loss, reason = "a picture is small")]
        let side = self.side as f32;
        let steps = (way(0.0).distance(way(1.0)) * side * 1.4).ceil().max(4.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a few steps"
        )]
        let count = steps as u32;
        for step in 0..=count {
            #[expect(clippy::cast_precision_loss, reason = "a few steps")]
            let share = step as f32 / count as f32;
            let radius = (width[0].lerp(width[1], share) * 0.5 * side).max(0.55);
            self.dot(way(share), radius, colour(share));
        }
    }

    /// A round spot, whose radius is in pixels.
    fn dot(&mut self, at: Vec2, radius: f32, colour: Vec3) {
        #[expect(clippy::cast_precision_loss, reason = "a picture is small")]
        let side = self.side as f32;
        let middle = Vec2::new(at.x, 1.0 - at.y) * side;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "within the picture"
        )]
        let pixel = |at: f32| at.clamp(0.0, side - 1.0) as u32;
        for y in pixel(middle.y - radius - 1.0)..=pixel(middle.y + radius + 1.0) {
            for x in pixel(middle.x - radius - 1.0)..=pixel(middle.x + radius + 1.0) {
                #[expect(clippy::cast_precision_loss, reason = "a picture is small")]
                let here = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let covers = (radius + 0.5 - here.distance(middle)).clamp(0.0, 1.0);
                if covers <= 0.0 {
                    continue;
                }
                let pixel = &mut self.pixels[(y * self.side + x) as usize];
                let [r, g, b, alpha] = *pixel;
                let before = Vec3::new(r, g, b);
                // On an empty pixel the colour is there at once, and only the alpha says how much of it is covered.
                let share = covers / (covers + alpha * (1.0 - covers));
                let mixed = before.lerp(colour, share);
                *pixel = mixed.extend(covers + alpha * (1.0 - covers)).to_array();
            }
        }
    }

    /// The half of it along each side. What is covered counts, and what is not covered does not.
    fn smaller(&self) -> Self {
        let side = self.side / 2;
        let at = |x: u32, y: u32| self.pixels[(y * self.side + x) as usize];
        let pixels = (0..side * side).map(|n| {
            let (x, y) = (n % side * 2, n / side * 2);
            let four = [at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1)];
            let weight: f32 = four.iter().map(|one| one[3] + 0.001).sum();
            let mixed = |part: usize| {
                let sum = four.iter().map(|one| one[part] * (one[3] + 0.001));
                sum.sum::<f32>() / weight
            };
            let alpha = four.iter().map(|one| one[3]).sum::<f32>() / 4.0;
            [mixed(0), mixed(1), mixed(2), alpha]
        });
        Self {
            side,
            pixels: pixels.collect(),
        }
    }

    /// The file with all its smaller copies.
    fn file(self, path: &str) -> File {
        let count = self.side.ilog2() + 1;
        let mut levels = vec![self];
        while levels.len() < count as usize {
            let next = levels[levels.len() - 1].smaller();
            levels.push(next);
        }
        let side = levels[0].side;
        let bytes = masked_file(side, side, count, &Layout::ARGB8888, |level, x, y| {
            let canvas = &levels[level as usize];
            let [r, g, b, alpha] = canvas.pixels[(y * canvas.side + x) as usize];
            let byte = |part: f32| {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "it is from 0 to 255"
                )]
                let byte = (part.clamp(0.0, 1.0) * 255.0).round() as u8;
                byte
            };
            u32::from_be_bytes([alpha, r, g, b].map(byte))
        });
        (path.to_owned(), bytes)
    }
}

/// How a tuft looks.
pub struct Blades {
    pub name: &'static str,
    /// How wide and how high its cards are, in metres.
    pub size: Vec2,
    /// How many blades a card has.
    pub count: u16,
    /// How wide a blade is, as a part of the card.
    pub width: f32,
    /// How far a blade hangs over.
    pub hangs: f32,
    /// The colour at the root and at the tip.
    pub colours: [Vec3; 2],
    /// The colour of the flowers, when it has some, and how many.
    pub flowers: Option<(Vec3, u16)>,
}

impl Blades {
    pub fn files(&self, seed: u32) -> [File; 2] {
        [self.picture(seed), self.model()]
    }

    fn picture(&self, seed: u32) -> File {
        let mut chance = Chance(seed);
        let [root, tip] = self.colours;
        let mut canvas = Canvas::new(TUFT, root.lerp(tip, 0.6));
        for _ in 0..self.count {
            let foot = chance.between(0.06, 0.94);
            // Those in the middle are the highest, so a tuft is round.
            let round = 1.0 - (foot * 2.0 - 1.0).abs().powi(2) * 0.45;
            let high = chance.between(0.35, 0.97) * round;
            let over = chance.between(-1.0, 1.0) * self.hangs + (foot - 0.5) * 0.35;
            let own = chance.between(0.72, 1.18);
            let dry = chance.between(0.0, 1.0).powi(3);
            let width = self.width * chance.between(0.6, 1.25);
            canvas.stroke(
                |t| {
                    let x = foot + over * high * t * t;
                    Vec2::new(x.clamp(0.01, 0.99), high * (t - 0.18 * self.hangs * t * t))
                },
                [width, width * 0.12],
                |t| {
                    let colour = root.lerp(tip, t.powf(0.8));
                    let straw = Vec3::new(0.80, 0.70, 0.45) * (0.55 + 0.45 * t);
                    colour.lerp(straw, dry * 0.8) * own
                },
            );
        }
        if let Some((colour, count)) = self.flowers {
            for _ in 0..count {
                let foot = chance.between(0.15, 0.85);
                let high = chance.between(0.55, 0.92);
                let head = Vec2::new(foot + chance.between(-0.12, 0.12), high);
                canvas.stroke(
                    |t| Vec2::new(foot.lerp(head.x, t * t), high * t),
                    [0.008, 0.005],
                    |t| root.lerp(tip, t),
                );
                let own = chance.between(0.85, 1.1);
                for petal in 0..7_u8 {
                    let angle = f32::from(petal) / 7.0 * TAU;
                    // Seen from the side a flower is flat.
                    let to = Vec2::new(angle.cos() * 0.030, angle.sin() * 0.016);
                    canvas.stroke(
                        |t| head + to * t,
                        [0.012, 0.014],
                        |t| colour * own * (0.8 + 0.2 * t),
                    );
                }
                canvas.stroke(
                    |t| head + Vec2::Y * 0.004 * t,
                    [0.014; 2],
                    |_| Vec3::new(0.55, 0.38, 0.10),
                );
            }
        }
        canvas.file(&format!("textures/made/meadow/{}.dds", self.name))
    }

    /// Three cards that cross each other, each with some rows, so that they bend.
    fn model(&self) -> File {
        const ROWS: u8 = 4;
        let mut part = ModelPart {
            textures: vec![format!("textures\\made\\meadow\\{}.dds", self.name)],
            double_sided: true,
            // Drawn is what has more alpha than this.
            alpha: Alpha {
                blend: false,
                test: Some(AlphaTest {
                    function: 4,
                    threshold: 110,
                }),
            },
            ..ModelPart::default()
        };
        let (mut normals, mut uv) = (Vec::new(), Vec::new());
        for card in 0..3_u8 {
            let angle = f32::from(card) * PI / 3.0 + 0.2;
            let along = Vec2::from_angle(angle);
            let aside = along.perp() * 0.09 * (f32::from(card) - 1.0);
            let first = u16::try_from(part.positions.len()).expect("a tuft is small");
            for row in 0..=ROWS {
                let up = f32::from(row) / f32::from(ROWS);
                for right in [0.0, 1.0] {
                    let at = (along * (right - 0.5) * self.size.x + aside) * 70.0;
                    // Its lowest part is in the ground, so nobody sees where the card ends.
                    let high = up * self.size.y - 0.07;
                    part.positions.push([at.x, at.y, high * 70.0]);
                    normals.push([along.perp().x, along.perp().y, 0.0]);
                    // Every second one is seen in a mirror, so that they do not look the same.
                    let across = if card == 1 { 1.0 - right } else { right };
                    uv.push([across, 1.0 - up]);
                }
            }
            for row in 0..u16::from(ROWS) {
                let low = first + row * 2;
                part.triangles
                    .extend([[low, low + 1, low + 3], [low, low + 3, low + 2]]);
            }
        }
        part.normals = Some(normals);
        part.uv = Some(uv);
        let model = Model {
            parts: vec![part],
            left_out: Vec::new(),
        };
        let file = model.to_file().and_then(|file| file.write());
        let bytes = file.expect("the model is sound");
        (format!("meshes/made/meadow/{}.nif", self.name), bytes)
    }
}

/// How a tree looks.
struct Crown {
    /// The corner of its part of the picture: to the right and up.
    corner: Vec2,
    seed: u32,
    /// How far up the first branch is.
    trunk: f32,
    /// How far the branches stand away from the way on.
    spread: f32,
    /// How many leaves a twig has, and how large they are.
    leaves: (u16, f32),
    colours: [Vec3; 2],
}

/// The trees: two broad ones, a slim one and one that is almost bare.
pub fn trees() -> File {
    let crowns = [
        Crown {
            corner: Vec2::new(0.0, 0.5),
            seed: 7,
            trunk: 0.15,
            spread: 0.62,
            leaves: (20, 0.0034),
            colours: [Vec3::new(0.16, 0.22, 0.08), Vec3::new(0.50, 0.55, 0.22)],
        },
        Crown {
            corner: Vec2::new(0.5, 0.5),
            seed: 23,
            trunk: 0.17,
            spread: 0.52,
            leaves: (18, 0.0034),
            colours: [Vec3::new(0.24, 0.22, 0.07), Vec3::new(0.70, 0.58, 0.20)],
        },
        Crown {
            corner: Vec2::new(0.0, 0.0),
            seed: 41,
            trunk: 0.16,
            spread: 0.30,
            leaves: (24, 0.0030),
            colours: [Vec3::new(0.12, 0.18, 0.09), Vec3::new(0.34, 0.42, 0.22)],
        },
        Crown {
            corner: Vec2::new(0.5, 0.0),
            seed: 58,
            trunk: 0.16,
            spread: 0.55,
            leaves: (2, 0.0030),
            colours: [Vec3::new(0.30, 0.24, 0.12), Vec3::new(0.58, 0.48, 0.25)],
        },
    ];
    let mut canvas = Canvas::new(ATLAS, Vec3::new(0.30, 0.32, 0.14));
    for crown in crowns {
        let mut chance = Chance(crown.seed);
        let mut twigs = Vec::new();
        // The round end of the trunk must not reach into the picture below.
        let foot = Vec2::new(0.5, 0.035);
        crown.branch(
            &mut canvas,
            &mut chance,
            foot,
            Vec2::Y,
            crown.trunk,
            0,
            &mut twigs,
        );
        // The leaves of the back come first and are darker.
        for layer in 0..3_u8 {
            for twig in &twigs {
                // Here and there one looks through it.
                if chance.next() < 0.22 {
                    continue;
                }
                crown.leaves(&mut canvas, &mut chance, *twig, f32::from(layer) / 2.0);
            }
        }
    }
    canvas.file(TREES)
}

impl Crown {
    /// From a place on the picture of the tree to one on that of all trees.
    fn on(&self, at: Vec2) -> Vec2 {
        self.corner + at.clamp(Vec2::splat(0.006), Vec2::splat(0.994)) * 0.5
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "a branch has a place, a way and a length"
    )]
    fn branch(
        &self,
        canvas: &mut Canvas,
        chance: &mut Chance,
        from: Vec2,
        way: Vec2,
        long: f32,
        order: u8,
        twigs: &mut Vec<Vec2>,
    ) {
        let bow = chance.between(-0.18, 0.18);
        let to = from + (way + way.perp() * bow * 0.5).normalize() * long;
        let thick = 0.017 * 0.64_f32.powi(order.into());
        canvas.stroke(
            |t| self.on(from.lerp(to, t) + way.perp() * bow * long * t * (1.0 - t)),
            [thick, thick * 0.66],
            |t| Vec3::new(0.30, 0.24, 0.17) * (0.8 + 0.25 * t),
        );
        if order >= 3 {
            twigs.push(to);
            twigs.push(from.midpoint(to));
        }
        if order >= 6 {
            return;
        }
        let count = if order == 0 { 4 } else { 2 };
        for number in 0..count {
            let side = if number % 2 == 0 { 1.0 } else { -1.0 };
            let turn = side * self.spread * chance.between(0.55, 1.25);
            // Every branch looks for the light.
            let way = (Vec2::from_angle(turn).rotate(way) + Vec2::Y * 0.12).normalize();
            // Some are much longer than others, so the outline of the crown is no circle.
            let long = long * chance.between(0.58, 1.02);
            self.branch(canvas, chance, to, way, long, order + 1, twigs);
        }
        if order == 0 {
            // The trunk goes on.
            self.branch(canvas, chance, to, Vec2::Y, long * 0.95, order + 1, twigs);
        }
    }

    /// The leaves around a twig, from the back (0) to the front (1).
    fn leaves(&self, canvas: &mut Canvas, chance: &mut Chance, twig: Vec2, layer: f32) {
        let (count, size) = self.leaves;
        let [dark, light] = self.colours;
        for _ in 0..count {
            let angle = chance.between(0.0, TAU);
            let away = chance.next().sqrt() * 0.046;
            let at = twig + Vec2::from_angle(angle) * away;
            // More light falls on the upper side of each twig and on the upper part of the crown.
            let lit = 0.25 + 0.35 * layer + 5.0 * (at.y - twig.y) + 0.25 * (twig.y - 0.5);
            let colour = dark.lerp(light, (lit + chance.between(-0.2, 0.2)).clamp(0.0, 1.0));
            let long = Vec2::from_angle(chance.between(0.0, TAU)) * size * 2.2;
            canvas.stroke(
                |t| self.on(at + long * t),
                [size * 0.9, size * 0.4],
                |_| colour,
            );
        }
    }
}
