// SPDX-License-Identifier: GPL-3.0-only

//! Hair, brows and beards. A thin shell lies close on the skull and frays out at the hairline. Cards of hairs grow from it:
//! each begins at a root, goes where the hair is combed, falls, and stays outside of the skull.

use std::collections::BTreeMap;

use super::body::{Cut, Human};
use super::maths::{
    Chance, Quat, V3, add, cross, dab, dot, long, mix, mix3, noise, plus, smooth, sub, times, unit,
};
use super::mesh::Source;
use super::sheet::{Marks, byte};
use super::skin::{EARS, Features, INSIDE, Skin, brow_line};
use super::strands::strip;
use super::thin::thin;
use crate::kit::{Material, Part, State, Surface};

/// How somebody wears the hair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// A parting on the left, short at the sides.
    Parted,
    /// Combed back over the head, with some length.
    Back,
    /// Cut to a finger's width all over.
    Crew,
    /// What is left around a bald head.
    Ring,
    /// To the jaw, with waves, parted on the side.
    Waves,
    /// Drawn back into a knot.
    Knot,
    /// Down to the shoulders and loose.
    Loose,
    /// Short tight curls.
    Curls,
    /// A moustache alone.
    Moustache,
    /// A beard as long as a finger is wide.
    Short,
    /// A full beard.
    Full,
    /// The brows of a man.
    Brows,
    /// The brows of a woman.
    ThinBrows,
}

/// The pieces with their styles: eight kinds of hair, three beards, and two pairs of brows.
pub const PIECES: [(&str, Style); 13] = [
    ("hair_parted", Style::Parted),
    ("hair_back", Style::Back),
    ("hair_crew", Style::Crew),
    ("hair_ring", Style::Ring),
    ("hair_waves", Style::Waves),
    ("hair_knot", Style::Knot),
    ("hair_loose", Style::Loose),
    ("hair_curls", Style::Curls),
    ("beard_moustache", Style::Moustache),
    ("beard_short", Style::Short),
    ("beard_full", Style::Full),
    ("brows_strong", Style::Brows),
    ("brows_thin", Style::ThinBrows),
];

/// The numbers of a style.
struct Cuts {
    cards: usize,
    /// How long the hair is at the sides and on the top, in metres.
    long: [f32; 2],
    /// How wide a card is.
    wide: f32,
    /// How many pieces a card has along its way.
    steps: usize,
    /// How steeply the hair leaves the skull.
    rise: f32,
    /// How thick it lies on the sides and on the top. 0: it stands as it grows.
    thick: [f32; 2],
    /// How strongly it falls.
    falls: f32,
    /// How much it waves, and how long a wave is.
    waves: [f32; 2],
    /// Which strips of the picture it takes, from the densest on.
    strips: [u8; 2],
}

impl Style {
    /// Whether it takes the sheet of curls.
    pub fn curled(self) -> bool {
        self == Self::Curls
    }

    /// How high each shell stands over the skin, in metres, and how much of it is hair. Hair that is cut short is as thick
    /// as it is long, and one shell alone would look painted on.
    const fn shells(self) -> &'static [(f32, f32)] {
        match self {
            Self::Brows | Self::ThinBrows => &[],
            Self::Curls => &[(0.0016, 1.0), (0.0060, 0.80), (0.0095, 0.45)],
            Self::Crew => &[(0.0014, 1.0), (0.0046, 0.62)],
            Self::Short => &[(0.0012, 0.66), (0.0034, 0.45)],
            Self::Moustache => &[(0.0007, 0.65)],
            Self::Full => &[(0.0007, 0.85)],
            _ => &[(0.0016, 1.0)],
        }
    }

    /// Whether it grows on the head, and not in the face.
    pub fn on_the_head(self) -> bool {
        !matches!(
            self,
            Self::Moustache | Self::Short | Self::Full | Self::Brows | Self::ThinBrows
        )
    }

    #[rustfmt::skip]
    fn cuts(self) -> Cuts {
        let cuts = |cards, long, wide, steps, rise, thick, falls, waves, strips| Cuts { cards, long, wide, steps, rise, thick, falls, waves, strips };
        match self {
            Self::Parted => cuts(270, [0.030, 0.085], 0.0125, 4, 0.12, [0.0045, 0.0090], 0.16, [0.0, 1.0], [1, 6]),
            Self::Back => cuts(205, [0.055, 0.125], 0.0130, 4, 0.12, [0.0050, 0.0095], 0.10, [0.0, 1.0], [0, 5]),
            Self::Crew => cuts(420, [0.008, 0.014], 0.010, 1, 1.00, [0.0, 0.0], 0.0, [0.0, 1.0], [4, 7]),
            Self::Ring => cuts(190, [0.034, 0.030], 0.012, 3, 0.12, [0.0045, 0.0045], 0.45, [0.0, 1.0], [3, 7]),
            Self::Waves => cuts(158, [0.140, 0.205], 0.0165, 7, 0.18, [0.0095, 0.0100], 0.50, [0.0060, 0.066], [0, 5]),
            Self::Knot => cuts(220, [0.110, 0.165], 0.0140, 5, 0.06, [0.0040, 0.0070], 0.02, [0.0, 1.0], [0, 5]),
            Self::Loose => cuts(158, [0.190, 0.270], 0.0175, 7, 0.14, [0.0090, 0.0100], 0.80, [0.0020, 0.110], [0, 5]),
            Self::Curls => cuts(380, [0.017, 0.021], 0.0125, 2, 0.0, [0.0, 0.0], 0.0, [0.0, 1.0], [2, 6]),
            Self::Moustache => cuts(100, [0.016, 0.016], 0.0065, 3, 0.30, [0.0035, 0.0035], 0.30, [0.0, 1.0], [4, 8]),
            Self::Short => cuts(200, [0.011, 0.011], 0.0085, 1, 0.45, [0.0, 0.0], 0.35, [0.0, 1.0], [5, 8]),
            Self::Full => cuts(180, [0.045, 0.045], 0.0145, 3, 0.55, [0.0, 0.0], 0.55, [0.0020, 0.030], [2, 7]),
            Self::Brows => cuts(120, [0.0110, 0.0110], 0.0040, 1, 0.20, [0.0, 0.0], 0.0, [0.0, 1.0], [5, 8]),
            Self::ThinBrows => cuts(100, [0.0095, 0.0095], 0.0030, 1, 0.16, [0.0, 0.0], 0.0, [0.0, 1.0], [5, 8]),
        }
    }
}

