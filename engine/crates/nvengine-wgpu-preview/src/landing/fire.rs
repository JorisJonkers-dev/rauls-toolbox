// SPDX-License-Identifier: GPL-3.0-only

//! The camp fire beside the road: stones and logs, and over them flames, smoke and sparks. And the mist on the ground.
//!
//! An emitter names a file, whose systems of particles play. Here code makes what such a file would say. Lengths in it are in the
//! units of a file, of which 70 are a metre, and up is Z.

use std::f32::consts::{PI, TAU};
use std::time::Duration;

use bevy::math::{Quat, Vec3};
use nvdata_nif::model::Transform;
use nvdata_nif::motion::{Channel, Movement};
use nvdata_nif::particles::{
    Controller, Data, DataKind, Drives, Emitter, EmitterShape, Field, Frames, Modifier,
    ModifierKind, Object, ObjectKind, Particles, System, SystemKind,
};
use nvdata_nif::surface::{
    AlphaRule, Edges, Fade, Lighting, Material, Shader, ShaderKind, Surface, Timing,
};
use nvengine_assets::TextureKind;
use nvengine_render::place::{EmitterState, LampState};

use super::paint::{rough, texture};
use super::shape::Shape;
use super::textures::Textures;
use super::{PLAIN, Piece, file, smooth};

/// The name of the model with the stones and the logs. What burns has the same path, as in a game.
pub const NAME: &str = "camp-fire";
/// Where it is: to the east and to the south.
pub const AT: [f32; 2] = [9.0, -18.4];
/// The name of the mist, which has no model.
pub const MIST: &str = "ground-mist";
/// Where the middle of it is, to the east and to the south: by the crates.
pub const MIST_AT: [f32; 2] = [-6.4, -10.8];
/// How old it is. Nothing moves in a preview, and by then the smoke is as high as it gets.
pub const AGE: Duration = Duration::from_secs(20);

/// Plays the particles with this name at a place.
pub fn emitter(name: &str, place: Vec3) -> EmitterState {
    EmitterState {
        model: super::model(name),
        place,
        rotation: Quat::IDENTITY,
        size: 1.0,
        seed: 7,
        born: Duration::ZERO,
        limit: None,
        share: 1.0,
    }
}

/// The light that it throws on what is around it.
pub fn lamp(place: Vec3) -> LampState {
    LampState {
        place: place + Vec3::Y * 0.7,
        colour: Vec3::new(2.3, 1.05, 0.32),
        radius: 9.0,
        exponent: 1.0,
        shadow: false,
        spot: None,
        walls: None,
    }
}

/// Stones in a ring, and logs that lean on each other.
pub fn hearth() -> Vec<Piece> {
    let (mut stones, mut logs) = <(Shape, Shape)>::default();
    for number in 0..11_u8 {
        let part = f32::from(number);
        let odd = (part * 2.4).sin();
        let turned = Quat::from_rotation_y(part / 11.0 * TAU);
        let place = turned * Vec3::Z * (0.5 + 0.03 * odd) + Vec3::Y * 0.05;
        let sides = Vec3::new(0.23 + 0.04 * odd, 0.17 + 0.05 * odd, 0.19);
        let turned = turned * Quat::from_rotation_z(odd * 0.3) * Quat::from_rotation_x(odd * 0.5);
        stones.block(place, sides, turned, 1.0);
    }
    for number in 0..6_u8 {
        let turned = Quat::from_rotation_y(f32::from(number) / 6.0 * TAU + 0.3);
        let foot = turned * Vec3::new(0.0, 0.03, 0.36);
        let top = turned * Vec3::new(0.05, 0.42, -0.05);
        logs.bar(foot, top, 0.085);
    }
    vec![(stones, "rock", PLAIN), (logs, "dry-wood", PLAIN)]
}

