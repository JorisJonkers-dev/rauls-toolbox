// SPDX-License-Identifier: GPL-3.0-only

//! The twelve people of the town: who they are, what their faces are like, and what they do where.

use super::cast::RACES;
use super::maths::Chance;
use super::pose::Way;
use super::shapes::number;
use super::skin::{TINTS, Tints, tint};
use crate::kit::{Does, Face, Frame, Map, Person, Spot};
use crate::kits::clothes::outfits::OUTFITS;

/// Somebody of the town.
#[derive(Debug, Clone, Copy)]
pub struct Folk {
    /// The name.
    pub name: &'static str,
    /// The number of the race: 0 is grown, 1 is old.
    pub race: usize,
    /// A woman.
    pub female: bool,
    /// In years.
    pub age: f32,
    /// From 0, thin, to 1, heavy: one of the three for which there are clothes.
    pub weight: f32,
    /// Beside the middle of the sex.
    pub height: f32,
    /// How far the face goes along the shapes that are the same on both sides.
    pub shapes: &'static [(&'static str, f32)],
    /// How much there is of each colour.
    pub tints: &'static [(&'static str, f32)],
    /// The piece of the hair, and that of the brows and the beard.
    pub hair: &'static str,
    /// The pieces besides the hair.
    pub beside: &'static [&'static str],
    /// The colour of the hair.
    pub hair_colour: [u8; 3],
    /// The piece of the eyes.
    pub eyes: &'static str,
    /// How the person stands or sits.
    pub way: Way,
    /// Where the eyes look: so many degrees to the right, and so many up.
    pub gaze: [f32; 2],
    /// The pieces of the clothes. The kit `clothes` makes them.
    pub wears: &'static [&'static str],
    /// The same as the interface has it.
    pub does: Does,
    /// Where.
    pub at: At,
}

/// Where somebody is in the town.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum At {
    /// At a spot of the map for a person.
    Spot(usize),
    /// On a bench of the map, so far from its end.
    Bench(usize, f32),
    /// With the back to a pole of the line, looking to so many degrees.
    Pole(usize, f32),
    /// To the east, to the south, and the turn in degrees.
    Place(f32, f32, f32),
}

impl At {
    /// The place on the map.
    pub fn on(self, map: &Map) -> Frame {
        match self {
            Self::Spot(number) => map.spots(Spot::Person)[number],
            // The seat goes from the front of the bench to the back.
            Self::Bench(number, along) => {
                map.spots(Spot::Bench)[number].on(Frame::at(along, 0.0, 0.24))
            }
            Self::Pole(number, turn) => {
                let pole = map.pole_line()[number];
                let turned = Frame {
                    yaw: turn.to_radians(),
                    ..pole
                };
                turned.on(Frame::at(0.0, 0.0, -0.36))
            }
            Self::Place(east, south, turn) => Frame::at(east, 0.0, south).yaw(turn.to_radians()),
        }
    }
}

