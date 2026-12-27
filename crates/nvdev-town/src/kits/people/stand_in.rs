// SPDX-License-Identifier: GPL-3.0-only

//! What stands in for the model when nobody fetched it: a person of round tubes with the same names, so that every file
//! and every record is there, offline and in every test. It says of itself that it stands in, and nobody takes it for a
//! person: it has a head with a nose, hands with fingers, and no face.

use super::maths::{Chance, V3, add, cross, dab, long, mix, plus, sub, times, unit};
use super::mesh::{Corner, Source, Target};
use super::source;
use crate::kit::sine_and_cosine;

/// How many points go around a tube.
const AROUND: u8 = 16;

/// A ring of a tube: its middle, and how wide it is to the side and to the front.
type Ring = (V3, [f32; 2]);

/// The middle of the head.
const HEAD: V3 = [0.0, 1.68, -0.03];
/// The middle of the left eye. The other one is on the other side.
const EYE: V3 = [-0.031, 1.685, -0.108];
/// Where the lips meet.
const MOUTH: V3 = [0.0, 1.625, -0.118];
const NOSE: V3 = [0.0, 1.652, -0.135];

struct Maker {
    source: Source,
}

fn count(n: usize) -> u32 {
    u32::try_from(n).expect("a stand-in has few points")
}

impl Maker {
    fn quad(&mut self, group: &str, face: [Corner; 4]) {
        let faces = self.source.groups.entry(group.to_owned()).or_default();
        faces.push(face);
    }

    /// A tube through some rings, closed at both ends. `across` and `front` are the two ways of its rings, and `front` is
    /// `across` times the way from ring to ring, or the tube is inside out. `picture` says
    /// where a part of the way around and a ring lie in the picture.
    fn tube(
        &mut self,
        rings: &[Ring],
        [across, front]: [V3; 2],
        picture: impl Fn(f32, usize) -> [f32; 2],
    ) {
        let source = &mut self.source;
        let [points, places] = [count(source.at.len()), count(source.uv.len())];
        let around = f32::from(AROUND);
        for (number, (middle, [wide, deep])) in rings.iter().enumerate() {
            for side in 0..=AROUND {
                let share = f32::from(side) / around;
                source.uv.push(picture(share, number));
                if side < AROUND {
                    let [sine, cosine] = sine_and_cosine(share * std::f32::consts::TAU);
                    source.at.push(plus(
                        plus(*middle, across, sine * wide),
                        front,
                        cosine * deep,
                    ));
                }
            }
        }
        let ends = [rings[0].0, rings[rings.len() - 1].0];
        let caps = count(source.at.len());
        source.at.extend(ends);
        let corner = |ring: u32, side: u8| -> Corner {
            [
                points + ring * u32::from(AROUND) + u32::from(side % AROUND),
                places + ring * (u32::from(AROUND) + 1) + u32::from(side),
            ]
        };
        let last = count(rings.len()) - 1;
        for side in 0..AROUND {
            for ring in 0..last {
                let low = [corner(ring, side), corner(ring, side + 1)];
                let high = [corner(ring + 1, side), corner(ring + 1, side + 1)];
                self.quad("body", [low[0], low[1], high[1], high[0]]);
            }
            let [a, b] = [corner(0, side), corner(0, side + 1)];
            self.quad("body", [[caps, a[1]], b, a, a]);
            let [a, b] = [corner(last, side), corner(last, side + 1)];
            self.quad("body", [[caps + 1, a[1]], a, b, b]);
        }
    }

