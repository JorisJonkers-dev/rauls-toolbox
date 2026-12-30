// SPDX-License-Identifier: GPL-3.0-only

//! Skin, painted by the place on the body: its colour with the blood below it, pores, wrinkles that follow the face, lips,
//! nails, veins and dirt. The brush knows the marks of a face, such as where the eyes and the corners of the mouth are.

use super::body::Human;
use super::bones::{ARMS, CHEST, HEAD, HIP, LEGS, NECK};
use super::maths::{
    V3, dab, dot, long, mix, mix3, noise, plus, rough, smooth, spots, sub, times, unit,
};
use super::mesh::Source;
use super::sheet::{Marks, Paint, Spot, hollows};

/// What [`Marks`] hold, by their place.
pub const LIPS: usize = 0;
pub const EARS: usize = 1;
pub const NOSE: usize = 2;
/// How hollow it is near the point, and in the whole around it.
pub const FOLD: usize = 3;
pub const HOLLOW: usize = 4;
/// Inside of the mouth, or behind the eye.
pub const INSIDE: usize = 5;
/// The back of a hand, and the nails.
pub const BACK: usize = 6;
pub const NAIL: usize = 7;
/// How much of it is an arm.
pub const ARM: usize = 8;

/// How many colours the numbers of a face change.
pub const TINTS: usize = 15;
/// What they are called, in the order of their numbers.
pub const TINT_NAMES: [&str; TINTS] = [
    "dark",
    "sun",
    "beard",
    "dirt",
    "freckles",
    "lips",
    "brows",
    "sallow",
    "tired",
    "scar on the cheek",
    "scar on the brow",
    "scar on the chin",
    "burn",
    "pale",
    "years",
];

/// How much of each colour there is.
pub type Tints = [f32; TINTS];

/// The number of a colour by its name.
///
/// # Panics
/// When there is no colour with this name.
pub fn tint(name: &str) -> usize {
    let found = TINT_NAMES.iter().position(|tint| *tint == name);
    found.unwrap_or_else(|| panic!("no colour is called {name}"))
}

/// Where the features of a face are. X counts away from the middle, so there is one for both sides.
#[derive(Debug, Clone, Copy)]
pub struct Features {
    /// The middle of the eye.
    pub eye: V3,
    /// The outer corner of the mouth.
    pub mouth: V3,
    /// The tip of the nose.
    pub nose: V3,
    /// The lowest point of the chin that looks to the front.
    pub chin: V3,
    /// How high the brow is.
    pub brow: f32,
    /// The joint of the head.
    pub head: V3,
    /// The knuckles: where the fingers of the right hand begin, and the way that the hand goes.
    pub hand: [V3; 2],
    /// The front, the back, the top and the bottom of the ear: two times along Z and two times along Y.
    pub ear: [f32; 4],
    /// How high the legs begin, the hip, the chest and the pit of the neck.
    pub trunk: [f32; 4],
}

impl Features {
    /// Finds them on a human.
    pub fn of(source: &Source, human: &Human, marks: &[Marks]) -> Self {
        let mut eye = source.middle(&human.at, "helper-r-eye");
        eye[0] = eye[0].abs();
        let skin = source.points_of("body");
        let front = |test: &dyn Fn(usize, V3) -> bool, better: &dyn Fn(V3) -> f32| {
            let all = skin.iter().map(|point| *point as usize);
            let all = all.filter(|point| test(*point, human.at[*point]));
            let best = all.map(|point| (better(human.at[point]), human.at[point]));
            best.fold((f32::MIN, eye), |a, b| if b.0 > a.0 { b } else { a })
                .1
        };
        let nose = front(
            &|_, at| at[0].abs() < 0.012 && at[1] < eye[1] - 0.012 && at[1] > eye[1] - 0.075,
            &|at| -at[2],
        );
        let mut mouth = front(
            &|point, at| marks[point][LIPS] > 0.5 && marks[point][INSIDE] < 0.5 && at[1] < nose[1],
            &|at| at[0],
        );
        mouth[0] = mouth[0].abs();
        let chin = front(
            &|_, at| at[0].abs() < 0.01 && at[1] < mouth[1] - 0.025 && at[1] > mouth[1] - 0.06,
            &|at| -at[2],
        );
        let ears = skin.iter().map(|point| *point as usize);
        let ears = ears.filter(|point| marks[*point][EARS] > 0.0);
        let ear = ears.fold([9.0_f32, -9.0, -9.0, 9.0], |ear, point| {
            let [_, y, z] = human.at[point];
            [ear[0].min(z), ear[1].max(z), ear[2].max(y), ear[3].min(y)]
        });
        let wrist = human.joints[ARMS[1] + 3];
        let knuckle = human.joints[ARMS[1] + 10];
        Self {
            eye,
            mouth,
            nose,
            chin,
            brow: eye[1] + 0.021,
            head: human.joints[HEAD],
            hand: [knuckle, unit(sub(knuckle, wrist))],
            ear,
            trunk: [LEGS[0], HIP, CHEST, NECK].map(|bone| human.joints[bone][1]),
        }
    }
}

/// How far the points of a model go with some targets, from 0 to 1 at the one that goes the farthest.
fn reach(source: &Source, targets: &[&str]) -> Vec<f32> {
    let mut far = vec![0.0_f32; source.at.len()];
    for name in targets {
        for (point, by) in source.targets.get(*name).into_iter().flatten() {
            let point = &mut far[*point as usize];
            *point = point.max(long(*by));
        }
    }
    let most = far.iter().copied().fold(1e-9, f32::max);
    far.into_iter().map(|one| one / most).collect()
}

