// SPDX-License-Identifier: GPL-3.0-only

//! Made-up people in the street. A rule says where each of them is at any moment, so a picture is the same each time. In
//! the game they come from the simulation.

use std::f32::consts::TAU;

use bevy::ecs::system::{Res, ResMut};
use bevy::math::{Vec2, Vec3};
use bevy::time::{Real, Time};
use nvdata_resolve::FormId;
use nvengine_render::{FigureState, Figures, InstanceId};
use nvengine_testkit::person::{Clothes, Stance, body, person, skeleton};
use nvengine_testkit::places::hills;

/// Who is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum People {
    Nobody,
    Stand,
    Walk,
    Run,
    /// Those of all three.
    All,
    /// Forty who walk on one spot, in a square.
    Forty,
    /// All of them as they are seen without a skin.
    Plain,
    /// Three on the floor of a room.
    Room,
}

impl People {
    /// The word for each of them.
    pub fn named(name: &str) -> Option<Self> {
        let all = [
            ("nobody", Self::Nobody),
            ("stand", Self::Stand),
            ("walk", Self::Walk),
            ("run", Self::Run),
            ("all", Self::All),
            ("forty", Self::Forty),
            ("plain", Self::Plain),
            ("room", Self::Room),
        ];
        all.iter()
            .find(|(known, _)| *known == name)
            .map(|(_, people)| *people)
    }

    /// Where they are after so many seconds.
    pub fn at(self, seconds: f32) -> Figures {
        let mut people = Vec::new();
        let has = |one| [one, Self::All, Self::Plain].contains(&self);
        if has(Self::Stand) {
            people.extend(standing(seconds));
        }
        if has(Self::Walk) {
            people.extend(WALKERS.map(|goer| goer.at(seconds)));
        }
        if has(Self::Run) {
            people.extend(RUNNERS.map(|goer| goer.at(seconds)));
        }
        if self == Self::Room {
            people.extend(in_a_room(seconds));
        }
        if self == Self::Forty {
            people.extend(forty(seconds));
        }
        if self == Self::Plain {
            for person in &mut people {
                person.skin = None;
            }
        }
        // No thing of the made-up world has one of these ids.
        let ids = (0x5000..).map(|local| FormId::from_parts(0, local).expect("a form id"));
        Figures(ids.map(InstanceId).zip(people).collect())
    }
}

/// Shows them all in the window.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn go(time: Res<'_, Time<Real>>, mut figures: ResMut<'_, Figures>) {
    *figures = People::All.at(time.elapsed_secs_wrapped());
}

const MODELS: [&str; 6] = [
    "meshes/made/one.nif",
    "meshes/made/two.nif",
    "meshes/made/three.nif",
    "meshes/made/four.nif",
    "meshes/made/five.nif",
    "meshes/made/six.nif",
];

/// Their clothes: hair, skin, shirt, sleeves, trousers and shoes.
const COLOURS: [[u32; 6]; 6] = [
    [
        0x2a_1c14, 0xc6_9474, 0x8a_3b2c, 0x8a_3b2c, 0x3c_4250, 0x2e_241c,
    ],
    [
        0x18_1614, 0x7c_5038, 0xc8_b48c, 0xc8_b48c, 0x4c_4030, 0x20_1c18,
    ],
    [
        0x6a_4a28, 0xd8_a888, 0x3c_5a70, 0xd8_a888, 0x6a_5c48, 0x38_2a20,
    ],
    [
        0x9a_9488, 0xb8_8868, 0x5a_6a3c, 0x5a_6a3c, 0x34_3230, 0x2a_2420,
    ],
    [
        0x3a_2418, 0xa8_7450, 0xd0_c8b8, 0xa8_7450, 0x50_5c74, 0x44_3426,
    ],
    [
        0xb0_8040, 0xe0_b498, 0x70_4a68, 0x70_4a68, 0x80_7050, 0x30_2820,
    ],
];

/// The files of their bones and bodies, for the archive.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let bodies = MODELS.iter().zip(COLOURS).map(|(path, colours)| {
        let parts = colours.map(|colour| {
            let [_, r, g, b] = colour.to_be_bytes();
            [r, g, b].map(|byte| f32::from(byte) / 255.0)
        });
        let [hair, skin, shirt, sleeves, trousers, shoes] = parts;
        let name = path.trim_start_matches("meshes/made/");
        let clothes = Clothes {
            hair,
            skin,
            shirt,
            sleeves,
            trousers,
            shoes,
        };
        body(name.trim_end_matches(".nif"), &clothes)
    });
    std::iter::once(skeleton()).chain(bodies).collect()
}