/// One card before it is laid.
struct Card {
    number: usize,
    /// From 0, on the skull, to 1, the outermost. The inner ones are drawn first.
    layer: f32,
    root: V3,
    faces: V3,
    /// Under a hat.
    flat: bool,
}

/// What a barber sees.
pub struct Barber<'a> {
    human: &'a Human,
    marks: &'a [Marks],
    skin: Skin,
    /// The middle of the skull.
    skull: V3,
    /// The points of the head and of the shoulders below it, which hair does not go into.
    near: Vec<u32>,
    /// The triangles of the skin of the head.
    faces: Vec<[u32; 3]>,
    /// The middle of a knot at the back of the head.
    knot: V3,
}

impl<'a> Barber<'a> {
    /// For the head of this human.
    pub fn new(source: &Source, human: &'a Human, marks: &'a [Marks], skin: Skin) -> Self {
        let head = human.cuts.get(&Cut::Head).map_or(&[][..], Vec::as_slice);
        let mut faces = Vec::new();
        for face in head {
            let [a, b, c, d] = face.map(|[point, _]| point);
            faces.extend([[a, b, c], [a, c, d]]);
        }
        faces.retain(|face| {
            face.iter()
                .all(|point| marks[*point as usize][INSIDE] < 0.5)
        });
        let low = skin.face.chin[1] - 0.16;
        let mut near = source.points_of("body");
        near.retain(|point| {
            let at = human.at[*point as usize];
            at[1] > low && at[0].abs() < 0.2 && marks[*point as usize][INSIDE] < 0.5
        });
        let face = skin.face;
        let skull = [0.0, face.eye[1] + 0.028, face.head[2] + 0.012];
        let mut barber = Self {
            human,
            marks,
            skin,
            skull,
            near,
            faces,
            knot: skull,
        };
        // It lies on the skull, a little above the middle of its back.
        let behind = barber.nearest(add(skull, [0.0, 0.020, 0.20])) as usize;
        let lies = plus(human.at[behind], human.normals[behind], 0.020);
        barber.knot = [0.0, lies[1], lies[2]];
        barber
    }

    fn face(&self) -> Features {
        self.skin.face
    }