/// The pictures of what burns: four flames and four puffs of smoke, two in each row, and one spark.
pub fn pictures() -> Textures {
    let of_four = |one: fn([f32; 2], u32) -> [f32; 4]| {
        move |[u, v]: [f32; 2]| {
            let number = u32::from(u >= 0.5) + 2 * u32::from(v >= 0.5);
            one([u * 2.0 % 1.0, v * 2.0 % 1.0], number)
        }
    };
    let spark = |[u, v]: [f32; 2]| {
        let away = (u - 0.5).hypot(v - 0.5) * 2.0;
        [1.0, 1.0, 1.0, (1.0 - away).clamp(0.0, 1.0).powf(1.6)]
    };
    let all = [
        ("flames", texture(true, of_four(flame))),
        ("smoke", texture(true, of_four(puff))),
        ("spark", texture(true, spark)),
    ];
    all.map(|(name, image)| (name, TextureKind::Colour, image))
        .into()
}

/// How far a place is from the sides of its picture, so that no square is seen.
fn inside([x, y]: [f32; 2]) -> f32 {
    let away = |part: f32| (part - 0.5).abs() * 2.0;
    smooth(1.0, 0.76, away(x)) * smooth(1.0, 0.84, away(y))
}

/// A tongue of fire with a hollow foot and loose tips.
fn flame(at: [f32; 2], number: u32) -> [f32; 4] {
    let [x, y] = at;
    let up = 1.0 - y;
    let sway = rough([x * 0.5, y * 0.8], 3, 310 + number) - 0.5;
    let small = rough(at, 5, 320 + number) - 0.5;
    let beside = (x - 0.5) * 2.0 + (sway * 1.3 + small * 0.6) * (0.25 + up);
    let wide = 0.62 * (up * 3.4).min(1.0).sqrt() * (1.0 - up).max(0.0).powf(0.75);
    let body = smooth(1.0, 0.1, beside.abs() / wide.max(0.01));
    let threads = rough([x, y * 0.45], 7, 330 + number);
    let torn = smooth(0.2 + 0.26 * up, 0.6 + 0.2 * up, threads);
    [1.0, 1.0, 1.0, body * (0.25 + 0.95 * torn) * inside(at)]
}

/// A puff of smoke: thin at its edge, with folds that have a light and a dark side.
fn puff(at: [f32; 2], number: u32) -> [f32; 4] {
    let [x, y] = at;
    let folds = |x: f32, y: f32| rough([x, y], 3, 340 + number);
    let fine = rough(at, 8, 350 + number);
    let away = (x - 0.5).hypot(y - 0.5) * 2.0 + (folds(x, y) - 0.5) * 1.1;
    let thick = smooth(1.0, 0.05, away) * (0.35 + 0.9 * fine) * inside(at);
    // What is above a fold is in its light.
    let over = folds(x - 0.02, y - 0.05);
    let light = 0.78 + (folds(x, y) - over) * 1.6 + (fine - 0.5) * 0.25;
    [light, light, light, thick]
}

/// One system of the fire, before it gets the shape that a file has.
struct Burns {
    texture: &'static str,
    /// The most particles, and how many there are for each second.
    most: u16,
    rate: f32,
    emitter: Emitter,
    /// What moves and changes them on their way.
    modifiers: Vec<ModifierKind>,
    /// They are added to the light, as fire is. Otherwise they are mixed with what is behind, in the light that falls on them.
    glows: bool,
    /// Its picture is one of four.
    is_of_four: bool,
    /// How high over the ground they begin.
    up: f32,
}

/// Particles that rise from a round place with this radius, so fast, so large and for so long, each with how much it varies.
fn from_a_ring(
    radius: f32,
    [speed, speed_variation]: [f32; 2],
    [size, size_variation]: [f32; 2],
    [life, life_variation]: [f32; 2],
    declination_variation: f32,
) -> Emitter {
    Emitter {
        speed,
        speed_variation,
        declination: 0.0,
        declination_variation,
        planar_angle: 0.0,
        planar_angle_variation: PI,
        colour: [1.0; 4],
        radius: size,
        radius_variation: size_variation,
        life,
        life_variation,
        shape: EmitterShape::Cylinder {
            object: None,
            radius,
            height: 3.0,
        },
    }
}

/// Warm air pulls up.
const fn rises(strength: f32) -> ModifierKind {
    ModifierKind::Gravity {
        object: None,
        axis: [0.0, 0.0, 1.0],
        decay: 0.0,
        strength,
        force: 0,
        turbulence: 0.0,
        turbulence_scale: 1.0,
        in_world: true,
    }
}

