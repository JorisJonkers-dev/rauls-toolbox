// SPDX-License-Identifier: GPL-3.0-only
//! What gives birth to particles.

use super::pass::Pass;

/// A modifier that makes particles (claim C28). A variation is how far a particle may be from the number before it.
#[derive(Debug, Clone, PartialEq)]
pub struct Emitter {
    /// How fast a particle is.
    pub speed: f32,
    /// Its variation.
    pub speed_variation: f32,
    /// The first of the two angles of its way.
    pub declination: f32,
    /// Its variation.
    pub declination_variation: f32,
    /// The second one.
    pub planar_angle: f32,
    /// Its variation.
    pub planar_angle_variation: f32,
    /// Red, green, blue and alpha of a new particle.
    pub colour: [f32; 4],
    /// Its size.
    pub radius: f32,
    /// Its variation.
    pub radius_variation: f32,
    /// How long it lives, in seconds.
    pub life: f32,
    /// Its variation.
    pub life_variation: f32,
    /// Where it begins.
    pub shape: EmitterShape,
}

/// Where particles begin. The object is the one whose place and turn the shape has (claim C29).
#[derive(Debug, Clone, PartialEq)]
pub enum EmitterShape {
    /// In a box: `NiPSysBoxEmitter`.
    Box {
        /// Where.
        object: Option<usize>,
        /// Its first side.
        width: f32,
        /// Its second side.
        height: f32,
        /// Its third side.
        depth: f32,
    },
    /// In a cylinder: `NiPSysCylinderEmitter`.
    Cylinder {
        /// Where.
        object: Option<usize>,
        /// How wide it is, from its middle.
        radius: f32,
        /// How long it is.
        height: f32,
    },
    /// In a ball: `NiPSysSphereEmitter`.
    Ball {
        /// Where.
        object: Option<usize>,
        /// How wide it is, from its middle.
        radius: f32,
    },
    /// Along a node and all that is below it: `BSPSysArrayEmitter`.
    Nodes {
        /// The node.
        object: Option<usize>,
    },
    /// On meshes: `NiPSysMeshEmitter` (claim C30).
    Meshes {
        /// The shapes, or nodes with shapes below them.
        meshes: Vec<usize>,
        /// How the first way of a particle is found, by [`FirstWay::ALL`].
        first_way: u32,
        /// From where on the mesh, by [`Emission::ALL`].
        emission: u32,
        /// The way, when the mesh does not give it.
        axis: [f32; 3],
    },
}

/// How a mesh gives a particle its first way, by its number (claim C30).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FirstWay {
    /// Along the normal of the mesh.
    Normal,
    /// By chance.
    Random,
    /// Along the axis of the emitter.
    Axis,
}

/// From where on a mesh particles come, by its number (claim C30).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Emission {
    /// Its vertices.
    Vertices,
    /// The middles of its triangles.
    FaceCentres,
    /// The middles of its edges.
    EdgeCentres,
    /// Anywhere on its triangles.
    Faces,
    /// Anywhere on its edges.
    Edges,
}

impl FirstWay {
    /// All, by their numbers.
    pub const ALL: [Self; 3] = [Self::Normal, Self::Random, Self::Axis];
}

impl Emission {
    /// All, by their numbers.
    pub const ALL: [Self; 5] = [
        Self::Vertices,
        Self::FaceCentres,
        Self::EdgeCentres,
        Self::Faces,
        Self::Edges,
    ];
}

impl EmitterShape {
    pub(super) const fn block(&self) -> &'static str {
        match self {
            Self::Box { .. } => "NiPSysBoxEmitter",
            Self::Cylinder { .. } => "NiPSysCylinderEmitter",
            Self::Ball { .. } => "NiPSysSphereEmitter",
            Self::Nodes { .. } => "BSPSysArrayEmitter",
            Self::Meshes { .. } => "NiPSysMeshEmitter",
        }
    }

    pub(super) const fn usual() -> [Self; 5] {
        let object = None;
        [
            Self::Box {
                object,
                width: 0.0,
                height: 0.0,
                depth: 0.0,
            },
            Self::Cylinder {
                object,
                radius: 0.0,
                height: 0.0,
            },
            Self::Ball {
                object,
                radius: 0.0,
            },
            Self::Nodes { object },
            Self::Meshes {
                meshes: Vec::new(),
                first_way: 0,
                emission: 0,
                axis: [1.0, 0.0, 0.0],
            },
        ]
    }
}

impl Emitter {
    /// What is usual for one with this shape.
    pub(super) const fn new(shape: EmitterShape) -> Self {
        Self {
            speed: 0.0,
            speed_variation: 0.0,
            declination: 0.0,
            declination_variation: 0.0,
            planar_angle: 0.0,
            planar_angle_variation: 0.0,
            colour: [1.0; 4],
            radius: 1.0,
            radius_variation: 0.0,
            life: 0.0,
            life_variation: 0.0,
            shape,
        }
    }

    /// Claims C28 to C30.
    pub(super) fn fields(&mut self, p: &mut impl Pass) {
        p.number(&mut self.speed);
        p.number(&mut self.speed_variation);
        p.number(&mut self.declination);
        p.number(&mut self.declination_variation);
        p.number(&mut self.planar_angle);
        p.number(&mut self.planar_angle_variation);
        p.numbers(&mut self.colour);
        p.number(&mut self.radius);
        p.number(&mut self.radius_variation);
        p.number(&mut self.life);
        p.number(&mut self.life_variation);
        match &mut self.shape {
            EmitterShape::Box {
                object,
                width,
                height,
                depth,
            } => {
                p.object(object);
                p.number(width);
                p.number(height);
                p.number(depth);
            }
            EmitterShape::Cylinder {
                object,
                radius,
                height,
            } => {
                p.object(object);
                p.number(radius);
                p.number(height);
            }
            EmitterShape::Ball { object, radius } => {
                p.object(object);
                p.number(radius);
            }
            EmitterShape::Nodes { object } => p.object(object),
            EmitterShape::Meshes {
                meshes,
                first_way,
                emission,
                axis,
            } => {
                p.meshes(meshes);
                p.choice(first_way, FirstWay::ALL.len());
                p.choice(emission, Emission::ALL.len());
                p.numbers(axis);
            }
        }
    }
}