    /// How dense the hair of a style is there, from 0 to 1.
    fn grows(&self, style: Style, at: V3, faces: V3) -> f32 {
        let face = self.face();
        let side = at[0].abs();
        let front = smooth(0.15, -0.35, faces[2]);
        match style {
            Style::Short | Style::Full => {
                let all = self.skin.beard([side, at[1], at[2]], front);
                let lip = smooth(0.0030, 0.0065, self.skin.beside_the_lips(side, at[1]));
                let ear = smooth(0.1, 0.0, self.marks[self.nearest(at) as usize][EARS]);
                return all * lip * ear;
            }
            Style::Moustache => {
                let high = smooth(face.nose[1] - 0.009, face.nose[1] - 0.013, at[1]);
                let low = smooth(face.mouth[1] - 0.002, face.mouth[1] + 0.003, at[1]);
                let wide = smooth(face.mouth[0] + 0.006, face.mouth[0] - 0.003, side);
                return high
                    * low
                    * wide
                    * front
                    * smooth(0.0030, 0.0055, self.skin.beside_the_lips(side, at[1]));
            }
            Style::Brows | Style::ThinBrows => return 0.0,
            _ => {}
        }
        // The hairline: high in the middle of the forehead and higher at its corners, down in front of the ear, close over
        // the ear, down behind it, and across the nape.
        let edge = 0.0030 * noise(times(at, 130.0), 501) + 0.0045 * noise(times(at, 45.0), 502);
        let high = at[1] - face.eye[1];
        let [ear_front, ear_back, ear_top, ear_low] = face.ear;
        let (over, below) = (ear_top - face.eye[1], ear_low - face.eye[1]);
        let recede = if self.skin.female { 0.001 } else { 0.007 };
        let forehead =
            0.060 + recede * dab((side - 0.036) / 0.024) - 0.0015 * smooth(0.020, 0.0, side);
        let burns = if self.skin.female { -0.004 } else { -0.022 };
        let mut line = mix(
            forehead,
            burns,
            smooth(ear_front - 0.036, ear_front - 0.012, at[2]),
        );
        line = mix(
            line,
            over + 0.006,
            smooth(ear_front - 0.004, ear_front + 0.004, at[2]),
        );
        line = mix(
            line,
            below + 0.006,
            smooth(ear_back + 0.002, ear_back + 0.016, at[2]),
        );
        line = mix(
            line,
            below - 0.034,
            smooth(ear_back + 0.012, ear_back + 0.058, at[2]),
        );
        let ear = smooth(0.25, 0.0, self.marks[self.nearest(at) as usize][EARS]);
        let grows = smooth(-0.003, 0.013, high - line + edge) * ear;
        match style {
            Style::Ring => {
                // What is left lies like a wreath, a little higher at the back.
                let back = smooth(ear_front - 0.02, ear_back + 0.05, at[2]);
                let crown = mix(0.030, 0.046, back);
                grows * smooth(crown + 0.016, crown - 0.012, high + 2.0 * edge)
            }
            _ => grows,
        }
    }

    fn nearest(&self, at: V3) -> u32 {
        let far = |point: u32| {
            let way = sub(self.human.at[point as usize], at);
            dot(way, way)
        };
        let best = self.near.iter().map(|point| (*point, far(*point)));
        best.fold((0, f32::MAX), |a, b| if b.1 < a.1 { b } else { a })
            .0
    }

    /// The way in which the hair is combed there, along the skull.
    fn combed(&self, style: Style, at: V3, faces: V3) -> V3 {
        let from = sub(at, self.skull);
        let side = if from[0] < 0.0 { -1.0 } else { 1.0 };
        if style == Style::Loose && at[1] < self.face().ear[3] {
            // Below the ears it hangs free, whatever is beside it.
            return unit([-0.05 * side, -1.0, 0.06]);
        }
        let way = match style {
            Style::Parted => {
                // From the parting on the left to both sides, and to the front on the top.
                let parting = -0.034;
                let away = if at[0] < parting { -1.0 } else { 1.0 };
                let top = smooth(0.35, 0.75, faces[1]);
                mix3([0.0, -1.0, 0.35], [away, 0.05, -0.25], top)
            }
            Style::Back | Style::Knot => {
                let top = smooth(-0.2, 0.7, faces[1]);
                mix3([0.0, -0.28, 1.0], [0.0, 0.0, 1.0], top)
            }
            Style::Crew | Style::Curls => {
                let crown = add(self.skull, [0.0, 0.09, 0.045]);
                plus(sub(at, crown), [0.0, -0.02, 0.0], 1.0)
            }
            Style::Ring => [0.0, -0.75, 0.75],
            Style::Waves | Style::Loose => {
                let parting = if style == Style::Waves { 0.030 } else { 0.004 };
                let away = if at[0] < parting { -1.0 } else { 1.0 };
                // At the forehead it goes to the side, too, and not into the face.
                let top = smooth(0.25, 0.8, faces[1]).max(smooth(-0.2, -0.6, faces[2]));
                mix3([0.10 * side, -1.0, 0.32], [away, 0.0, 0.55], top)
            }
            Style::Moustache => [1.4 * side * smooth(0.0, 0.006, at[0].abs()), -0.75, 0.1],
            Style::Short | Style::Full => [0.12 * side, -1.0, -0.10],
            Style::Brows | Style::ThinBrows => [side, 0.35, 0.0],
        };
        unit(plus(way, faces, -dot(way, faces)))
    }

