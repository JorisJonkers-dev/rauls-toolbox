// SPDX-License-Identifier: GPL-3.0-only

//! A camp fire, a chimney, steam and dust, made up in code as the files of a game would have them. The tests of this crate use
//! them, and those of the crate that draws them with its example.
//!
//! Lengths are in the units of a file, of which 70 are a metre, and up is Z.

use nvdata_nif::model::Transform;
use nvdata_nif::motion::{Channel, Movement};
use nvdata_nif::particles::{
    Controller, Data, DataKind, Drives, Emitter, EmitterShape, Field, Frames, Modifier,
    ModifierKind, Object, ObjectKind, Particles, System, SystemKind,
};
use nvdata_nif::surface::{
    AlphaRule, Edges, Fade, Lighting, Material, Shader, ShaderKind, Surface, Timing,
};

/// What of a system differs from one effect to the next.
#[derive(Debug, Clone)]
pub struct Made {
    pub name: &'static str,
    pub texture: &'static str,
    pub kind: SystemKind,
    /// The most particles, and how many there are for each second.
    pub most: u16,
    pub rate: f32,
    pub emitter: Emitter,
    /// Everything between the birth and the last move.
    pub modifiers: Vec<ModifierKind>,
    /// Whether it is added to the light. Otherwise it is mixed with what is behind it.
    pub adds: bool,
    pub is_lit: bool,
    /// Pictures in each row and each column of its texture.
    pub pictures: [u8; 2],
}

/// An emitter of which nothing varies.
pub fn emitter(shape: EmitterShape) -> Emitter {
    Emitter {
        speed: 0.0,
        speed_variation: 0.0,
        declination: 0.0,
        declination_variation: 0.0,
        planar_angle: 0.0,
        planar_angle_variation: std::f32::consts::PI,
        colour: [1.0; 4],
        radius: 1.0,
        radius_variation: 0.0,
        life: 1.0,
        life_variation: 0.0,
        shape,
    }
}

/// The controllers that let an emitter make so many particles for each second.
pub fn births(rate: f32) -> Vec<Controller> {
    let rate = Movement::Number(Channel {
        rest: Some([rate]),
        curve: None,
    });
    let timing = Timing {
        start: Some(0.0),
        stop: Some(1.0),
        ..Timing::default()
    };
    let drives = Drives::Births {
        modifier: "Emitter".to_owned(),
        rate: Some(rate),
        runs: None,
        targets: None,
    };
    let update = Drives::Update;
    [drives, update]
        .map(|drives| Controller { timing, drives })
        .into()
}

fn modifier(name: &str, order: u32, kind: ModifierKind) -> Modifier {
    Modifier {
        name: name.to_owned(),
        order,
        active: true,
        kind,
    }
}

impl Made {
    /// The system as a file has it.
    pub fn system(&self, object: usize) -> System {
        let death = ModifierKind::AgeAndDeath {
            spawns: false,
            spawner: None,
        };
        let mut modifiers = vec![
            modifier("Death", 0, death),
            modifier("Emitter", 1000, ModifierKind::Emitter(self.emitter.clone())),
        ];
        let others = self.modifiers.iter().cloned();
        modifiers.extend(others.map(|kind| modifier("", 3000, kind)));
        modifiers.push(modifier("Move", 6000, ModifierKind::Position));
        let [across, down] = self.pictures.map(f32::from);
        let mut frames = Vec::new();
        if self.pictures != [1, 1] {
            for row in 0..self.pictures[1] {
                for column in 0..self.pictures[0] {
                    let corner = [f32::from(column) / across, f32::from(row) / down];
                    frames.push([corner[0], 1.0 / across, corner[1], 1.0 / down]);
                }
            }
        }
        let kind = match self.kind {
            SystemKind::Strips => DataKind::Strips {
                points: 4,
                start_cap: 0.0,
                end_cap: 0.0,
                depth_first: false,
            },
            _ => DataKind::Plain,
        };
        let shader = if self.is_lit {
            ShaderKind::Lighting(Lighting {
                edges: Edges(0),
                ..Lighting::default()
            })
        } else {
            ShaderKind::NoLighting(Edges(0), Fade::default())
        };
        // The source by its alpha, and what is behind as it is (0) or by the rest of the alpha (7).
        let behind = if self.adds { 0 } else { 7 };
        System {
            object,
            kind: self.kind,
            surface: Surface {
                shader: Some(Shader {
                    kind: shader,
                    ..Shader::default()
                }),
                material: Some(Material::default()),
                alpha: Some(AlphaRule {
                    flags: 1 | 6 << 1 | behind << 5,
                    threshold: 0,
                }),
                ..Surface::default()
            },
            textures: vec![format!("textures\\made\\{}.dds", self.texture)],
            data: Some(Data {
                frames,
                ..Data::new(kind, self.most)
            }),
            in_world: true,
            listed: modifiers.len(),
            modifiers,
            controllers: births(self.rate),
        }
    }
}