/// What each point of the skin knows.
pub fn marks(source: &Source, human: &Human) -> Vec<Marks> {
    let skin = source.group("body");
    let around = super::body::neighbours(source.at.len(), &super::body::lines(skin));
    let upper = reach(source, &["mouth/mouth-upperlip-volume-incr"]);
    let lower = reach(source, &["mouth/mouth-lowerlip-volume-incr"]);
    // The size of an ear moves the cheek, too; how far it stands off moves the ear alone.
    let ears = reach(source, &["ears/l-ear-wing-incr", "ears/r-ear-wing-incr"]);
    let nose = reach(source, &["nose/nose-flaring-incr", "nose/nose-point-up"]);
    let fold = hollows(&human.at, &human.normals, &around, 1);
    let hollow = hollows(&human.at, &human.normals, &around, 7);
    let mut marks: Vec<Marks> = (0..source.at.len())
        .map(|point| {
            let mut one = [0.0; 9];
            one[LIPS] = smooth(0.03, 0.25, upper[point]).max(smooth(0.06, 0.32, lower[point]));
            one[EARS] = smooth(0.01, 0.10, ears[point]);
            one[NOSE] = nose[point];
            one[FOLD] = fold[point];
            one[HOLLOW] = hollow[point];
            let four = human.weights[point].iter();
            let of_arms =
                four.filter(|(bone, _)| (ARMS[0] + 1..LEGS[0]).contains(&usize::from(*bone)));
            one[ARM] = of_arms.map(|(_, weight)| weight).sum();
            one
        })
        .collect();
    // The inner side of the mouth and of the eyes lie apart in the picture.
    for [point, place] in skin.iter().flatten() {
        let [right, down] = source.uv[*place as usize];
        let mouth = right > 0.755 && down > 0.86;
        let behind_an_eye = right < 0.153 && down > 0.366 && down < 0.4535;
        if (mouth || behind_an_eye) && human.at[*point as usize][1] > human.joints[NECK][1] + 0.05 {
            marks[*point as usize][INSIDE] = 1.0;
        }
    }
    for arm in ARMS {
        hand(source, human, arm, &mut marks);
    }
    marks
}

/// Which side of a hand looks to the back, and where the nails are.
fn hand(source: &Source, human: &Human, arm: usize, marks: &mut [Marks]) {
    let joint = |bone: usize| human.joints[bone];
    let along = unit(sub(joint(arm + 10), joint(arm + 3)));
    // From the little finger to the index finger, and so out of the back of the hand.
    let across = sub(joint(arm + 7), joint(arm + 16));
    let side = if arm == ARMS[0] { 1.0 } else { -1.0 };
    let back = times(unit(super::maths::cross(along, across)), side);
    for point in source.points_of("body").into_iter().map(|n| n as usize) {
        let of_hand: f32 = human.weights[point]
            .iter()
            .filter(|(bone, _)| (arm + 3..arm + 19).contains(&usize::from(*bone)))
            .map(|(_, weight)| weight)
            .sum();
        if of_hand > 0.5 {
            marks[point][BACK] = dot(human.normals[point], back);
        }
    }
    for finger in 0..5 {
        let last = arm + 4 + finger * 3 + 2;
        let way = unit(sub(joint(last), joint(last - 1)));
        for point in source.points_of("body").into_iter().map(|n| n as usize) {
            let mine = human.weights[point][0].0 == u8::try_from(last).unwrap_or(0);
            if !mine {
                continue;
            }
            let from = sub(human.at[point], joint(last));
            let far = dot(from, way);
            // The thumb lies across the others, so its nail looks another way.
            let out = plus(human.normals[point], way, -dot(human.normals[point], way));
            let up = if finger == 0 {
                unit(plus(back, across, 6.0))
            } else {
                back
            };
            marks[point][NAIL] = smooth(0.004, 0.012, far) * smooth(0.55, 0.8, dot(unit(out), up));
        }
    }
}

/// A painter of skin.
#[derive(Debug, Clone, Copy)]
pub struct Skin {
    /// Where the features of the face are.
    pub face: Features,
    /// From 0, grown, to 1, old.
    pub old: f32,
    /// A woman.
    pub female: bool,
    /// What the numbers of a face add.
    pub tints: Tints,
}

/// Skin of the lightest and of the darkest people here.
const LIGHT: V3 = [0.715, 0.580, 0.500];
const DARK: V3 = [0.365, 0.265, 0.212];

/// What the brush says so far.
struct Layer {
    colour: V3,
    height: f32,
    shine: f32,
}

impl Layer {
    /// Goes towards a colour.
    fn to(&mut self, colour: V3, much: f32) {
        self.colour = mix3(self.colour, colour, much.clamp(0.0, 1.0));
    }

    /// Multiplies the colour.
    fn stain(&mut self, by: V3, much: f32) {
        let much = much.clamp(0.0, 1.0);
        self.colour = [0, 1, 2].map(|n| self.colour[n] * mix(1.0, by[n], much));
    }
}

/// Blood below the skin takes from the green and the blue.
const BLOOD: V3 = [0.97, 0.855, 0.835];
/// Shade in a hollow, where the light went through the skin before.
const SHADE: V3 = [0.75, 0.670, 0.635];
/// Dust of the road with sweat.
const DIRT: V3 = [0.42, 0.33, 0.24];