    /// How far a point is outside of the skin that is nearest to it, and where that looks.
    fn over(&self, at: V3) -> (f32, V3) {
        let near = self.nearest(at) as usize;
        let faces = self.human.normals[near];
        (dot(sub(at, self.human.at[near]), faces), faces)
    }

    /// Where a card goes on that would come to a place: outside of the skin, as thick on it as the style says, and beside
    /// the face. Below the ears long hair hangs free.
    fn lies(&self, style: Style, mut at: V3, thick: f32, least: f32) -> (V3, V3) {
        let face = self.face();
        if matches!(style, Style::Waves | Style::Loose) {
            let beside = 0.060
                * smooth(0.062, 0.034, at[1] - face.eye[1])
                * smooth(face.eye[2] + 0.062, face.eye[2] + 0.036, at[2]);
            if at[0].abs() < beside {
                at[0] = if at[0] < 0.0 { -beside } else { beside };
            }
        }
        let (far, faces) = self.over(at);
        if far < least {
            at = plus(at, faces, least - far);
        } else if thick > 0.0 && far > thick {
            let holds = smooth(face.ear[3] - 0.012, face.ear[3] + 0.012, at[1]);
            at = plus(at, faces, (thick - far) * 0.85 * holds);
        }
        (at, faces)
    }

    /// The hair of a style. Under a hat it lies flat, and there is none above the band.
    pub fn cut(&self, style: Style, under_a_hat: bool) -> Part {
        let mut part = Part::new(Surface::new(Material::Wool, State::Kept));
        let mut chance = Chance::new(500 + style as u32);
        for (number, shell) in style.shells().iter().enumerate() {
            let mut one = Part::new(part.surface);
            self.shell(style, under_a_hat, number, *shell, &mut one);
            let most = match style {
                Style::Curls => [640, 480, 350],
                style if style.on_the_head() => [760, 420, 0],
                // With fewer it would sink into the chin.
                _ => [1100, 320, 0],
            };
            let one = joined(&one);
            let (one, _) = thin(&one, most[number], |point| {
                let at = one.at[point];
                // The edge of the hair is where one looks.
                let near = self.nearest(at) as usize;
                let dense = self.grows(style, at, self.human.normals[near]);
                1.0 + 60.0 * dense * (1.0 - dense)
            });
            part.append(&one);
        }
        let roots = self.roots(style, style.cuts().cards, &mut chance);
        #[allow(clippy::cast_precision_loss, reason = "a few hundred cards")]
        let all = roots.len() as f32;
        for (number, (root, faces)) in roots.into_iter().enumerate() {
            let high = root[1] - self.face().eye[1];
            if under_a_hat && style.on_the_head() && high > 0.045 {
                continue;
            }
            #[allow(clippy::cast_precision_loss, reason = "a few hundred cards")]
            let layer = (number as f32 + 0.5) / all;
            let card = Card {
                number,
                layer,
                root,
                faces,
                flat: under_a_hat,
            };
            self.card(style, &card, &mut chance, &mut part);
        }
        if style == Style::Knot && !under_a_hat {
            self.knot(&mut chance, &mut part);
        }
        part
    }

    /// Roots strewn over the skin, as many as asked for, and closer where the hair is denser.
    fn roots(&self, style: Style, count: usize, chance: &mut Chance) -> Vec<(V3, V3)> {
        if matches!(style, Style::Brows | Style::ThinBrows) {
            return self.brow_roots(style, count, chance);
        }
        let at = |point: u32| self.human.at[point as usize];
        let looks = |point: u32| self.human.normals[point as usize];
        let mut sum = 0.0;
        let mut sums = Vec::with_capacity(self.faces.len());
        for [a, b, c] in &self.faces {
            let middle = times(add(add(at(*a), at(*b)), at(*c)), 1.0 / 3.0);
            let area = long(cross(sub(at(*b), at(*a)), sub(at(*c), at(*a))));
            let grows = self.grows(style, middle, looks(*a));
            sum += area * grows;
            sums.push(sum);
        }
        if sum <= 0.0 {
            return Vec::new();
        }
        let mut roots: Vec<(V3, V3)> = Vec::with_capacity(count);
        #[allow(clippy::cast_precision_loss, reason = "a few hundred cards")]
        let apart = (sum * 0.5 / count as f32).sqrt() * 0.80;
        let mut tries = 0;
        while roots.len() < count && tries < count * 40 {
            tries += 1;
            let here = chance.any() * sum;
            let face = sums.partition_point(|one| *one < here).min(sums.len() - 1);
            let [a, b, c] = self.faces[face];
            let (mut s, mut t) = (chance.any(), chance.any());
            if s + t > 1.0 {
                (s, t) = (1.0 - s, 1.0 - t);
            }
            let of = |a: V3, b: V3, c: V3| plus(plus(times(a, 1.0 - s - t), b, s), c, t);
            let root = of(at(a), at(b), at(c));
            // None right beside another one, or the skin would show elsewhere.
            #[allow(clippy::cast_precision_loss, reason = "a few thousand tries")]
            let room = apart * (1.0 - tries as f32 / (count as f32 * 40.0));
            if roots
                .iter()
                .any(|(other, _)| long(sub(*other, root)) < room)
            {
                continue;
            }
            roots.push((root, unit(of(looks(a), looks(b), looks(c)))));
        }
        roots
    }