/// A file with these systems, each this high above the place of the model.
pub fn file(systems: &[(Made, f32)]) -> Particles {
    let mut objects = vec![Object {
        name: "Effect".to_owned(),
        in_model: true,
        ..Object::default()
    }];
    for (made, up) in systems {
        objects.push(Object {
            name: made.name.to_owned(),
            parent: Some(0),
            transform: Transform {
                translation: [0.0, 0.0, *up],
                ..Transform::default()
            },
            in_model: true,
            kind: ObjectKind::System,
            ..Object::default()
        });
    }
    let systems = systems.iter().enumerate();
    Particles {
        objects,
        systems: systems.map(|(at, (made, _))| made.system(at + 1)).collect(),
        left_out: Vec::new(),
        only_listed: Vec::new(),
    }
}

const fn grey(value: f32, alpha: f32) -> [f32; 4] {
    [value, value, value, alpha]
}

/// Each particle begins with any of the pictures and keeps it.
fn any_picture(count: u8) -> ModifierKind {
    ModifierKind::Frames(Frames {
        start: 0.0,
        start_variation: 64.0,
        end: f32::from(count - 1),
        loop_start: 0.0,
        loop_start_variation: 0.0,
        count: 0.0,
        count_variation: 0.0,
    })
}

fn turns(speed: f32, any_angle: bool) -> ModifierKind {
    ModifierKind::Rotation {
        speed,
        speed_variation: speed * 0.6,
        angle: 0.0,
        angle_variation: if any_angle {
            std::f32::consts::PI
        } else {
            0.25
        },
        either_way: true,
        any_axis: false,
        axis: [1.0, 0.0, 0.0],
    }
}