/// Everybody. No two are alike, and none is anybody who lives.
#[rustfmt::skip]
pub const FOLK: [Folk; 12] = [
    Folk {
        name: "Walt Hobson", race: 1, female: false, age: 68.0, weight: 0.15, height: 1.01,
        shapes: &[("bent nose", 0.7), ("length of the nose", 0.5), ("cheeks", -0.7), ("bones of the cheeks", 0.5), ("chin", 0.4),
            ("height of the head", 0.4), ("ears", 0.6), ("upper lip", -0.5), ("bags under the eyes", 0.5), ("brows that rise", -0.3)],
        tints: &[("sun", 0.55), ("beard", 0.5), ("dirt", 0.22), ("dark", 0.10)],
        hair: "hair_ring", beside: &["brows_strong", "beard_moustache"], hair_colour: [206, 200, 190], eyes: "eyes_blue",
        wears: OUTFITS[0], gaze: [6.0, -2.0],
        way: Way::AtTheBelt, does: Does::Stands, at: At::Spot(0),
    },
    Folk {
        name: "Rosa Vidal", race: 0, female: true, age: 41.0, weight: 0.85, height: 0.985,
        shapes: &[("cheeks", 0.5), ("fat of the face", 0.4), ("width of the nose", 0.4), ("upper lip", 0.4), ("lower lip", 0.4),
            ("width of the mouth", 0.4), ("bone of the brows", -0.3), ("height of the forehead", -0.3), ("asia", 0.18)],
        tints: &[("dark", 0.34), ("lips", 0.18), ("dirt", 0.08), ("sallow", 0.15)],
        hair: "hair_knot", beside: &["brows_thin"], hair_colour: [52, 38, 30], eyes: "eyes_brown",
        wears: OUTFITS[1], gaze: [-9.0, 1.0],
        way: Way::HandOnHip, does: Does::Stands, at: At::Spot(1),
    },
    Folk {
        name: "Cole Renner", race: 0, female: false, age: 33.0, weight: 0.50, height: 1.03,
        shapes: &[("jaw bones", 0.6), ("corners of the jaw", 0.5), ("width of the chin", 0.4), ("bone of the brows", 0.5),
            ("hump of the nose", 0.5), ("cleft of the chin", 0.5), ("lower lip", -0.2), ("eyes far apart", -0.2)],
        tints: &[("sun", 0.40), ("beard", 0.85), ("dirt", 0.30), ("scar on the cheek", 0.8)],
        hair: "hair_crew", beside: &["brows_strong", "beard_short"], hair_colour: [124, 92, 58], eyes: "eyes_grey",
        wears: OUTFITS[2], gaze: [11.0, 0.0],
        way: Way::ArmsCrossed, does: Does::Leans, at: At::Spot(2),
    },
    Folk {
        name: "Grace Okafor", race: 0, female: true, age: 36.0, weight: 0.50, height: 1.02,
        shapes: &[("africa", 0.92), ("bones of the cheeks", 0.4), ("chin", -0.2), ("height of the head", 0.2), ("round forehead", 0.3)],
        tints: &[("dark", 0.95), ("dirt", 0.06), ("lips", 0.10)],
        hair: "hair_curls", beside: &["brows_thin"], hair_colour: [40, 32, 28], eyes: "eyes_brown",
        wears: OUTFITS[3], gaze: [0.0, -9.0],
        way: Way::InTheHands, does: Does::Works, at: At::Spot(3),
    },
    Folk {
        name: "Otis Grange", race: 1, female: false, age: 72.0, weight: 0.85, height: 0.97,
        shapes: &[("fat of the face", 0.6), ("double chin", 0.6), ("cheeks", 0.5), ("width of the nose", 0.6), ("tip of the nose", 0.3),
            ("width of the head", 0.4), ("lower lip", 0.3), ("heavy lids", 0.4)],
        tints: &[("sun", 0.35), ("dirt", 0.18), ("tired", 0.3)],
        hair: "hair_ring", beside: &["brows_strong", "beard_full"], hair_colour: [168, 160, 150], eyes: "eyes_brown",
        wears: OUTFITS[4], gaze: [-7.0, -3.0],
        way: Way::Sits, does: Does::Sits, at: At::Bench(1, 0.55),
    },
    Folk {
        name: "Mei Tran", race: 0, female: true, age: 27.0, weight: 0.15, height: 0.96,
        shapes: &[("asia", 0.92), ("chin", 0.2), ("width of the chin", -0.3), ("corners of the mouth", 0.2), ("cheeks", 0.2)],
        tints: &[("sallow", 0.30), ("dark", 0.10), ("sun", 0.10), ("dirt", 0.06), ("lips", 0.08)],
        hair: "hair_loose", beside: &["brows_thin"], hair_colour: [36, 30, 28], eyes: "eyes_brown",
        wears: OUTFITS[5], gaze: [4.0, 2.0],
        way: Way::LooksOut, does: Does::Stands, at: At::Spot(5),
    },
    Folk {
        name: "Ramon Duarte", race: 0, female: false, age: 45.0, weight: 0.50, height: 0.99,
        shapes: &[("width of the nose", 0.4), ("bent nose", 0.3), ("cheeks", 0.3), ("lower lip", 0.3), ("width of the head", 0.3),
            ("brows that rise", 0.3), ("bags under the eyes", 0.4), ("asia", 0.15)],
        tints: &[("dark", 0.42), ("beard", 0.7), ("dirt", 0.35), ("tired", 0.25)],
        hair: "hair_back", beside: &["brows_strong", "beard_moustache"], hair_colour: [44, 34, 28], eyes: "eyes_brown",
        wears: OUTFITS[6], gaze: [8.0, -4.0],
        way: Way::RubsTheNeck, does: Does::Stands, at: At::Spot(4),
    },
    Folk {
        name: "Nell Pruitt", race: 1, female: true, age: 66.0, weight: 0.15, height: 0.95,
        shapes: &[("bones of the cheeks", 0.5), ("cheeks", -0.5), ("length of the nose", 0.4), ("tip of the nose", -0.4), ("upper lip", -0.6),
            ("chin", 0.3), ("corners of the mouth", -0.3), ("ears", 0.4)],
        tints: &[("pale", 0.45), ("freckles", 0.35), ("sun", 0.20), ("dirt", 0.05)],
        hair: "hair_knot", beside: &["brows_thin"], hair_colour: [198, 192, 186], eyes: "eyes_grey",
        wears: OUTFITS[7], gaze: [-5.0, -8.0],
        way: Way::Bent, does: Does::Walks { to: [-17.0, -44.0] }, at: At::Place(-17.0, -26.0, 180.0),
    },
    Folk {
        name: "Hank Tolliver", race: 0, female: false, age: 52.0, weight: 0.85, height: 1.015,
        shapes: &[("fat of the face", 0.4), ("double chin", 0.4), ("bridge of the nose", 0.5), ("wings of the nose", 0.4),
            ("jaw bones", 0.4), ("height of the forehead", 0.4), ("size of the eyes", -0.3)],
        tints: &[("sun", 0.80), ("beard", 0.45), ("dirt", 0.25), ("scar on the brow", 0.7)],
        hair: "hair_parted", beside: &["brows_strong"], hair_colour: [120, 104, 88], eyes: "eyes_blue",
        wears: OUTFITS[8], gaze: [-10.0, -5.0],
        way: Way::Thinks, does: Does::Stands, at: At::Place(-6.4, -21.0, 90.0),
    },
    Folk {
        name: "Lena Marsh", race: 0, female: true, age: 29.0, weight: 0.50, height: 1.0,
        shapes: &[("tip of the nose", 0.3), ("length of the nose", 0.15), ("bones of the cheeks", 0.5), ("lower lip", 0.3), ("cheeks", -0.45),
            ("fat of the face", -0.4), ("width of the chin", -0.1), ("height of the chin", 0.35)],
        tints: &[("pale", 0.30), ("freckles", 0.95), ("sun", 0.30), ("dirt", 0.12)],
        hair: "hair_waves", beside: &["brows_thin"], hair_colour: [156, 88, 48], eyes: "eyes_green",
        wears: OUTFITS[9], gaze: [7.0, -6.0],
        way: Way::SitsBent, does: Does::Sits, at: At::Bench(2, 1.10),
    },
    Folk {
        name: "Perry Stroud", race: 0, female: false, age: 58.0, weight: 0.15, height: 1.025,
        shapes: &[("cheeks", -0.9), ("fat of the face", -0.4), ("length of the nose", 0.5), ("width of the nose", -0.4),
            ("ears that stand off", 0.7), ("height of the chin", 0.5), ("temples", -0.5), ("corners of the mouth", -0.4)],
        tints: &[("sun", 0.30), ("beard", 0.9), ("dirt", 0.40), ("tired", 0.6), ("sallow", 0.25)],
        hair: "hair_back", beside: &["brows_strong", "beard_short"], hair_colour: [146, 134, 120], eyes: "eyes_grey",
        wears: OUTFITS[10], gaze: [12.0, 2.0],
        way: Way::AtAWall, does: Does::Leans, at: At::Pole(2, 270.0),
    },
    Folk {
        name: "Ida Kessler", race: 0, female: true, age: 55.0, weight: 0.85, height: 0.99,
        shapes: &[("fat of the face", 0.3), ("width of the nose", 0.2), ("bent nose", 0.3), ("lower jaw", 0.3),
            ("width of the mouth", 0.3), ("bags under the eyes", 0.5), ("double chin", 0.3), ("upper lip", -0.3)],
        tints: &[("sun", 0.45), ("freckles", 0.25), ("dirt", 0.10), ("lips", 0.22), ("burn", 0.0)],
        hair: "hair_waves", beside: &["brows_thin"], hair_colour: [150, 138, 126], eyes: "eyes_blue",
        wears: OUTFITS[11], gaze: [-4.0, 0.0],
        way: Way::BehindTheBack, does: Does::Walks { to: [6.8, -84.0] }, at: At::Place(6.8, -72.0, 0.0),
    },
];