const fn pulled(magnitude: f32, field: Field) -> ModifierKind {
    ModifierKind::Field {
        object: None,
        magnitude,
        attenuation: 0.0,
        ends: false,
        end: None,
        field,
    }
}

const fn turns(speed: f32, angle_variation: f32) -> ModifierKind {
    ModifierKind::Rotation {
        speed,
        speed_variation: speed * 0.6,
        angle: 0.0,
        angle_variation,
        either_way: true,
        any_axis: false,
        axis: [1.0, 0.0, 0.0],
    }
}

const fn shrinks(grow: f32, fade: f32) -> ModifierKind {
    ModifierKind::GrowAndFade {
        grow,
        grow_generation: 0,
        fade,
        fade_generation: 0,
        scale: 0.0,
    }
}

/// Three colours one after the other, with the parts of a life at which each goes over into the next one.
const fn colours(
    [fade_in, fade_out]: [f32; 2],
    [first_end, first_start, second_end, second_start]: [f32; 4],
    colours: [[f32; 4]; 3],
) -> ModifierKind {
    ModifierKind::SimpleColour {
        fade_in,
        fade_out,
        first_end,
        first_start,
        second_end,
        second_start,
        colours,
    }
}

/// Each particle begins with any of the four pictures and keeps it.
const ANY_PICTURE: ModifierKind = ModifierKind::Frames(Frames {
    start: 0.0,
    start_variation: 64.0,
    end: 3.0,
    loop_start: 0.0,
    loop_start_variation: 0.0,
    count: 0.0,
    count_variation: 0.0,
});

/// What burns: flames, smoke over them, and sparks.
pub fn burns() -> Particles {
    let grey = |value: f32, alpha: f32| [value, value, value, alpha];
    let flames = Burns {
        texture: "flames",
        most: 80,
        rate: 55.0,
        emitter: from_a_ring(13.0, [34.0, 14.0], [17.0, 5.0], [0.75, 0.25], 0.35),
        modifiers: vec![
            rises(70.0),
            shrinks(0.12, 0.45),
            turns(0.3, 0.25),
            ANY_PICTURE,
            colours(
                [0.12, 0.55],
                [0.1, 0.45, 0.5, 0.95],
                [
                    [1.0, 0.86, 0.55, 0.0],
                    [1.0, 0.55, 0.16, 0.75],
                    [0.75, 0.16, 0.03, 0.0],
                ],
            ),
        ],
        glows: true,
        is_of_four: true,
        up: 10.0,
    };
    let smoke = Burns {
        texture: "smoke",
        most: 200,
        rate: 11.0,
        emitter: from_a_ring(9.0, [42.0, 10.0], [13.0, 3.5], [6.5, 1.5], 0.18),
        modifiers: vec![
            rises(4.0),
            pulled(9.0, Field::Turbulence { frequency: 0.7 }),
            ModifierKind::Scale {
                scales: vec![0.7, 1.4, 2.1, 2.7, 3.2],
            },
            turns(0.18, PI),
            ANY_PICTURE,
            colours(
                [0.14, 0.3],
                [0.0, 0.3, 0.3, 1.0],
                [grey(0.32, 0.0), grey(0.42, 0.26), grey(0.55, 0.0)],
            ),
        ],
        glows: false,
        is_of_four: true,
        up: 62.0,
    };
    let sparks = Burns {
        texture: "spark",
        most: 60,
        rate: 16.0,
        emitter: from_a_ring(12.0, [95.0, 45.0], [0.8, 0.3], [1.9, 0.9], 0.4),
        modifiers: vec![
            rises(14.0),
            pulled(190.0, Field::Turbulence { frequency: 5.0 }),
            shrinks(0.0, 0.5),
            colours(
                [0.0, 0.6],
                [0.1, 0.6, 0.6, 1.0],
                [
                    [1.0, 0.85, 0.5, 1.0],
                    [1.0, 0.5, 0.12, 1.0],
                    [0.9, 0.2, 0.03, 0.0],
                ],
            ),
        ],
        glows: true,
        is_of_four: false,
        up: 16.0,
    };
    together(NAME, vec![flames, smoke, sparks])
}