impl Skin {
    fn has(&self, name: &str) -> f32 {
        self.tints[tint(name)]
    }

    /// How many years the skin shows, from 0, grown, to 1, old. The race says it, and a number of the face adds to it.
    fn years(&self) -> f32 {
        self.old.max(self.has("years")).min(1.0)
    }

    /// Paints one place.
    pub fn paint(&self, spot: &Spot) -> Paint {
        let at = spot.at;
        let mut layer = Layer {
            colour: LIGHT,
            height: 0.0,
            shine: 0.30,
        };
        let on_head = smooth(-0.10, -0.07, at[1] - self.face.eye[1] + 0.045);
        self.ground(spot, on_head, &mut layer);
        if spot.marks[INSIDE] > 0.5 {
            let deep = smooth(0.0, 0.035, at[2] - self.face.mouth[2]);
            layer.colour = mix3([0.46, 0.20, 0.18], [0.10, 0.03, 0.03], deep);
            layer.shine = 0.6;
        } else if at[1] > self.face.chin[1] - 0.14 && at[0].abs() < 0.13 {
            self.face_and_neck(spot, on_head, &mut layer);
        } else {
            self.body(spot, &mut layer);
        }
        if spot.marks[INSIDE] < 0.5 {
            self.underclothes(spot, &mut layer);
        }
        self.dirt(spot, &mut layer);
        Paint {
            colour: layer.colour.map(|n| n.clamp(0.0, 1.0)),
            height: layer.height,
            shine: layer.shine.clamp(0.05, 0.9),
        }
    }

    /// The colour of the skin of a chest, which stands for the whole body where only one tone is asked for.
    pub fn tone(&self) -> V3 {
        let mut sum = [0.0; 3];
        for step in 0_u8..64 {
            let [x, y] = [step % 8, step / 8].map(|n| f32::from(n) * 0.012);
            let mut marks = [0.0; 9];
            marks[ARM] = 1.0;
            let spot = Spot {
                at: [0.15 + x, self.face.trunk[2] + y, -0.05],
                faces: [0.0, 0.0, -1.0],
                marks,
            };
            sum = plus(sum, self.paint(&spot).colour, 1.0 / 64.0);
        }
        sum
    }

    /// What is the same everywhere: colour in patches of several sizes, pores, and the fine net of lines.
    fn ground(&self, spot: &Spot, on_head: f32, layer: &mut Layer) {
        let at = spot.at;
        layer.colour = mix3(LIGHT, DARK, self.has("dark"));
        layer.to([0.86, 0.71, 0.60], self.has("pale") * 0.7);
        layer.stain([1.0, 0.95, 0.74], self.has("sallow"));
        // Patches of blood and of brown, large to small.
        let large = rough(times(at, 26.0), 3, 11);
        let small = rough(times(at, 130.0), 3, 12);
        let fine = noise(times(at, 620.0), 13);
        layer.stain(BLOOD, 0.24 + 0.30 * large + 0.22 * small);
        let brown = 0.060 * rough(times(at, 48.0), 2, 14) + 0.045 * small + 0.030 * fine;
        layer.colour = layer.colour.map(|n| n * (1.0 + brown));
        // Pores: the dark middle of small cells, larger on the face.
        let [near, next] = spots(times(at, mix(760.0, 640.0, on_head)), 15);
        let pore = smooth(0.42, 0.10, near) * mix(0.35, 1.0, on_head);
        layer.colour = layer.colour.map(|n| n * (1.0 - 0.075 * pore));
        layer.height -= 0.000_060 * pore;
        // The net of lines between the pores.
        let line = smooth(0.16, 0.0, next - near);
        layer.height -= 0.000_026 * line * mix(1.0, 1.8, self.years());
        layer.height += 0.000_10 * rough(times(at, 240.0), 2, 16);
        layer.shine += 0.05 * small - 0.10 * pore;
        // Shade and blood gather in the hollows.
        let deep = smooth(0.02, 0.28, spot.marks[HOLLOW]);
        let fold = smooth(0.06, 0.34, spot.marks[FOLD]);
        // The sockets of the eyes are deep, and light comes into them from all sides.
        let socket = plus(
            [at[0].abs(), at[1], 0.0],
            [self.face.eye[0], self.face.eye[1], 0.0],
            -1.0,
        );
        let socket = dab(long(socket) / 0.036) * on_head;
        layer.stain(SHADE, (deep * 0.42 + fold * 0.38) * (1.0 - 0.6 * socket));
        let ridge = smooth(0.02, 0.2, -spot.marks[HOLLOW]);
        layer.colour = layer.colour.map(|n| n * (1.0 + 0.05 * ridge));
        // Spots of the sun: few on the grown, many on the old.
        let [near, _] = spots(plus(times(at, 62.0), [large, small, fine], 0.10), 17);
        let there = smooth(
            0.25,
            0.65,
            rough(times(at, 17.0), 2, 18) + 0.5 * self.years(),
        );
        let size = 0.10 + 0.10 * noise(times(at, 40.0), 19);
        let spot = smooth(size, size * 0.55, near) * there;
        layer.stain([0.82, 0.71, 0.61], spot * mix(0.30, 0.85, self.years()));
        // Many small freckles and a few larger ones, that run into each other on the nose and the cheeks.
        let sunny = smooth(-0.6, 0.5, spot_up(at, self.face));
        let there = smooth(-0.35, 0.45, rough(times(at, 75.0), 2, 21) + 0.35 * sunny);
        for (cells, size, seed) in [(430.0, 0.33, 20), (300.0, 0.26, 22)] {
            let [near, _] = spots(plus(times(at, cells), [small, fine, large], 0.35), seed);
            let own = 0.62 + 0.55 * noise(times(at, cells * 0.6), seed + 30);
            let freckle = smooth(size, size * 0.30, near) * own.max(0.0) * there;
            layer.stain(
                [0.76, 0.58, 0.46],
                freckle * self.has("freckles") * mix(0.25, 1.0, sunny),
            );
        }
    }