    fn brow_roots(&self, style: Style, count: usize, chance: &mut Chance) -> Vec<(V3, V3)> {
        let face = self.face();
        let line = brow_line(&face);
        let high = if style == Style::Brows {
            0.0032
        } else {
            0.0017
        };
        let mut roots = Vec::new();
        for number in 0..count {
            let side = if number % 2 == 0 { -1.0 } else { 1.0 };
            #[allow(clippy::cast_precision_loss, reason = "a brow has few cards")]
            let along = ((number / 2) as f32 + chance.any()) / (count / 2) as f32 * 0.93;
            let part = along * 3.0;
            let first = if part < 1.0 {
                0
            } else if part < 2.0 {
                1
            } else {
                2
            };
            #[allow(clippy::cast_precision_loss, reason = "one of 0, 1 and 2")]
            let rest = part - first as f32;
            let middle = [0, 1].map(|n| mix(line[first][n], line[first + 1][n], rest));
            let off = chance.between(-1.0, 1.0)
                * high
                * mix(1.0, 0.45, along)
                * mix(0.55, 1.0, smooth(0.0, 0.2, along));
            let place = [middle[0] * side, middle[1] + off - 0.0015];
            // The skin there: the nearest point of the front of the head.
            let far = |point: u32| {
                let at = self.human.at[point as usize];
                let front = self.human.normals[point as usize][2] < -0.1;
                let away = (at[0] - place[0]).powi(2) + (at[1] - place[1]).powi(2);
                if front && at[2] < face.head[2] - 0.03 {
                    away
                } else {
                    f32::MAX
                }
            };
            let mut best: Vec<(f32, u32)> = self.near.iter().map(|p| (far(*p), *p)).collect();
            best.sort_by(|a, b| a.0.total_cmp(&b.0));
            let three = &best[..best.len().min(3)];
            let all: f32 = three.iter().map(|(far, _)| 1.0 / (far + 1e-8)).sum();
            let mean = |of: &dyn Fn(usize) -> V3| {
                three.iter().fold([0.0; 3], |sum, (far, point)| {
                    plus(sum, of(*point as usize), 1.0 / (far + 1e-8) / all)
                })
            };
            let skin = mean(&|point| self.human.at[point]);
            let looks = unit(mean(&|point| self.human.normals[point]));
            roots.push(([place[0], place[1], skin[2] - 0.0002], looks));
        }
        roots
    }

    /// How long the hair is there.
    fn length(&self, style: Style, root: V3, faces: V3, grows: f32) -> f32 {
        let cuts = style.cuts();
        let mut length = mix(cuts.long[0], cuts.long[1], smooth(0.1, 0.75, faces[1]));
        if matches!(style, Style::Parted | Style::Crew | Style::Back) {
            // Short at the nape and beside the ears.
            let low = smooth(0.0, 0.055, root[1] - self.face().eye[1]);
            length *= mix(0.55, 1.0, low);
        }
        if style == Style::Full {
            let chin = smooth(0.045, 0.0, root[0].abs())
                * smooth(self.face().mouth[1], self.face().chin[1], root[1]);
            length *= mix(0.45, 1.25, chin);
        }
        if style.on_the_head() {
            length *= mix(0.55, 1.0, smooth(0.15, 0.8, grows));
        } else if matches!(style, Style::Short | Style::Full) {
            // A beard begins with stubble.
            length *= mix(0.45, 1.0, smooth(0.1, 0.9, grows));
        }
        length
    }

    fn card(&self, style: Style, card: &Card, chance: &mut Chance, part: &mut Part) {
        let cuts = style.cuts();
        let Card {
            number,
            layer,
            root,
            faces,
            flat,
        } = *card;
        let grows = self.grows(style, root, faces);
        let length = self.length(style, root, faces, grows) * chance.between(0.82, 1.12);
        #[allow(clippy::cast_precision_loss, reason = "a card has few pieces")]
        let steps = cuts.steps as f32;
        let lift = if flat { 0.15 } else { 1.0 };
        let line = if style == Style::Curls {
            curl(root, faces, length, layer * lift, chance)
        } else {
            self.lock(style, card, length / steps, chance)
        };
        let fade = byte(match style {
            Style::Brows | Style::ThinBrows => 0.7,
            Style::Short | Style::Full => smooth(0.0, 0.75, grows),
            _ => smooth(0.02, 0.45, grows),
        });
        let [first, last] = cuts.strips;
        let count = last - first;
        let pick = u8::try_from(number % usize::from(count)).unwrap_or(0);
        // The outermost and those at the hairline are the thinnest.
        let strip = if layer > 0.75 || grows < 0.7 {
            last - 1
        } else {
            first + pick
        };
        let light = byte(mix(0.82, 1.0, layer) * chance.between(0.92, 1.0));
        ribbon(
            part,
            &line,
            cuts.wide * chance.between(0.8, 1.2),
            strip,
            [light, light, light, fade],
            self.skull,
        );
    }

