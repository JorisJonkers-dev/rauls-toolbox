// SPDX-License-Identifier: GPL-3.0-only
//! A system of particles and its data.

use super::controllers::Controller;
use super::modifiers::Modifier;
use super::pass::Pass;
use crate::surface::Surface;

/// A system of particles (claim C1).
#[derive(Debug, Clone, PartialEq)]
pub struct System {
    /// Its number in [`Particles::objects`](super::Particles::objects), which has its name and its place.
    pub object: usize,
    /// Its type.
    pub kind: SystemKind,
    /// All that its properties say, as for a shape.
    pub surface: Surface,
    /// The paths of its textures, by their slot.
    pub textures: Vec<String>,
    /// Its data, when the file has them.
    pub data: Option<Data>,
    /// Whether a particle is born into the world, and does not go with the system afterwards.
    pub in_world: bool,
    /// Its modifiers, in the order of its list. Behind them come those that only another modifier names. Where one names
    /// another, it is by the number in this list.
    pub modifiers: Vec<Modifier>,
    /// How many of them are in its list.
    pub listed: usize,
    /// What changes it with the time, in the order of the chain.
    pub controllers: Vec<Controller>,
}

/// The type of a system. All have the same fields (claim C1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SystemKind {
    /// `NiParticleSystem`: flat pictures that turn with the camera.
    #[default]
    Plain,
    /// `NiMeshParticleSystem`: models.
    Meshes,
    /// `BSStripParticleSystem`: strips.
    Strips,
}

/// The data of a system (claims C2 to C5). What a yes or a no is about is a list that files of these games do not have:
/// whether each particle has one of its own.
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a byte of the file with a meaning of its own"
)]
pub struct Data {
    /// The most particles that there may be at once.
    pub most: u16,
    /// Places.
    pub places: bool,
    /// The flags of a list of vertices. Bit 0 stands for places in a texture.
    pub flags: u16,
    /// Normals.
    pub normals: bool,
    /// The middle of the ball around all of them when the file was written.
    pub centre: [f32; 3],
    /// How wide that ball is, from its middle.
    pub reach: f32,
    /// Colours.
    pub colours: bool,
    /// Radii.
    pub radii: bool,
    /// How many particles there were when the file was written.
    pub active: u16,
    /// Sizes.
    pub sizes: bool,
    /// Turns.
    pub turns: bool,
    /// Angles of a turn.
    pub angles: bool,
    /// Axes of a turn.
    pub axes: bool,
    /// Numbers of a picture.
    pub pictures: bool,
    /// The pictures in the texture, each as four numbers (claim C8).
    pub frames: Vec<[f32; 4]>,
    /// Speeds of a turn.
    pub turn_speeds: bool,
    /// What only its type has.
    pub kind: DataKind,
}

/// The type of the data of a system, with the fields that only it has.
#[derive(Debug, Clone, PartialEq)]
pub enum DataKind {
    /// `NiPSysData`.
    Plain,
    /// `NiMeshPSysData` (claim C4).
    Meshes {
        /// How many models are kept ready.
        pool: u32,
        /// Whether they are made with the file.
        fills: bool,
        /// How many models each generation has.
        generations: Vec<u32>,
        /// The node with the models.
        model: Option<usize>,
    },
    /// `BSStripPSysData` (claim C5).
    Strips {
        /// The most points of a strip.
        points: u16,
        /// The size of its beginning.
        start_cap: f32,
        /// The size of its end.
        end_cap: f32,
        /// Whether its depth is drawn before it.
        depth_first: bool,
    },
}

impl SystemKind {
    /// All.
    pub const ALL: [Self; 3] = [Self::Plain, Self::Meshes, Self::Strips];

    /// The name of its block, for one who counts them.
    #[must_use]
    pub const fn block(self) -> &'static str {
        match self {
            Self::Plain => "NiParticleSystem",
            Self::Meshes => "NiMeshParticleSystem",
            Self::Strips => "BSStripParticleSystem",
        }
    }
}

impl DataKind {
    /// The name of its block, for one who counts them.
    #[must_use]
    pub const fn block(&self) -> &'static str {
        match self {
            Self::Plain => "NiPSysData",
            Self::Meshes { .. } => "NiMeshPSysData",
            Self::Strips { .. } => "BSStripPSysData",
        }
    }
}

impl Data {
    /// Data of a type for so many particles, and nothing else.
    #[must_use]
    pub const fn new(kind: DataKind, most: u16) -> Self {
        Self {
            most,
            places: true,
            flags: 0,
            normals: false,
            centre: [0.0; 3],
            reach: 0.0,
            colours: false,
            radii: false,
            active: 0,
            sizes: false,
            turns: false,
            angles: false,
            axes: false,
            pictures: false,
            frames: Vec::new(),
            turn_speeds: false,
            kind,
        }
    }

    /// What is usual for one of this type. Nothing for a type that is not known.
    pub(super) fn usual(kind: &[u8]) -> Option<Self> {
        let all = [
            DataKind::Plain,
            DataKind::Meshes {
                pool: 0,
                fills: false,
                generations: Vec::new(),
                model: None,
            },
            DataKind::Strips {
                points: 0,
                start_cap: 0.0,
                end_cap: 0.0,
                depth_first: false,
            },
        ];
        let mut all = all.into_iter();
        let kind = all.find(|one| one.block().as_bytes() == kind)?;
        Some(Self::new(kind, 0))
    }

    /// Claims C2 to C5.
    pub(super) fn fields(&mut self, p: &mut impl Pass) {
        p.word(&mut 0); // a number that is always 0
        p.short(&mut self.most);
        // Only an older file has the lists themselves (claim C3).
        let saved = if p.stream() < 34 { self.most } else { 0 };
        let of = |there: bool| if there { saved } else { 0 };
        p.short(&mut 0); // how the lists are kept
        p.switch(&mut self.places);
        p.passed_over(of(self.places), 12);
        p.short(&mut self.flags);
        p.switch(&mut self.normals);
        p.passed_over(of(self.normals), 12);
        let tangents = self.normals && self.flags >> 12 & 1 != 0;
        p.passed_over(of(tangents), 24);
        p.numbers(&mut self.centre);
        p.number(&mut self.reach);
        p.switch(&mut self.colours);
        p.passed_over(of(self.colours), 16);
        p.passed_over(of(self.flags & 1 != 0), 8);
        p.short(&mut 0); // whether the lists change
        p.word(&mut { u32::MAX }); // a link to more data of a vertex
        p.switch(&mut self.radii);
        p.short(&mut self.active);
        p.switch(&mut self.sizes);
        p.switch(&mut self.turns);
        p.switch(&mut self.angles);
        p.switch(&mut self.axes);
        p.switch(&mut self.pictures);
        p.frames(&mut self.frames);
        p.switch(&mut self.turn_speeds);
        match &mut self.kind {
            DataKind::Plain => {}
            DataKind::Meshes {
                pool,
                fills,
                generations,
                model,
            } => {
                p.word(pool);
                p.switch(fills);
                p.words(generations);
                p.model(model);
            }
            DataKind::Strips {
                points,
                start_cap,
                end_cap,
                depth_first,
            } => {
                p.short(points);
                p.number(start_cap);
                p.number(end_cap);
                p.switch(depth_first);
            }
        }
    }
}