    fn face_and_neck(&self, spot: &Spot, on_head: f32, layer: &mut Layer) {
        let face = &self.face;
        let at = [spot.at[0].abs(), spot.at[1], spot.at[2]];
        let front = smooth(0.15, -0.35, spot.faces[2]);
        let flat = |to: V3, wide: f32, high: f32| {
            let (x, y) = ((at[0] - to[0]) / wide, (at[1] - to[1]) / high);
            (x * x + y * y).sqrt()
        };
        // Blood close to the skin: cheeks, nose, ears, chin.
        let cheek = [face.mouth[0] + 0.022, face.eye[1] - 0.043, 0.0];
        let patch = 0.75 + 0.35 * rough(times(spot.at, 90.0), 3, 31);
        let red = dab(flat(cheek, 0.036, 0.032) * 0.8) * front * 0.48
            + smooth(0.15, 0.75, spot.marks[NOSE]) * 0.50
            + spot.marks[EARS] * 0.46
            + dab(flat(face.chin, 0.020, 0.018) * 0.8) * front * 0.26;
        layer.stain(BLOOD, red * patch * (0.8 + 0.4 * self.years()));
        // The forehead is a little yellow, and the lower face of a man a little grey.
        let above = smooth(face.brow + 0.008, face.brow + 0.035, at[1]) * front;
        layer.stain([1.0, 0.975, 0.90], above * 0.6);
        self.around_the_eyes(at, front, layer);
        let beard = self.beard(at, front);
        if !self.female {
            layer.stain([0.86, 0.88, 0.90], beard * 0.34);
        }
        let hair = smooth(0.30, 0.10, spots(times(spot.at, 900.0), 33)[0]);
        layer.stain(
            [0.52, 0.50, 0.52],
            beard * self.has("beard") * (0.45 + 0.55 * hair),
        );
        self.sun(spot, at, front, layer);
        self.wrinkles(at, spot.at, front, layer);
        self.lips(spot, at, layer);
        self.brows(at, spot.at, front, layer);
        self.scars(spot.at, front, layer);
        // Oil on the middle of the face.
        let oily = dab(flat([0.0, face.brow + 0.02, 0.0], 0.035, 0.03) * 0.7)
            + smooth(0.1, 0.7, spot.marks[NOSE])
            + dab(flat([cheek[0] + 0.004, cheek[1] + 0.018, 0.0], 0.03, 0.016) * 0.8) * 0.7;
        layer.shine += 0.13 * oily * front * on_head - 0.05 * (1.0 - on_head);
        // The nostrils.
        let nostril = flat([0.0085, face.nose[1] - 0.0095, 0.0], 0.0062, 0.0040);
        let below = smooth(0.1, -0.5, spot.faces[1]);
        layer.stain([0.18, 0.09, 0.08], smooth(1.5, 0.6, nostril) * below);
    }

    fn around_the_eyes(&self, at: V3, front: f32, layer: &mut Layer) {
        let eye = self.face.eye;
        let from = [at[0] - eye[0], at[1] - eye[1]];
        let far = (from[0] * from[0] + from[1] * from[1]).sqrt();
        let near = smooth(0.030, 0.012, far) * front;
        // Thin skin with veins below it, darker below the eye and at the nose.
        let below = smooth(0.004, -0.010, from[1]) * smooth(0.024, 0.012, far);
        let inner = smooth(-0.002, -0.014, from[0]) * smooth(0.026, 0.012, far);
        let tired = 0.20 + 0.45 * self.years() + self.has("tired");
        layer.stain(
            [0.79, 0.72, 0.74],
            (below * 0.55 + inner * 0.45) * tired * front,
        );
        layer.stain([0.94, 0.89, 0.88], near * 0.25);
        // The edge of the lids is wet, and dark between the lashes.
        let edge = smooth(0.0150, 0.0125, far) * front;
        layer.stain([0.70, 0.62, 0.59], edge * 0.30);
        layer.shine += 0.10 * near + 0.18 * edge;
        // Lines beside the outer corner, and below the lid.
        let lines = mix(0.12, 1.0, self.years());
        let corner = [from[0] - 0.0165, from[1] + 0.001];
        let away = (corner[0] * corner[0] + corner[1] * corner[1]).sqrt();
        if corner[0] > 0.0 && away > 0.001 {
            let slope = corner[1] / away;
            let wave = noise([away * 160.0, slope * 3.0, 1.0], 41) * 0.05;
            let crow = ridge((slope + wave) * 2.6 + 0.2, 0.16)
                * smooth(0.75, 0.35, slope.abs())
                * smooth(0.002, 0.007, away)
                * smooth(
                    0.024,
                    0.009,
                    away - 0.006 * noise([slope * 9.0, 2.0, 3.0], 43),
                );
            layer.height -= 0.00050 * crow * lines * front;
            layer.stain(SHADE, crow * lines * 0.24 * front);
        }
        let under = smooth(0.0, -0.006, from[1]);
        for (radius, deep) in [(0.0165, 0.8), (0.0200, 1.0), (0.0238, 0.6)] {
            let bent = far + 0.0007 * noise([at[0] * 260.0, at[1] * 60.0, 3.0], 42);
            let line = smooth(0.0011, 0.0, (bent - radius).abs()) * under;
            let ends = smooth(0.017, 0.008, from[0].abs());
            layer.height -= 0.00032 * line * ends * deep * lines * front;
            layer.stain(SHADE, line * ends * deep * lines * 0.26 * front);
        }
        // The fold above the lid.
        let lid = smooth(0.0010, 0.0, (far - 0.0162).abs()) * smooth(0.004, 0.010, from[1]);
        layer.stain(SHADE, lid * 0.40 * front);
    }