    /// The way of a card that is combed: from its root over the skull, and where it falls.
    fn lock(&self, style: Style, card: &Card, step: f32, chance: &mut Chance) -> Vec<(V3, V3)> {
        let cuts = style.cuts();
        let Card {
            layer, root, faces, ..
        } = *card;
        let top = smooth(0.1, 0.75, faces[1]);
        let lift = if card.flat { 0.15 } else { 1.0 };
        let turn = chance.between(-0.16, 0.16);
        let spin = chance.between(0.0, 6.0);
        let mut at = plus(root, faces, 0.0004);
        let mut line = vec![(at, faces)];
        let rise = cuts.rise * lift * mix(0.5, 1.2, layer);
        let mut way = unit(plus(self.combed(style, at, faces), faces, rise));
        // How thick the hair lies there. Single hairs lie at every depth.
        let whole = mix(cuts.thick[0], cuts.thick[1], top) * lift * mix(0.2, 1.0, layer);
        for piece in 1..=cuts.steps {
            #[allow(clippy::cast_precision_loss, reason = "a card has few pieces")]
            let share = piece as f32 / cuts.steps as f32;
            // It rises slowly from the root, and towards the ends all lie lower.
            let thick = whole
                * mix(0.55, 1.0, smooth(0.0, 0.45, share))
                * mix(1.0, 0.55, smooth(0.5, 1.0, share));
            let least = 0.0008 + thick * 0.75 + 0.0012 * layer;
            let (held, here) = self.lies(style, plus(at, way, step), thick, least);
            at = held;
            let side = cross(here, way);
            let mut to = plus(self.combed(style, at, here), side, turn);
            if style == Style::Knot {
                to = unit(sub(self.knot, at));
            }
            let mut after = plus(times(way, 0.55), to, 0.60);
            after = plus(after, [0.0, -1.0, 0.0], cuts.falls * mix(0.5, 1.4, share));
            // What rises from the skin goes on along it.
            let away = dot(after, here);
            if away > 0.0 && whole > 0.0 {
                after = plus(after, here, -0.85 * away);
            }
            if cuts.waves[0] > 0.0 {
                let around = (at[1] / cuts.waves[1] + 0.06 * spin) * std::f32::consts::TAU;
                let [sine, _] = crate::kit::sine_and_cosine(around);
                let much = cuts.waves[0] / cuts.waves[1] * 5.0 * smooth(0.10, 0.45, share);
                after = plus(after, unit(side), sine * much * 0.55);
                after = plus(after, here, sine * much * 0.35);
            }
            if style == Style::Waves {
                // The ends curl under, towards the neck.
                after = plus(after, here, -0.9 * smooth(0.70, 1.0, share));
            }
            way = unit(after);
            line.push((at, here));
        }
        line
    }

    /// A knot: bands of hair wound around a ball.
    fn knot(&self, chance: &mut Chance, part: &mut Part) {
        let middle = self.knot;
        let ball = [0.034, 0.032, 0.024];
        for band in 0..34_u8 {
            let axis = unit([chance.between(-0.5, 0.5), chance.between(-0.5, 0.5), 1.0]);
            let start = unit(cross(axis, [chance.between(-1.0, 1.0), 1.0, 0.2]));
            let other = cross(axis, start);
            let ring = chance.between(0.35, 1.0);
            let deep = (1.0 - ring * ring).max(0.0).sqrt() * 0.9;
            let line: Vec<(V3, V3)> = (0..=6_u8)
                .map(|piece| {
                    let turn = f32::from(piece) / 6.0 * 3.6 + f32::from(band);
                    let [sine, cosine] = crate::kit::sine_and_cosine(turn);
                    let out = plus(
                        plus(times(start, cosine * ring), other, sine * ring),
                        axis,
                        deep,
                    );
                    let at = add(middle, [0, 1, 2].map(|n| out[n] * ball[n]));
                    (at, unit([0, 1, 2].map(|n| out[n] / ball[n])))
                })
                .collect();
            let light = byte(chance.between(0.74, 1.0));
            ribbon(
                part,
                &line,
                0.013,
                band % 4,
                [light, light, light, 255],
                middle,
            );
        }
    }