/// Warm air pulls up.
fn rises(strength: f32) -> ModifierKind {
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

fn shakes(magnitude: f32, frequency: f32) -> ModifierKind {
    ModifierKind::Field {
        object: None,
        magnitude,
        attenuation: 0.0,
        ends: false,
        end: None,
        field: Field::Turbulence { frequency },
    }
}

fn grows(grow: f32, fade: f32) -> ModifierKind {
    ModifierKind::GrowAndFade {
        grow,
        grow_generation: 0,
        fade,
        fade_generation: 0,
        scale: 0.0,
    }
}

/// Tongues of fire over a hearth as wide as this.
pub fn flames(radius: f32) -> Made {
    let round = EmitterShape::Cylinder {
        object: None,
        radius,
        height: 2.0,
    };
    Made {
        name: "Flames",
        texture: "flames",
        kind: SystemKind::Plain,
        most: 80,
        rate: 55.0,
        emitter: Emitter {
            speed: 34.0,
            speed_variation: 14.0,
            declination_variation: 0.35,
            radius: 17.0,
            radius_variation: 5.0,
            life: 0.75,
            life_variation: 0.25,
            ..emitter(round)
        },
        modifiers: vec![
            rises(70.0),
            // The fire gets narrower towards its top.
            ModifierKind::Field {
                object: None,
                magnitude: 40.0,
                attenuation: 0.0,
                ends: false,
                end: None,
                field: Field::Gravity {
                    direction: [0.0, 0.0, 1.0],
                },
            },
            grows(0.12, 0.45),
            turns(0.3, false),
            any_picture(4),
            ModifierKind::SimpleColour {
                fade_in: 0.12,
                fade_out: 0.55,
                first_end: 0.1,
                first_start: 0.45,
                second_end: 0.5,
                second_start: 0.95,
                colours: [
                    [1.0, 0.86, 0.55, 0.0],
                    [1.0, 0.55, 0.16, 0.75],
                    [0.75, 0.16, 0.03, 0.0],
                ],
            },
        ],
        adds: true,
        is_lit: false,
        pictures: [2, 2],
    }
}

/// Smoke that rises and gets wider.
pub fn smoke(radius: f32, size: f32, rate: f32) -> Made {
    let round = EmitterShape::Cylinder {
        object: None,
        radius,
        height: 4.0,
    };
    Made {
        name: "Smoke",
        texture: "smoke",
        kind: SystemKind::Plain,
        most: 200,
        rate,
        emitter: Emitter {
            speed: 42.0,
            speed_variation: 10.0,
            declination_variation: 0.18,
            radius: size,
            radius_variation: size * 0.25,
            life: 6.5,
            life_variation: 1.5,
            ..emitter(round)
        },
        modifiers: vec![
            rises(4.0),
            shakes(9.0, 0.7),
            ModifierKind::Scale {
                scales: vec![0.7, 1.4, 2.1, 2.7, 3.2],
            },
            turns(0.18, true),
            any_picture(4),
            ModifierKind::Wind { strength: 0.35 },
            ModifierKind::SimpleColour {
                fade_in: 0.14,
                fade_out: 0.3,
                first_end: 0.0,
                first_start: 0.3,
                second_end: 0.3,
                second_start: 1.0,
                colours: [grey(0.32, 0.0), grey(0.42, 0.22), grey(0.55, 0.0)],
            },
        ],
        adds: false,
        is_lit: true,
        pictures: [2, 2],
    }
}

/// Sparks that jump out of a fire.
pub fn sparks(radius: f32) -> Made {
    let round = EmitterShape::Cylinder {
        object: None,
        radius,
        height: 2.0,
    };
    Made {
        name: "Sparks",
        texture: "spark",
        kind: SystemKind::Strips,
        most: 60,
        rate: 16.0,
        emitter: Emitter {
            speed: 95.0,
            speed_variation: 45.0,
            declination_variation: 0.4,
            radius: 0.5,
            radius_variation: 0.2,
            life: 1.9,
            life_variation: 0.9,
            ..emitter(round)
        },
        modifiers: vec![
            rises(14.0),
            shakes(190.0, 5.0),
            ModifierKind::Wind { strength: 0.3 },
            grows(0.0, 0.5),
            // A trail is as long as the way of a twentieth of a second.
            ModifierKind::StripUpdate { step: 0.0125 },
            ModifierKind::SimpleColour {
                fade_in: 0.0,
                fade_out: 0.6,
                first_end: 0.1,
                first_start: 0.6,
                second_end: 0.6,
                second_start: 1.0,
                colours: [
                    [1.0, 0.85, 0.5, 1.0],
                    [1.0, 0.5, 0.12, 1.0],
                    [0.9, 0.2, 0.03, 0.0],
                ],
            },
        ],
        adds: false,
        is_lit: false,
        pictures: [1, 1],
    }
}

/// Dust that hangs in a box with these sides.
pub fn dust([width, height, depth]: [f32; 3], rate: f32) -> Made {
    let sides = EmitterShape::Box {
        object: None,
        width,
        height,
        depth,
    };
    Made {
        name: "Dust",
        texture: "dust",
        kind: SystemKind::Plain,
        most: 2000,
        rate,
        emitter: Emitter {
            speed: 3.0,
            speed_variation: 2.0,
            declination_variation: std::f32::consts::PI,
            radius: 0.42,
            radius_variation: 0.26,
            life: 9.0,
            life_variation: 3.0,
            ..emitter(sides)
        },
        modifiers: vec![
            shakes(1.5, 0.6),
            ModifierKind::Wind { strength: 0.1 },
            ModifierKind::SimpleColour {
                fade_in: 0.2,
                fade_out: 0.7,
                first_end: 0.0,
                first_start: 0.0,
                second_end: 1.0,
                second_start: 1.0,
                colours: [0.0, 0.75, 0.0].map(|alpha| [1.0, 0.92, 0.76, alpha]),
            },
        ],
        adds: true,
        is_lit: false,
        pictures: [1, 1],
    }
}

/// A camp fire: tongues of fire, smoke over them, and sparks.
pub fn camp_fire() -> Particles {
    file(&[
        (flames(13.0), 10.0),
        (smoke(9.0, 13.0, 9.0), 62.0),
        (sparks(12.0), 16.0),
    ])
}