    /// Where a beard grows, from 0 to 1.
    pub fn beard(&self, at: V3, front: f32) -> f32 {
        let face = &self.face;
        let [ear_front, _, _, ear_low] = face.ear;
        let off = 0.007 * noise(times(at, 60.0), 34) + 0.005 * noise(times(at, 190.0), 35);
        let cheek = mix(
            face.mouth[1] + 0.012,
            face.eye[1] - 0.024,
            smooth(face.mouth[0] + 0.012, 0.066, at[0]),
        );
        let low = smooth(cheek + 0.012, cheek - 0.020, at[1] + off);
        let lip = smooth(face.nose[1] - 0.007, face.nose[1] - 0.014, at[1])
            * smooth(face.mouth[0] + 0.005, face.mouth[0] - 0.006, at[0]);
        // Below the jaw it ends on a line from the throat to the lobe of the ear, and at the ear.
        let jaw = smooth(face.chin[2] + 0.01, ear_front, at[2]);
        let line = mix(face.chin[1] - 0.034, ear_low - 0.020, jaw);
        let neck = smooth(line - 0.014, line + 0.012, at[1] + off);
        let behind = smooth(ear_front + 0.006, ear_front - 0.014, at[2] + off);
        (low.max(lip) * neck * behind * mix(0.8, 1.0, front)).clamp(0.0, 1.0)
    }

    fn sun(&self, spot: &Spot, at: V3, front: f32, layer: &mut Layer) {
        let burnt = self.has("sun") + 0.12;
        let up = smooth(-0.5, 0.5, spot_up(at, self.face)).mul_add(0.6, 0.4);
        let patch = 0.8 + 0.4 * rough(times(spot.at, 70.0), 3, 51);
        let neck = smooth(self.face.chin[1] - 0.02, self.face.chin[1] - 0.06, at[1]);
        let nose = smooth(0.1, 0.6, spot.marks[NOSE]);
        // It ends softly below the open collar and towards the shoulders.
        let open = smooth(0.128, 0.085, at[0]).max(smooth(
            self.face.chin[1] - 0.03,
            self.face.chin[1],
            at[1],
        )) * smooth(self.face.chin[1] - 0.138, self.face.chin[1] - 0.095, at[1]);
        let much = (up * 0.55 + nose * 0.5 + neck * 0.35) * patch * mix(0.5, 1.0, front) * open;
        // Brown first, and red only on the nose and the cheeks.
        layer.stain([0.80, 0.675, 0.565], burnt * much);
        layer.stain([0.95, 0.80, 0.755], burnt * nose * patch * front);
        // Skin that peels on the nose and the forehead.
        let flake = smooth(0.12, 0.42, rough(times(spot.at, 210.0), 3, 52));
        layer.to([0.84, 0.71, 0.63], self.has("sun") * flake * much * 0.22);
        // Burnt by fire once: tight, shiny, uneven, on one side.
        let burn = self.has("burn")
            * smooth(
                0.012,
                0.045,
                spot.at[0] + 0.012 * noise(times(spot.at, 60.0), 53),
            )
            * smooth(self.face.brow + 0.02, self.face.eye[1] - 0.02, at[1]);
        let net = rough(times(spot.at, 150.0), 3, 54);
        layer.to([0.72, 0.42, 0.36], burn * (0.55 + 0.35 * net));
        layer.height += burn * 0.0007 * net;
        layer.shine += burn * 0.18;
    }