    /// A shell on the skull: the skin itself, a little further out, with the picture laid along the way of the comb.
    fn shell(
        &self,
        style: Style,
        under_a_hat: bool,
        number: usize,
        (high, much): (f32, f32),
        part: &mut Part,
    ) {
        let grows = |(at, looks): (V3, V3)| (at, looks, self.grows(style, at, looks));
        let half = |(a, b, _): (V3, V3, f32), (c, d, _): (V3, V3, f32)| {
            grows((times(add(a, c), 0.5), unit(add(b, d))))
        };
        for face in &self.faces {
            let [a, b, c] = face.map(|point| {
                let point = point as usize;
                grows((self.human.at[point], self.human.normals[point]))
            });
            let dense = [a.2, b.2, c.2];
            let [least, most] = [
                dense.iter().copied().fold(1.0, f32::min),
                dense.iter().copied().fold(0.0, f32::max),
            ];
            // The edge of the hair goes through a face and not around it, so such a face becomes four.
            if number == 0 && most - least > 0.2 {
                let [ab, bc, ca] = [half(a, b), half(b, c), half(c, a)];
                for three in [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]] {
                    self.lay(style, under_a_hat, number, (high, much), three, part);
                }
            } else {
                self.lay(style, under_a_hat, number, (high, much), [a, b, c], part);
            }
        }
    }

    /// One face of a shell: for each corner where it is, where it looks and how dense the hair is.
    fn lay(
        &self,
        style: Style,
        under_a_hat: bool,
        number: usize,
        (high, much): (f32, f32),
        corners: [(V3, V3, f32); 3],
        part: &mut Part,
    ) {
        if corners.iter().all(|(.., dense)| *dense < 0.03) {
            return;
        }
        let first = u32::try_from(part.at.len()).unwrap_or(0);
        let places = corners.map(|(at, looks, _)| self.laid(style, at, looks));
        // A parting has two sides, and each face lies on one of them.
        let turn = places.iter().map(|place| place[0]).fold(f32::MAX, f32::min);
        #[allow(clippy::cast_precision_loss, reason = "there are three shells")]
        let other = number as f32;
        for ((at, looks, dense), mut place) in corners.into_iter().zip(places) {
            if place[0] - turn > 2.0 {
                place[0] -= 4.0;
            }
            // An outer shell has other hairs than the one below it, and ends a little before it.
            place[0] += 0.37 * other;
            let solid = if under_a_hat && at[1] - self.face().eye[1] > 0.07 {
                0.0
            } else {
                smooth(0.12 * other, 0.45 + 0.20 * other, dense) * much
            };
            let rises = high * mix(0.5, 1.0, smooth(0.0, 0.8, dense));
            part.at.push(plus(at, looks, rises));
            part.normals.push(looks);
            part.uv.push(place);
            let light = byte(0.80 + 0.10 * other);
            part.tint.push([light, light, light, byte(solid)]);
        }
        part.triangles.push([first, first + 1, first + 2]);
    }

    /// Where a place on the skull is in the upper half of the picture: across the hairs, and along them.
    fn laid(&self, style: Style, at: V3, faces: V3) -> [f32; 2] {
        let from = sub(at, self.skull);
        // One picture is as wide as this much of the skull.
        let wide = 0.105;
        let down = |metres: f32| 0.02 + 0.46 * (metres / 0.24).clamp(0.0, 1.0);
        let top = smooth(0.25, 0.8, faces[1]);
        match style {
            Style::Parted | Style::Waves | Style::Loose => {
                let parting = match style {
                    Style::Parted => -0.034,
                    Style::Waves => 0.030,
                    _ => 0.004,
                };
                let along =
                    (from[0] - parting).abs() * mix(0.6, 1.0, top) + (0.085 - from[1]).max(0.0);
                [from[2] / wide, down(along * 0.9)]
            }
            Style::Back | Style::Knot => {
                let along = 0.09 + from[2] + (0.05 - from[1]).max(0.0) * smooth(0.0, 0.08, from[2]);
                [
                    (from[0] + from[1] * smooth(0.04, 0.08, from[0].abs()) * from[0].signum())
                        / wide,
                    down(along),
                ]
            }
            Style::Moustache | Style::Short | Style::Full => {
                let along = (self.face().eye[1] - at[1]).max(0.0);
                [
                    (at[0] + (at[2] - self.face().chin[2]) * at[0].signum()) / wide,
                    down(along * 1.4),
                ]
            }
            _ => {
                let crown = sub(from, [0.0, 0.09, 0.045]);
                let turn = around(crown[0], crown[2]);
                [turn * 4.0, down(long(crown))]
            }
        }
    }
}