/// Somebody at this place on the ground, in metres to the east and to the south.
fn somebody(at: Vec2, towards: f32, clothes: usize, stance: &Stance) -> FigureState {
    let high = hills::height(Vec2::new(at.x, -at.y));
    let model = MODELS[clothes % MODELS.len()];
    person(Vec3::new(at.x, high, at.y), towards, &[model], stance)
}

/// Four who stand together and look at each other.
fn standing(seconds: f32) -> [FigureState; 4] {
    let middle = Vec2::new(1.0, 6.3);
    std::array::from_fn(|number| {
        #[allow(clippy::cast_precision_loss, reason = "there are four")]
        let number_of = number as f32;
        // Not quite a square, as nobody stands in one.
        let side = TAU * (number_of / 4.0 + [0.02, -0.04, 0.05, 0.0][number]);
        let at = middle + Vec2::from_angle(side) * [0.8, 0.95, 0.85, 1.0][number];
        let to = middle - at;
        let along = (seconds / 7.0 + number_of * 0.29).fract();
        somebody(at, (-to.x).atan2(-to.y), number, &Stance::stands(along))
    })
}

/// Three who stand in a room, around its table.
fn in_a_room(seconds: f32) -> [FigureState; 3] {
    let places = [
        (Vec2::new(1.5, 1.7), 0.9, 1),
        (Vec2::new(-1.4, 0.3), 4.2, 2),
        (Vec2::new(2.3, -0.9), 1.9, 5),
    ];
    places.map(|(at, towards, clothes)| {
        let along = (seconds / 7.0 + towards).fract();
        let feet = Vec3::new(at.x, 0.0, at.y);
        person(feet, towards, &[MODELS[clothes]], &Stance::stands(along))
    })
}

/// Somebody who goes round the middle of the street.
#[derive(Clone, Copy)]
struct Goer {
    /// How far from the middle, in metres.
    away: f32,
    /// Where they are on the way at the start, from 0 to 1.
    start: f32,
    /// Metres in a second, and on the way of two steps.
    speed: f32,
    steps: f32,
    stance: fn(f32) -> Stance,
    clothes: usize,
}

impl Goer {
    const fn walks(away: f32, start: f32, clothes: usize) -> Self {
        Self {
            away,
            start,
            speed: 1.4,
            steps: 1.4,
            stance: Stance::walks,
            clothes,
        }
    }

    const fn runs(away: f32, start: f32, clothes: usize) -> Self {
        Self {
            away,
            start,
            speed: 4.2,
            steps: 3.0,
            stance: Stance::runs,
            clothes,
        }
    }

    fn at(self, seconds: f32) -> FigureState {
        let way = self.speed * seconds + self.start * TAU * self.away;
        let angle = way / self.away;
        let at = Vec2::from_angle(angle) * self.away;
        let to = at.perp();
        let stance = (self.stance)((way / self.steps).fract());
        somebody(at, (-to.x).atan2(-to.y), self.clothes, &stance)
    }
}

/// They pass the things in the middle of the street outside.
const WALKERS: [Goer; 5] = [
    Goer::walks(9.8, 0.22, 4),
    Goer::walks(10.7, 0.228, 1),
    Goer::walks(10.0, 0.31, 2),
    Goer::walks(10.4, 0.62, 0),
    Goer::walks(9.7, 0.87, 5),
];

const RUNNERS: [Goer; 3] = [
    Goer::runs(12.6, 0.20, 3),
    Goer::runs(13.3, 0.222, 5),
    Goer::runs(12.9, 0.66, 2),
];

fn forty(seconds: f32) -> impl Iterator<Item = FigureState> {
    (0..40_u8).map(move |number| {
        let [east, south] = [number % 8, number / 8].map(f32::from);
        let at = Vec2::new((east - 3.5) * 1.3, -8.0 - south * 1.6);
        // Everybody is at another part of their steps.
        let along = (seconds + f32::from(number) * 0.37).fract();
        // They look to the south, a little aside of each other.
        let towards = TAU / 2.0 + 0.3 * (f32::from(number) * 1.7).sin();
        somebody(at, towards, number.into(), &Stance::walks(along))
    })
}
