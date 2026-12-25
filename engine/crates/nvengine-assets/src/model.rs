// SPDX-License-Identifier: GPL-3.0-only

//! Models as engine assets, and what stands in for one.

use bevy::asset::{Asset, Assets, Handle};
use bevy::ecs::system::{ResMut, SystemParam, SystemParamItem};
use bevy::image::Image;
use bevy::mesh::Mesh;
use bevy::reflect::TypePath;
use bevy::shape::Cuboid;

use crate::convert::EngineAsset;
use crate::loader::AssetLoader;
use crate::texture::TextureKind;

/// What is seen of a model of the game, with the axes and the unit of `nvengine_world::axes`. It
/// rests: nothing in it moves by itself.
#[derive(Asset, TypePath, Debug, Default)]
pub struct Model {
    /// The parts. All have their place in the model already. A model without one is seen as nothing.
    pub parts: Vec<Part>,
    /// What becomes the parts, when the converter is through.
    drafts: Vec<Draft>,
}

/// A part of a model: one mesh that is drawn in one way.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// Its shape.
    pub mesh: Handle<Mesh>,
    /// Its colours, when it has a texture.
    pub colour: Option<Handle<Image>>,
    /// How it is drawn.
    pub look: Look,
}

/// How a part is drawn, besides its texture.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Look {
    /// No light falls on it: it is seen as it is.
    pub unlit: bool,
    /// It is seen from behind too.
    pub double_sided: bool,
    /// What its alpha does.
    pub alpha: AlphaUse,
}

/// What the alpha of a part does.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum AlphaUse {
    /// Nothing.
    #[default]
    Opaque,
    /// Nothing is drawn where it is below this number, from 0 to 1.
    Cut(f32),
    /// It mixes the part with what is behind it.
    Blend,
}

/// A part before its mesh and its texture are assets.
#[derive(Debug)]
pub(crate) struct Draft {
    pub mesh: Mesh,
    /// The path of the texture in the game.
    pub colour: Option<String>,
    pub look: Look,
}

impl Model {
    pub(crate) const fn of(drafts: Vec<Draft>) -> Self {
        Self {
            parts: Vec::new(),
            drafts,
        }
    }

    #[cfg(test)]
    pub(crate) fn take_drafts(&mut self) -> Vec<Draft> {
        std::mem::take(&mut self.drafts)
    }
}

impl Draft {
    /// A magenta cube of a metre, which nobody mistakes for a model of a mod.
    pub(crate) fn cube() -> Self {
        let mut mesh = Mesh::from(Cuboid::from_length(SIDE));
        let magenta = vec![[1.0, 0.0, 1.0, 1.0]; mesh.count_vertices()];
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, magenta);
        Self {
            mesh,
            colour: None,
            look: Look::default(),
        }
    }
}

/// Where the meshes and the textures of a model go.
#[derive(SystemParam)]
pub struct ModelParts<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    images: AssetLoader<'w, Image>,
}

impl ModelParts<'_> {
    /// Makes an asset of every mesh, and asks for the textures.
    pub(crate) fn make(&mut self, drafts: &mut Vec<Draft>) -> Vec<Part> {
        let parts = drafts.drain(..).map(|draft| Part {
            mesh: self.meshes.add(draft.mesh),
            colour: draft
                .colour
                .map(|path| self.images.load(&path, TextureKind::Colour)),
            look: draft.look,
        });
        parts.collect()
    }
}

/// The side of the placeholder in metres.
const SIDE: f32 = 1.0;

impl EngineAsset for Model {
    type Kind = ();
    type Needs = ModelParts<'static>;

    fn placeholder((): ()) -> Self {
        Self::of(vec![Draft::cube()])
    }

    fn complete(&mut self, needs: &mut SystemParamItem<'_, '_, Self::Needs>) {
        self.parts = needs.make(&mut self.drafts);
    }
}