    /// A small square that marks a place, or stands for something small.
    fn square(&mut self, group: &str, middle: V3, [wide, high]: [f32; 2]) {
        let source = &mut self.source;
        let [points, places] = [count(source.at.len()), count(source.uv.len())];
        for (x, y) in [(1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            source.at.push(add(middle, [x * wide, y * high, 0.0]));
            source.uv.push([0.5 + x * 0.4, 0.5 - y * 0.4]);
        }
        self.quad(group, [0, 1, 2, 3].map(|n| [points + n, places + n]));
    }

    fn joint(&mut self, name: &str, at: V3) {
        self.square(&format!("joint-{name}"), at, [0.005, 0.005]);
    }

    /// The trunk, the neck and the head.
    fn middle(&mut self) {
        // Its rings go up, so they go around the other way: a tube shows its outside.
        let (across, front) = ([-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
        let mut rings: Vec<Ring> = [
            (0.88, 0.10, 0.09),
            (0.95, 0.165, 0.11),
            (1.05, 0.15, 0.105),
            (1.15, 0.145, 0.105),
            (1.25, 0.16, 0.12),
            (1.35, 0.17, 0.12),
            (1.42, 0.155, 0.10),
            (1.46, 0.09, 0.075),
            (1.49, 0.062, 0.062),
            (1.52, 0.056, 0.058),
        ]
        .map(|(y, wide, deep)| ([0.0, y, -0.01], [wide, deep]))
        .to_vec();
        let trunk = rings.len();
        for step in 0_u8..=20 {
            let y = 1.555 + 0.012 * f32::from(step);
            let up = (y - HEAD[1]) / 0.128;
            let round = (1.0 - up * up).max(0.02).sqrt();
            rings.push(([0.0, y, HEAD[2]], [0.077 * round, 0.095 * round]));
        }
        let all = rings.len();
        let first = self.source.at.len();
        self.tube(&rings, [across, front], |share, ring| {
            let share = 1.0 - share;
            #[allow(clippy::cast_precision_loss, reason = "a few rings")]
            let high = |from: usize, to: usize| (ring - from) as f32 / (to - from) as f32;
            if ring >= trunk {
                [
                    mix(0.99, 0.645, high(trunk, all - 1)),
                    mix(0.19, 0.85, share),
                ]
            } else if ring >= 6 {
                [mix(0.23, 0.53, share), mix(0.19, 0.03, high(6, trunk - 1))]
            } else {
                [mix(0.02, 0.60, share), mix(0.70, 0.30, high(0, 5))]
            }
        });
        for at in &mut self.source.at[first..] {
            // A nose, so that one sees where it looks.
            let far = long(sub(*at, NOSE)) / 0.022;
            at[2] -= 0.022 * dab(far * 0.6) * f32::from(u8::from(at[0].abs() < 0.02));
        }
        for (name, at) in [
            ("ground", [0.0, 0.0, 0.0]),
            ("pelvis", [0.0, 0.97, -0.01]),
            ("spine-4", [0.0, 1.05, 0.02]),
            ("spine-3", [0.0, 1.12, 0.015]),
            ("spine-1", [0.0, 1.32, 0.03]),
            ("neck", [0.0, 1.50, -0.01]),
            ("head", [0.0, 1.615, -0.03]),
            ("head-2", [0.0, 1.77, -0.03]),
        ] {
            self.joint(name, at);
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "a table: the rings of an arm, a hand, a leg and a foot"
    )]
    fn limbs(&mut self, side: f32, s: &str) {
        let at = |x: f32, y: f32, z: f32| [side * x, y, z];
        let ways = |way: V3| {
            let across = unit(cross(way, [0.0, 0.0, -1.0]));
            [across, unit(cross(across, way))]
        };
        // Both sides of the picture of the body, below the trunk.
        let column = if side < 0.0 { 0.02 } else { 0.18 };
        let arm = [
            at(0.17, 1.41, -0.02),
            at(0.34, 1.21, -0.02),
            at(0.47, 1.09, -0.19),
        ];
        let palm = at(0.52, 1.035, -0.275);
        let upper = ways(sub(arm[1], arm[0]));
        let rings = [
            (arm[0], [0.05, 0.05]),
            (plus(times(arm[0], 0.5), arm[1], 0.5), [0.046, 0.046]),
            (arm[1], [0.04, 0.04]),
            (plus(times(arm[1], 0.5), arm[2], 0.5), [0.036, 0.036]),
            (arm[2], [0.028, 0.022]),
        ];
        self.tube(&rings, upper, |share, ring| {
            #[allow(clippy::cast_precision_loss, reason = "five rings")]
            let along = ring as f32 / 4.0;
            [column + 0.14 * share, mix(0.76, 0.86, along)]
        });
        let way = unit(sub(palm, arm[2]));
        let across = unit(cross(way, [0.0, 1.0, 0.0]));
        let hand = [across, unit(cross(across, way))];
        let patch = if side < 0.0 { 0.37 } else { 0.57 };
        let palms = [(arm[2], [0.028, 0.020]), (palm, [0.040, 0.014])];
        self.tube(&palms, hand, |share, ring| {
            [patch + 0.18 * share, if ring == 0 { 0.985 } else { 0.90 }]
        });
        for (name, joint) in [
            ("clavicle", at(0.04, 1.43, -0.03)),
            ("shoulder", arm[0]),
            ("elbow", arm[1]),
            ("hand", arm[2]),
        ] {
            self.joint(&format!("{s}-{name}"), joint);
        }
        for finger in 0_u8..5 {
            // The thumb begins at the wrist and is the innermost one.
            let place = 0.034 - 0.017 * f32::from(finger);
            let inwards = if long(sub(palm, plus(palm, across, -side))) > 0.0 {
                -side
            } else {
                side
            };
            let first = if finger == 0 {
                plus(plus(arm[2], way, 0.035), across, 0.036 * inwards)
            } else {
                plus(palm, across, place * inwards)
            };
            let goes = if finger == 0 {
                unit(plus(way, across, 0.7 * inwards))
            } else {
                way
            };
            let joints = [0.0, 1.0, 2.0, 3.0].map(|n| plus(first, goes, n * 0.025));
            let rings = joints.map(|joint| (joint, [0.0085, 0.0085]));
            let left = patch + 0.036 * f32::from(finger);
            self.tube(&rings, hand, |share, ring| {
                #[allow(clippy::cast_precision_loss, reason = "four rings")]
                let along = ring as f32 / 3.0;
                [left + 0.032 * share, mix(0.88, 0.80, along)]
            });
            for (number, joint) in joints.into_iter().enumerate() {
                self.joint(&format!("{s}-finger-{}-{}", finger + 1, number + 1), joint);
            }
        }
        let leg = [
            at(0.09, 0.94, 0.0),
            at(0.13, 0.50, -0.02),
            at(0.16, 0.085, 0.0),
        ];
        let foot = [at(0.17, 0.035, -0.10), at(0.18, 0.030, -0.17)];
        let rings = [
            (leg[0], [0.085, 0.085]),
            (plus(times(leg[0], 0.5), leg[1], 0.5), [0.072, 0.075]),
            (leg[1], [0.055, 0.058]),
            (plus(times(leg[1], 0.5), leg[2], 0.5), [0.048, 0.052]),
            (leg[2], [0.036, 0.040]),
        ];
        self.tube(
            &rings,
            [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0]],
            |share, ring| {
                #[allow(clippy::cast_precision_loss, reason = "five rings")]
                let along = ring as f32 / 4.0;
                [column + 0.14 * share, mix(0.87, 0.94, along)]
            },
        );
        let rings = [
            (at(0.155, 0.045, 0.045), [0.032, 0.040]),
            (foot[0], [0.045, 0.032]),
            (at(0.183, 0.024, -0.20), [0.040, 0.020]),
        ];
        self.tube(&rings, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], |share, ring| {
            #[allow(clippy::cast_precision_loss, reason = "three rings")]
            let along = ring as f32 / 2.0;
            [column + 0.14 * share, mix(0.95, 0.99, along)]
        });
        for (name, joint) in [
            ("upper-leg", leg[0]),
            ("knee", leg[1]),
            ("ankle", leg[2]),
            ("foot-1", foot[0]),
            ("foot-2", foot[1]),
        ] {
            self.joint(&format!("{s}-{name}"), joint);
        }
    }

    /// Eyes, lashes, teeth and a tongue.
    fn inside(&mut self) {
        for (s, side) in [("l", 1.0), ("r", -1.0)] {
            let eye = [EYE[0] * side, EYE[1], EYE[2]];
            self.square(&format!("helper-{s}-eye"), eye, [0.0085, 0.0085]);
            for (band, up) in [("1", 0.007), ("2", -0.007)] {
                let at = add(eye, [0.0, up, -0.010]);
                self.square(&format!("helper-{s}-eyelashes-{band}"), at, [0.012, 0.002]);
            }
        }
        for (name, up) in [
            ("upper-teeth", 0.004),
            ("lower-teeth", -0.006),
            ("tongue", -0.002),
        ] {
            self.square(
                &format!("helper-{name}"),
                add(MOUTH, [0.0, up, 0.030]),
                [0.018, 0.004],
            );
        }
    }

    /// Something for each target of the list: a bump on the head at a place that its name decides.
    fn targets(&mut self) {
        let names = source::files().into_iter().filter_map(|file| {
            let name = file.path.strip_prefix("targets/")?;
            name.strip_suffix(".target")
        });
        for name in names {
            let target = self.target(name);
            self.source.targets.insert(name.to_owned(), target);
        }
    }

    fn target(&self, name: &str) -> Target {
        let points = (0_u32..).zip(&self.source.at);
        if name.contains("universal") {
            // Heavier and thinner people.
            let much = match name {
                _ if name.contains("maxweight") => 0.045,
                _ if name.contains("minweight") => -0.022,
                _ => 0.0,
            };
            let round = points.filter(|(_, at)| at[0].abs() < 0.2 && (0.9..1.42).contains(&at[1]));
            return round
                .map(|(point, at)| (point, times(unit([at[0], 0.0, at[2]]), much)))
                .collect();
        }
        let mut chance = Chance::new(
            name.bytes()
                .fold(9, |sum, byte| sum * 31 % 65_521 + u32::from(byte)),
        );
        let side = match name.rsplit('/').next().unwrap_or_default() {
            word if word.starts_with("l-") || word.ends_with("-l") => Some(-1.0),
            word if word.starts_with("r-") || word.ends_with("-r") => Some(1.0),
            _ => None,
        };
        // The same place and way on both sides.
        let place = match name {
            _ if name.contains("lip-volume") => MOUTH,
            _ if name.contains("ear-") && name.starts_with("ears") => [0.078, 1.68, HEAD[2]],
            _ if name.starts_with("nose") => NOSE,
            _ => [chance.between(0.0, 0.05), chance.between(1.57, 1.78), -0.11],
        };
        let much = if name.starts_with("macro") {
            0.016
        } else {
            0.008
        };
        let way = [0; 3].map(|_: u8| chance.between(-1.0, 1.0) * much);
        let wide = if name.contains("lip-volume") {
            0.022
        } else {
            0.030
        };
        let moved = points.filter_map(|(point, at)| {
            let on = side.unwrap_or(if at[0] < 0.0 { -1.0 } else { 1.0 });
            let far = long(sub(*at, [place[0] * on, place[1], place[2]])) / wide;
            let much = if far < 1.0 { 1.0 - far * far } else { 0.0 };
            (much > 0.0).then(|| (point, times([way[0] * on, way[1], way[2]], much)))
        });
        moved.collect()
    }
}

/// The stand-in.
pub fn person() -> Source {
    let mut maker = Maker {
        source: Source {
            stands_in: true,
            ..Source::default()
        },
    };
    maker.middle();
    maker.limbs(-1.0, "l");
    maker.limbs(1.0, "r");
    maker.inside();
    maker.targets();
    maker.source
}
