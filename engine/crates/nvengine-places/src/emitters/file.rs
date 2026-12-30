// SPDX-License-Identifier: GPL-3.0-only

//! What a model has that gives particles: systems of its own, and nodes that fasten another model by a number.

use bevy::asset::Asset;
use bevy::math::{Mat3, Quat, Vec3};
use bevy::reflect::TypePath;
use nvdata_nif::model::Transform;
use nvdata_nif::particles::Particles;
use nvengine_assets::{ConvertCtx, Converter, EngineAsset};
use nvengine_particles::places;
use nvengine_world::axes::{direction_to_bevy, to_bevy};

/// What gives particles in one file. One that has nothing of it, that is missing or that cannot be read is an empty one: the
/// reader of what is drawn says what is wrong with a file.
#[derive(Asset, TypePath, Debug, Clone, PartialEq, Default)]
pub struct Gives {
    /// Whether it has systems of particles.
    pub has_systems: bool,
    /// Its nodes with a number.
    pub nodes: Vec<Node>,
}

/// A place in a model at which an addon node stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    /// The number of the addon node.
    pub number: u32,
    /// Where it is in the model, with the axes and the unit of the scene.
    pub place: Vec3,
    /// How it is turned in the model.
    pub rotation: Quat,
    /// How many times larger it is.
    pub size: f32,
}

impl Node {
    fn new(number: u32, place: &Transform) -> Self {
        // The axes of the scene in the model, turned there, and back in the scene.
        let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| {
            let units = nvengine_world::axes::to_plugin(axis);
            let along = Transform {
                translation: [0.0; 3],
                scale: 1.0,
                rotation: place.rotation,
            };
            direction_to_bevy(along.point(units)).normalize_or_zero()
        });
        let turn = Quat::from_mat3(&Mat3::from_cols_array_2d(&axes.map(|axis| axis.to_array())));
        Self {
            number,
            place: to_bevy(place.translation),
            rotation: if turn.is_finite() {
                turn.normalize()
            } else {
                Quat::IDENTITY
            },
            size: place.scale,
        }
    }
}

impl EngineAsset for Gives {
    type Kind = ();
    type Needs = ();

    fn placeholder((): ()) -> Self {
        Self::default()
    }
}

/// Reads [`Gives`] from a model.
#[derive(Debug)]
pub struct GivesConverter;

/// Whether a file names a type of block with this in its name. Most models of a game have none, so they are not read a second
/// time.
fn names(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

impl Converter for GivesConverter {
    const EXTENSION: &'static str = "nif";
    type Out = Gives;

    fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<Gives, String> {
        if !names(bytes, b"ParticleSystem") && !names(bytes, b"BSValueNode") {
            return Ok(Gives::default());
        }
        let Ok(particles) = Particles::read(bytes) else {
            return Ok(Gives::default());
        };
        let objects = particles.objects.iter().zip(places(&particles));
        let nodes = objects.filter_map(|(object, place)| {
            let number = object.addon.filter(|_| object.in_model)?;
            Some(Node::new(number, &place))
        });
        Ok(Gives {
            has_systems: !particles.systems.is_empty(),
            nodes: nodes.collect(),
        })
    }
}