/// The way of a card in tight curls: it lies anywhere in the cloud around the skull and bends as it goes.
fn curl(root: V3, faces: V3, length: f32, layer: f32, chance: &mut Chance) -> Vec<(V3, V3)> {
    let any = [0; 3].map(|_: u8| chance.between(-1.0, 1.0));
    let mut way = unit(plus(any, faces, -dot(any, faces)));
    let bend = chance.between(38.0, 62.0) * if chance.any() < 0.5 { -1.0 } else { 1.0 };
    // Most lie deep, so that the outer ones hang together.
    let mut at = plus(root, faces, 0.004 + layer * 0.0085);
    // Each curl looks another way, so that none of them shines as a whole.
    let looks = |way: V3| unit(plus(plus(faces, any, 0.45), way, 0.35));
    let mut line = vec![(at, looks(way))];
    for _ in 0..2 {
        at = plus(at, way, length / 2.0);
        line.push((at, looks(way)));
        way = Quat::about(faces, bend).turn(way);
    }
    line
}

/// The part with one point where several are the same in all ways.
fn joined(part: &Part) -> Part {
    let mut numbers: BTreeMap<([u32; 5], [u8; 4]), u32> = BTreeMap::new();
    let mut one = Part::new(part.surface);
    let mut new = Vec::with_capacity(part.at.len());
    for point in 0..part.at.len() {
        let ([x, y, z], [right, down]) = (part.at[point], part.uv[point]);
        let key = ([x, y, z, right, down].map(f32::to_bits), part.tint[point]);
        new.push(*numbers.entry(key).or_insert_with(|| {
            one.at.push(part.at[point]);
            one.normals.push(part.normals[point]);
            one.uv.push(part.uv[point]);
            one.tint.push(part.tint[point]);
            u32::try_from(one.at.len() - 1).unwrap_or(0)
        }));
    }
    one.triangles = part
        .triangles
        .iter()
        .map(|face| face.map(|n| new[n as usize]))
        .collect();
    one
}

/// How far around a direction is, from 0 to 1, without a sine: the sides of a diamond.
fn around(x: f32, z: f32) -> f32 {
    let share = x / (x.abs() + z.abs()).max(1e-6);
    let quarter = if z >= 0.0 { 1.0 - share } else { 3.0 + share };
    quarter / 4.0
}

/// A card: a band along a line, as wide in the middle as asked for. Its normals look away from the skull and a little to its
/// edges, so that it takes the light as something round.
fn ribbon(part: &mut Part, line: &[(V3, V3)], wide: f32, number: u8, tint: [u8; 4], skull: V3) {
    let first = u32::try_from(part.at.len()).unwrap_or(0);
    let [left, across] = strip(number);
    #[allow(clippy::cast_precision_loss, reason = "a card has few pieces")]
    let last = (line.len() - 1) as f32;
    let mut side = [1.0, 0.0, 0.0];
    for (piece, (at, faces)) in line.iter().enumerate() {
        let before = line[piece.saturating_sub(1)].0;
        let after = line[(piece + 1).min(line.len() - 1)].0;
        let way = unit(sub(after, before));
        let next = unit(cross(way, *faces));
        // A band does not turn over.
        side = if piece > 0 && dot(next, side) < 0.0 {
            times(next, -1.0)
        } else {
            next
        };
        #[allow(clippy::cast_precision_loss, reason = "a card has few pieces")]
        let share = piece as f32 / last;
        let half = wide * 0.5 * mix(1.0, 0.72, smooth(0.5, 1.0, share));
        // Hair shines as one head and not as many bands, so the way from the middle of the skull counts most.
        let out = unit(plus(unit(sub(*at, skull)), *faces, 0.45));
        for (edge, right) in [(-1.0, 0.004), (1.0, across - 0.004)] {
            // The edges lie a little lower than the middle would.
            part.at
                .push(plus(plus(*at, side, half * edge), *faces, -0.06 * half));
            part.normals.push(unit(plus(out, side, 0.32 * edge)));
            part.uv.push([left + right, 0.502 + 0.494 * share]);
            let deep = mix(0.74, 1.0, smooth(0.0, 0.45, share));
            let shade = [0, 1, 2].map(|n| byte(f32::from(tint[n]) / 255.0 * deep));
            // The root fades in, or one would see where a card begins.
            let solid = if piece == 0 { tint[3] / 3 } else { tint[3] };
            part.tint.push([shade[0], shade[1], shade[2], solid]);
        }
        if piece > 0 {
            let a = first + u32::try_from(piece).unwrap_or(0) * 2;
            part.triangles
                .extend([[a - 2, a + 1, a], [a - 2, a - 1, a + 1]]);
        }
    }
}