    fn wrinkles(&self, at: V3, place: V3, front: f32, layer: &mut Layer) {
        let face = &self.face;
        let old = mix(0.06, 1.0, self.years());
        let mut crease = |much: f32, deep: f32, dark: f32| {
            layer.height -= deep * much * front;
            layer.stain(SHADE, much * dark * front);
        };
        // The forehead: lines that go across, bent over the brows, and that end here and there.
        let high = at[1] - face.brow - 0.004;
        let bent = high - 0.0030 * smooth(0.0, 0.032, at[0]) + 0.0025 * smooth(0.03, 0.055, at[0]);
        let wave = 0.0022 * noise([place[0] * 38.0, high * 60.0, 5.0], 61);
        let there = smooth(0.004, 0.012, high)
            * smooth(0.052, 0.036, high)
            * smooth(0.052, 0.034, at[0])
            * smooth(-0.55, 0.15, noise([place[0] * 42.0, high * 210.0, 7.0], 62));
        crease(
            ridge((bent + wave) / 0.0088, 0.13) * there * old,
            0.00055,
            0.42,
        );
        // Two short lines between the brows.
        let frown = at[0] - 0.0065 - 0.12 * (at[1] - face.brow);
        let between = smooth(0.0013, 0.0, frown.abs())
            * smooth(-0.012, -0.004, at[1] - face.brow)
            * smooth(0.014, 0.004, at[1] - face.brow);
        crease(between * mix(0.10, 1.0, self.years()), 0.0005, 0.24);
        // From the wing of the nose to beside the mouth, and on down to the jaw.
        let wing = [0.0185, face.nose[1] + 0.004];
        let beside = [face.mouth[0] + 0.0085, face.mouth[1] - 0.002];
        let jaw = [face.mouth[0] + 0.0075, face.mouth[1] - 0.026];
        let bulge = [beside[0] - 0.001, mix(wing[1], beside[1], 0.45)];
        let (fold, along) = to_line([at[0], at[1]], &[wing, bulge, beside]);
        let much = smooth(0.0030, 0.0, fold) * smooth(1.0, 0.75, along);
        crease(much * mix(0.22, 1.0, self.years()), 0.00050, 0.40);
        let (fold, along) = to_line([at[0], at[1]], &[beside, jaw]);
        let much = smooth(0.0022, 0.0, fold) * smooth(1.0, 0.5, along) * smooth(0.0, 0.2, along);
        crease(much * old * 0.9, 0.00050, 0.34);
        // Many short lines around the lips of the old.
        let lip = (at[1] - face.mouth[1]).abs();
        let short = ridge(
            place[0] / 0.0030 + 0.5 * noise([place[0] * 90.0, at[1] * 90.0, 2.0], 63),
            0.16,
        ) * smooth(0.005, 0.009, lip)
            * smooth(0.018, 0.012, lip)
            * smooth(face.mouth[0] + 0.004, face.mouth[0] - 0.006, at[0]);
        crease(short * smooth(0.35, 1.0, self.years()), 0.00028, 0.24);
        // Cheeks: the skin of the old lies in a loose net of short lines.
        let cheek = smooth(0.028, 0.044, at[0])
            * smooth(face.eye[1] - 0.022, face.eye[1] - 0.038, at[1])
            * smooth(face.chin[1] - 0.01, face.chin[1] + 0.02, at[1]);
        let bent = 0.45 * noise([at[0] * 70.0, at[1] * 70.0, 4.0], 64);
        for (lean, seed) in [(0.55, 65), (-0.35, 66)] {
            let across = (at[0] - at[1] * lean) / 0.0052 + bent;
            let there = smooth(0.0, 0.5, noise([at[0] * 150.0, at[1] * 90.0, lean], seed));
            crease(
                ridge(across, 0.10) * there * cheek * smooth(0.2, 1.0, self.years()),
                0.00022,
                0.12,
            );
        }
        // Rings around the neck.
        let throat = at[1] - face.chin[1] - 0.2 * (at[2] - face.chin[2]);
        for (low, deep) in [(-0.042, 0.8), (-0.066, 1.0), (-0.088, 0.7)] {
            let bent = throat - low + 0.0035 * noise([place[0] * 22.0, low * 90.0, 6.0], 66);
            let ring = smooth(0.0016, 0.0, bent.abs());
            crease(ring * deep * mix(0.15, 0.80, self.years()), 0.00045, 0.16);
        }
    }

    fn lips(&self, spot: &Spot, at: V3, layer: &mut Layer) {
        let face = &self.face;
        let near = smooth(0.012, 0.004, at[0] - face.mouth[0] + 0.004)
            * smooth(0.024, 0.018, (at[1] - face.mouth[1]).abs());
        let much = smooth(0.25, 0.75, spot.marks[LIPS])
            * near
            * smooth(0.0045, 0.0005, self.beside_the_lips(at[0], at[1]));
        if much <= 0.0 {
            return;
        }
        let red = if self.female {
            [0.92, 0.795, 0.785]
        } else {
            [0.92, 0.845, 0.825]
        };
        let line = ridge(
            spot.at[0] / 0.0017 + 0.7 * noise([spot.at[0] * 300.0, at[1] * 160.0, 1.0], 71),
            0.30,
        );
        layer.stain(red, much * mix(0.80, 0.55, self.years()));
        layer.stain([0.80, 0.72, 0.69], much * line * 0.35);
        // Dry air: pale skin that comes off, most in the middle of the lower lip.
        let dry = smooth(
            0.05,
            0.5,
            rough([spot.at[0] * 420.0, at[1] * 190.0, 3.0], 3, 72),
        );
        layer.to(
            [0.80, 0.66, 0.58],
            much * dry * 0.30 * (1.0 - 0.6 * self.has("dark")),
        );
        let paint = self.has("lips");
        layer.to([0.56, 0.25, 0.23], much * paint * (0.80 - 0.15 * line));
        layer.height -= 0.00016 * line * much;
        layer.shine += 0.03 * much + 0.14 * much * paint;
        // Where the lips meet.
        let meet = smooth(0.0016, 0.0, (at[1] - face.mouth[1]).abs());
        layer.stain([0.45, 0.28, 0.26], meet * near * 0.6);
    }

    /// How far a place in the face is from the red of the lips, seen from the front: the lips are high in the middle and end in
    /// the corners.
    pub fn beside_the_lips(&self, side: f32, high: f32) -> f32 {
        let mouth = self.face.mouth;
        let bow = 0.0072 * smooth(mouth[0], mouth[0] * 0.35, side);
        let (above, below) = (mouth[1] + bow, mouth[1] - bow * 1.15);
        let beyond = (side - mouth[0]).max(0.0);
        let far = (high - above).max(below - high).max(0.0);
        (far * far + beyond * beyond).sqrt()
    }