impl Folk {
    /// The name in small letters, for files.
    pub fn file(&self) -> String {
        self.name.to_ascii_lowercase().replace(' ', "_")
    }

    /// The editor id, as the town makes it of a name.
    pub fn editor_id(&self) -> String {
        format!("Town{}", self.name.replace(' ', ""))
    }

    /// The words of the interface for the same person.
    pub fn person(&self) -> Person {
        Person {
            name: self.name,
            race: RACES[self.race].0,
            female: self.female,
            age: self.age,
            weight: self.weight,
            face: self.face(),
            hair: self.hair,
            hair_colour: self.hair_colour,
            eyes: self.eyes,
            wears: self.wears.to_vec(),
            does: self.does,
        }
    }

    /// How much there is of each colour in the skin.
    pub fn colours(&self) -> Tints {
        let mut tints = [0.0; TINTS];
        for (name, much) in self.tints {
            tints[tint(name)] = *much;
        }
        // The old race has its years already.
        if self.race == 0 {
            tints[tint("years")] = ((self.age - 26.0) / 40.0).clamp(0.0, 0.9);
        }
        tints
    }

    /// The numbers of the face. No face is the same on both sides, and each has a little of everything.
    pub fn face(&self) -> Face {
        let mut face = Face::default();
        let seed = self
            .name
            .bytes()
            .fold(700, |sum, byte| sum * 31 % 65_521 + u32::from(byte));
        let mut chance = Chance::new(seed);
        for much in &mut face.shape[4..] {
            *much = chance.between(-0.14, 0.14);
        }
        for much in &mut face.shape_uneven {
            *much = chance.between(-0.22, 0.22);
        }
        for (name, much) in self.shapes {
            face.shape[number(name)] = *much;
        }
        // The race of the old is made for seventy years, the other one for less than thirty.
        face.shape[number("age")] = if self.race == 0 {
            ((self.age - 28.0) / 42.0).clamp(0.0, 0.8)
        } else {
            (self.age - 70.0) / 42.0
        };
        // The body has the weight of a person, and the face a part of it.
        face.shape[number("weight")] = (self.weight - 0.5) * 0.7;
        for (much, tint) in face.colour.iter_mut().zip(self.colours()) {
            *much = tint;
        }
        face
    }
}
