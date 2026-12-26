// SPDX-License-Identifier: GPL-3.0-only

//! Models as engine assets, and what stands in for one.

use bevy::asset::{Asset, Assets, Handle};
use bevy::ecs::system::{Res, ResMut, SystemParam, SystemParamItem};
use bevy::image::Image;
use bevy::mesh::Mesh;
use bevy::reflect::TypePath;
use bevy::shape::Cuboid;

use crate::convert::EngineAsset;
use crate::loader::AssetLoader;
use crate::material::{DrawnFeatures, Feature, Material, TextureRole};
use crate::report::Gaps;

/// What is seen of a model of the game, with the axes and the unit of `nvengine_world::axes`. It
/// rests: nothing in it moves by itself.
#[derive(Asset, TypePath, Debug, Default)]
pub struct Model {
    /// The parts. All have their place in the model already. A model without one is seen as nothing.
    pub parts: Vec<Part>,
    /// What becomes the parts, when the converter is through.
    drafts: Vec<Draft>,
    /// What of the file is not shown.
    gaps: Gaps,
}

/// A part of a model: one mesh that is drawn in one way.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// Its shape.
    pub mesh: Handle<Mesh>,
    /// Its colours, when it has a texture.
    pub colour: Option<Handle<Image>>,
    /// How it is drawn, in short: what a plain picture has.
    pub look: Look,
    /// All that its file says of how it looks. The two fields before it say a part of the same.
    pub material: Material,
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
    /// Where the texture goes on each corner, for the directions of a texture: the way in which its
    /// first number grows, and on which side of it and the normal the second one does.
    pub tangents: Option<Vec<[f32; 4]>>,
    pub look: Look,
    /// Its textures have paths and no picture yet.
    pub material: Material,
}

impl Model {
    pub(crate) const fn of(drafts: Vec<Draft>, gaps: Gaps) -> Self {
        Self {
            parts: Vec::new(),
            drafts,
            gaps,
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
            tangents: None,
            look: Look::default(),
            material: Material::default(),
        }
    }
}

/// Where the meshes and the textures of a model go.
#[derive(SystemParam)]
pub struct ModelParts<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    images: AssetLoader<'w, Image>,
    drawn: Res<'w, DrawnFeatures>,
}

impl ModelParts<'_> {
    /// Makes an asset of every mesh, and asks for the textures that the backend looks at. What it does not
    /// draw is counted.
    pub(crate) fn make(&mut self, drafts: &mut Vec<Draft>, gaps: &mut Gaps) -> Vec<Part> {
        let DrawnFeatures(drawn) = *self.drawn;
        let parts = drafts.drain(..).map(|draft| {
            let Draft {
                mut mesh,
                tangents,
                look,
                mut material,
            } = draft;
            for feature in material.features().without(drawn).iter() {
                gaps.add(feature.name());
            }
            for at in 0..material.textures.len() {
                let role = material.textures[at].role;
                let looked_at = role.feature().is_none_or(|feature| drawn.has(feature));
                if looked_at && material.looks_at(role) {
                    let texture = &mut material.textures[at];
                    texture.image = Some(self.images.load(&texture.path, texture.kind));
                }
            }
            let needed = drawn.has(Feature::Directions) || drawn.has(Feature::Parallax);
            if let Some(tangents) = tangents.filter(|_| needed) {
                mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
            }
            Part {
                mesh: self.meshes.add(mesh),
                colour: material
                    .texture(TextureRole::Colour)
                    .and_then(|texture| texture.image.clone()),
                look,
                material,
            }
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
        Self::of(vec![Draft::cube()], Gaps::default())
    }

    fn complete(&mut self, needs: &mut SystemParamItem<'_, '_, Self::Needs>) {
        self.parts = needs.make(&mut self.drafts, &mut self.gaps);
    }

    fn gaps(&self) -> Option<&Gaps> {
        Some(&self.gaps)
    }
}