    /// Short hairs below those of the brows, so that no skin shines through.
    fn brows(&self, at: V3, place: V3, front: f32, layer: &mut Layer) {
        let much = brow(&self.face, at) * front;
        let hair = 0.55 + 0.45 * rough([place[0] * 900.0, at[1] * 420.0, 2.0], 2, 81);
        layer.stain([0.50, 0.43, 0.40], much * hair * (0.30 + self.has("brows")));
    }

    fn scars(&self, at: V3, front: f32, layer: &mut Layer) {
        let face = &self.face;
        let (eye, mouth) = (face.eye, face.mouth);
        let lines: [(&str, &[[f32; 2]]); 3] = [
            (
                "scar on the cheek",
                &[
                    [eye[0] + 0.020, eye[1] - 0.020],
                    [eye[0] + 0.006, eye[1] - 0.042],
                    [mouth[0] + 0.004, mouth[1] + 0.010],
                ],
            ),
            (
                "scar on the brow",
                &[
                    [-eye[0] + 0.010, face.brow + 0.030],
                    [-eye[0] - 0.003, face.brow + 0.002],
                    [-eye[0] - 0.007, eye[1] - 0.024],
                ],
            ),
            (
                "scar on the chin",
                &[
                    [0.004, mouth[1] - 0.010],
                    [0.011, mouth[1] - 0.024],
                    [0.010, mouth[1] - 0.040],
                ],
            ),
        ];
        for (name, line) in lines {
            let much = self.has(name);
            if much <= 0.0 {
                continue;
            }
            let (far, along) = to_line([at[0], at[1]], line);
            let wide = 0.0020 + 0.0009 * noise([along * 9.0, 0.0, 0.0], 91);
            let ends = smooth(0.0, 0.12, along) * smooth(1.0, 0.88, along);
            let scar = smooth(wide, wide * 0.4, far) * ends * front;
            let edge = smooth(wide * 2.4, wide, far) * ends * front - scar;
            layer.to([0.80, 0.55, 0.50], scar * much * 0.75);
            layer.stain([0.86, 0.66, 0.60], edge * much * 0.6);
            layer.height -= 0.00045 * scar * much - 0.00025 * edge * much;
            layer.shine += 0.12 * scar * much;
        }
    }

    fn body(&self, spot: &Spot, layer: &mut Layer) {
        let back = spot.marks[BACK];
        let [knuckle, way] = self.face.hand;
        let at = [spot.at[0].abs(), spot.at[1], spot.at[2]];
        let far = dot(sub(at, knuckle), way);
        let arm = smooth(0.35, 0.75, spot.marks[ARM]);
        let hand = smooth(-0.105, -0.085, far) * arm;
        // The sleeves are rolled up in this heat, so the forearms are brown.
        let fore = smooth(-0.36, -0.27, far) * arm;
        layer.stain([0.86, 0.70, 0.60], fore * (0.25 + 0.5 * self.has("sun")));
        // Hands and forearms saw more sun than the rest.
        layer.stain([0.90, 0.82, 0.76], hand * 0.55 * smooth(-0.7, 0.3, back));
        let palm = hand * smooth(-0.1, -0.6, back);
        layer.to(
            [0.80, 0.58, 0.50],
            palm * 0.35 * (1.0 + 0.6 * self.has("dark")),
        );
        if hand <= 0.0 {
            return;
        }
        let over = smooth(0.1, 0.7, back) * hand;
        // Creases across each knuckle, and red on it.
        let fold = smooth(0.05, 0.25, spot.marks[FOLD]);
        layer.stain(BLOOD, over * 0.35 * smooth(0.02, 0.2, -spot.marks[HOLLOW]));
        let across = ridge(far / 0.0036 + 0.5 * noise(times(at, 120.0), 101), 0.16);
        let joint = smooth(-0.25, 0.35, rough(times(at, 75.0), 2, 102));
        layer.height -= 0.00022 * across * over * joint * mix(0.7, 1.5, self.years());
        layer.stain(SHADE, (across * joint * 0.16 + fold * 0.2) * over);
        // Veins below the back of the hand.
        let vein = ridge(
            (at[0] * 0.3 + at[2]) / 0.017 + 0.55 * rough(times(at, 38.0), 2, 103),
            0.15,
        ) * smooth(0.012, -0.012, far)
            * over;
        layer.height += 0.0007 * vein * mix(0.35, 1.1, self.years());
        layer.stain([0.80, 0.86, 0.88], vein * mix(0.25, 0.6, self.years()));
        // The lines of the palm.
        let line = smooth(0.10, 0.0, (rough(times(at, 30.0), 2, 104)).abs());
        layer.stain([0.80, 0.60, 0.55], line * palm * 0.5);
        layer.height -= 0.0004 * line * palm;
        // The nails, with a dark edge around them and dirt below.
        let nail = smooth(0.42, 0.62, spot.marks[NAIL]);
        let edge = smooth(0.12, 0.42, spot.marks[NAIL]) * (1.0 - nail);
        layer.stain([0.62, 0.42, 0.36], edge * 0.75);
        layer.to(
            [0.82, 0.62, 0.55],
            nail * 0.75 * (1.0 - 0.3 * self.has("dark")),
        );
        layer.height += 0.00030 * nail;
        layer.shine = mix(layer.shine, 0.62, nail);
    }