/// A mist that lies on the ground, in large puffs that go through it and through the crates.
pub fn mist() -> Particles {
    let grey = |alpha: f32| [0.62, 0.64, 0.66, alpha];
    let puffs = Burns {
        texture: "smoke",
        most: 60,
        rate: 5.0,
        emitter: from_a_ring(130.0, [2.0, 1.0], [62.0, 16.0], [9.0, 2.0], PI),
        modifiers: vec![
            turns(0.05, PI),
            ANY_PICTURE,
            colours(
                [0.2, 0.3],
                [0.0, 0.3, 0.3, 1.0],
                [grey(0.0), grey(0.85), grey(0.0)],
            ),
        ],
        glows: false,
        is_of_four: true,
        up: 22.0,
    };
    together(MIST, vec![puffs])
}

/// These systems under one name, as a file has them.
fn together(name: &str, all: Vec<Burns>) -> Particles {
    let whole = Object {
        name: name.to_owned(),
        in_model: true,
        ..Object::default()
    };
    let objects = all.iter().map(|one| Object {
        name: one.texture.to_owned(),
        parent: Some(0),
        transform: Transform {
            translation: [0.0, 0.0, one.up],
            ..Transform::default()
        },
        in_model: true,
        kind: ObjectKind::System,
        ..Object::default()
    });
    Particles {
        objects: [whole].into_iter().chain(objects).collect(),
        systems: (1..)
            .zip(all)
            .map(|(object, one)| one.system(object))
            .collect(),
        left_out: Vec::new(),
        only_listed: Vec::new(),
    }
}

impl Burns {
    /// The system as a file has it.
    fn system(self, object: usize) -> System {
        let named = |name: &str, order: u32, kind: ModifierKind| Modifier {
            name: name.to_owned(),
            order,
            active: true,
            kind,
        };
        let death = ModifierKind::AgeAndDeath {
            spawns: false,
            spawner: None,
        };
        let begin = [
            named("Death", 0, death),
            named("Emitter", 1000, ModifierKind::Emitter(self.emitter)),
        ];
        let others = self.modifiers.into_iter();
        let others = others.map(|kind| named("", 3000, kind));
        let end = [named("Move", 6000, ModifierKind::Position)];
        let modifiers: Vec<_> = begin.into_iter().chain(others).chain(end).collect();
        let kind = if self.glows {
            ShaderKind::NoLighting(Edges(0), Fade::default())
        } else {
            ShaderKind::Lighting(Lighting {
                edges: Edges(0),
                ..Lighting::default()
            })
        };
        // The source by its alpha, and what is behind as it is (0) or by the rest of the alpha (7).
        let behind = if self.glows { 0 } else { 7 };
        let quarters = [[0.0, 0.0], [0.5, 0.0], [0.0, 0.5], [0.5, 0.5]];
        let quarters = quarters.map(|[left, top]| [left, 0.5, top, 0.5]);
        System {
            object,
            kind: SystemKind::Plain,
            surface: Surface {
                shader: Some(Shader {
                    kind,
                    ..Shader::default()
                }),
                material: Some(Material::default()),
                alpha: Some(AlphaRule {
                    flags: 1 | 6 << 1 | behind << 5,
                    threshold: 0,
                }),
                ..Surface::default()
            },
            textures: vec![file(self.texture)],
            data: Some(Data {
                frames: if self.is_of_four {
                    quarters.to_vec()
                } else {
                    Vec::new()
                },
                ..Data::new(DataKind::Plain, self.most)
            }),
            in_world: true,
            listed: modifiers.len(),
            modifiers,
            controllers: births(self.rate),
        }
    }
}

/// The controllers that let an emitter make so many particles for each second.
fn births(rate: f32) -> Vec<Controller> {
    let timing = Timing {
        start: Some(0.0),
        stop: Some(1.0),
        ..Timing::default()
    };
    let rate = Movement::Number(Channel {
        rest: Some([rate]),
        curve: None,
    });
    let births = Drives::Births {
        modifier: "Emitter".to_owned(),
        rate: Some(rate),
        runs: None,
        targets: None,
    };
    [births, Drives::Update]
        .map(|drives| Controller { timing, drives })
        .into()
}