    /// A vest and shorts of old cotton lie on the skin, so that nobody is bare where a garment is missing or torn.
    fn underclothes(&self, spot: &Spot, layer: &mut Layer) {
        let [legs, hip, chest, neck] = self.face.trunk;
        let [side, high, _] = [spot.at[0].abs(), spot.at[1], spot.at[2]];
        let wave = 0.004 * noise(times(spot.at, 30.0), 121);
        // The vest is cut out round at the neck, and two straps go over the shoulders.
        let opening = neck - 0.115 + 0.135 * smooth(0.030, 0.085, side);
        let above = opening - high + wave;
        let arm = 0.42 - spot.marks[ARM];
        let vest = smooth(0.0, 0.003, above)
            * smooth(0.0, 0.10, arm)
            * smooth(
                0.0,
                0.003,
                0.168 - 0.30 * (high - chest - 0.02).max(0.0) - side,
            );
        let vest = vest * smooth(hip + 0.03, hip + 0.033, high);
        let below = high - (legs - 0.17) + wave;
        let shorts = smooth(0.0, 0.003, below) * smooth(hip + 0.055, hip + 0.052, high);
        let shorts = shorts * smooth(0.2, 0.1, spot.marks[ARM]);
        let cloth = vest.max(shorts);
        if cloth <= 0.0 {
            return;
        }
        // The hems are double, and the elastic draws the cloth into folds.
        let hem = smooth(0.016, 0.013, above.min(below.abs())).max(smooth(
            0.016,
            0.013,
            (high - hip - 0.040).abs(),
        ));
        let folds = noise([side * 160.0, high * 26.0, spot.at[2] * 160.0], 122);
        let worn = rough(times(spot.at, 20.0), 3, 123);
        let thread = noise(times(spot.at, 900.0), 124);
        let light = 1.0 + 0.05 * folds + 0.05 * thread + 0.07 * worn - 0.05 * hem;
        layer.to([0.71, 0.67, 0.58].map(|n| n * light), cloth);
        layer.height = mix(
            layer.height,
            0.0007 + 0.0006 * folds + 0.0006 * hem + 0.0001 * thread,
            cloth,
        );
        layer.shine = mix(layer.shine, 0.10, cloth);
    }

    fn dirt(&self, spot: &Spot, layer: &mut Layer) {
        let at = spot.at;
        if spot.marks[INSIDE] > 0.5 {
            return;
        }
        let patch = rough(times(at, 32.0), 4, 111);
        let fold = smooth(0.0, 0.22, spot.marks[HOLLOW]) + smooth(0.04, 0.3, spot.marks[FOLD]);
        let grain = 0.72 + 0.28 * rough(times(at, 320.0), 2, 112);
        let smear = smooth(-0.05, 0.55, patch);
        let hands = smooth(0.2, 0.6, spot.marks[NAIL]) * 0.6 + spot.marks[BACK].abs() * 0.18;
        let much = 0.07 + self.has("dirt");
        let much = much * (smear * 0.75 + fold * 0.7 + 0.12 + hands) * grain;
        layer.to(
            [0, 1, 2].map(|n| layer.colour[n] * 0.35 + DIRT[n] * 0.62),
            much * 0.85,
        );
        layer.shine -= 0.16 * much.min(1.0);
        layer.height += 0.000_06 * much * grain;
    }
}

/// Where the hairs of a brow are, from 0 to 1. X counts from the middle.
pub fn brow(face: &Features, at: V3) -> f32 {
    // From above the inner corner of the eye out and up, and then down to the temple.
    let line = brow_line(face);
    let (far, along) = to_line([at[0], at[1]], &line);
    let thick = mix(0.0052, 0.0022, smooth(0.35, 1.0, along));
    smooth(thick, thick * 0.45, far) * smooth(1.0, 0.93, along) * smooth(0.0, 0.05, along)
}

/// The middle of a brow, from the nose to the temple.
pub fn brow_line(face: &Features) -> [[f32; 2]; 4] {
    let (eye, brow) = (face.eye[0], face.brow);
    [
        [eye - 0.0190, brow - 0.0002],
        [eye - 0.0040, brow + 0.0018],
        [eye + 0.0120, brow + 0.0022],
        [eye + 0.0255, brow - 0.0050],
    ]
}

/// How much a place of the face looks at the sun: up and to the front.
fn spot_up(at: V3, face: Features) -> f32 {
    let from = unit(sub(at, [0.0, face.eye[1] - 0.03, face.head[2]]));
    dot(from, unit([0.0, 0.55, -1.0]))
}

/// 1 at every whole number, and 0 from this far away on: lines side by side.
fn ridge(x: f32, wide: f32) -> f32 {
    let away = (x - x.round()).abs();
    smooth(wide, 0.0, away)
}

/// How far a place is from a bent line, and how far along the line that is, from 0 to 1.
pub fn to_line(at: [f32; 2], line: &[[f32; 2]]) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    let far = |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let all: f32 = line.windows(2).map(|pair| far(pair[0], pair[1])).sum();
    let mut before = 0.0;
    for pair in line.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let way = [b[0] - a[0], b[1] - a[1]];
        let here = far(a, b).max(1e-9);
        let along = ((at[0] - a[0]) * way[0] + (at[1] - a[1]) * way[1]) / (here * here);
        let along = along.clamp(0.0, 1.0);
        let away = far(at, [a[0] + way[0] * along, a[1] + way[1] * along]);
        if away < best.0 {
            best = (away, (before + along * here) / all.max(1e-9));
        }
        before += here;
    }
    best
}
