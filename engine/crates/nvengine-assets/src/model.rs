// SPDX-License-Identifier: GPL-3.0-only

//! Models as engine assets, and what stands in for one.

use std::mem::take;
use std::time::Duration;

use bevy::asset::{Asset, Assets, Handle};
use bevy::ecs::system::{Res, ResMut, SystemParam, SystemParamItem};
use bevy::image::Image;
use bevy::mesh::Mesh;
use bevy::reflect::TypePath;
use bevy::shape::Cuboid;
use nvengine_world::{Portion, Taking};

use crate::convert::EngineAsset;
use crate::loader::AssetLoader;
use crate::material::{DrawnFeatures, Feature, Material, TextureRole};
use crate::report::Gaps;

/// How long a mesh of no size takes on its way to the card. In a place far away, on a Ryzen 7 5800X3D, that was more than its
/// bytes.
const LATER: Duration = Duration::from_micros(30);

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
    /// How long it takes on its way to the graphics card.
    pub(crate) fn later(&self) -> Duration {
        LATER + Portion::on_the_way(self.mesh.get_vertex_buffer_size())
    }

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
    /// Makes parts of as many drafts as the frame has room for, at least of one, and says whether none is left.
    pub(crate) fn make(
        &mut self,
        drafts: &mut Vec<Draft>,
        parts: &mut Vec<Part>,
        gaps: &mut Gaps,
        frame: &Taking,
    ) -> bool {
        let mut left = take(drafts).into_iter();
        for draft in left.by_ref() {
            frame.costs(draft.later());
            parts.push(self.part(draft, gaps));
            if frame.is_over() {
                break;
            }
        }
        *drafts = left.collect();
        drafts.is_empty()
    }

    /// Makes an asset of the mesh, and asks for the textures that the backend looks at. What it does not draw is counted.
    fn part(&mut self, draft: Draft, gaps: &mut Gaps) -> Part {
        let DrawnFeatures(drawn) = *self.drawn;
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
        let has = |role| {
            material
                .texture(role)
                .is_some_and(|one| one.image.is_some())
        };
        let missing = Missing {
            places: !material.textures.iter().any(|one| one.image.is_some()),
            tangents: needed && !has(TextureRole::Direction),
        };
        fill_up(&mut mesh, missing);
        Part {
            mesh: self.meshes.add(mesh),
            colour: material
                .texture(TextureRole::Colour)
                .and_then(|texture| texture.image.clone()),
            look,
            material,
        }
    }
}

/// What the corners of a mesh may get besides a colour. Each is safe only when the shader does not look at it.
#[derive(Debug, Clone, Copy)]
struct Missing {
    /// A place in the texture: only without a texture, or its first pixel would be seen where nothing of it was.
    places: bool,
    /// The way in which the texture goes: only without directions, which are drawn in another way where the file has none.
    tangents: bool,
}

/// Gives the corners of a mesh what those of most others have and its file does not. Nobody sees it. But a backend draws many
/// things at once only when their corners are of one kind.
fn fill_up(mesh: &mut Mesh, missing: Missing) {
    let corners = mesh.count_vertices();
    if !mesh.contains_attribute(Mesh::ATTRIBUTE_COLOR) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0_f32; 4]; corners]);
    }
    if missing.places && !mesh.contains_attribute(Mesh::ATTRIBUTE_UV_0) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0_f32; 2]; corners]);
    }
    if missing.tangents && !mesh.contains_attribute(Mesh::ATTRIBUTE_TANGENT) {
        let along = [1.0_f32, 0.0, 0.0, 1.0];
        mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, vec![along; corners]);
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

    fn later(&self) -> Duration {
        self.drafts.first().map_or_default(Draft::later)
    }

    fn complete_in_parts(
        &mut self,
        needs: &mut SystemParamItem<'_, '_, Self::Needs>,
        frame: &Taking,
    ) -> bool {
        needs.make(&mut self.drafts, &mut self.parts, &mut self.gaps, frame)
    }

    fn gaps(&self) -> Option<&Gaps> {
        Some(&self.gaps)
    }
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;

    /// Whether the corners have a colour, a place in the texture and a way along it, when these may be filled up.
    fn filled(mut mesh: Mesh, places: bool, tangents: bool) -> [bool; 3] {
        fill_up(&mut mesh, Missing { places, tangents });
        [
            Mesh::ATTRIBUTE_COLOR,
            Mesh::ATTRIBUTE_UV_0,
            Mesh::ATTRIBUTE_TANGENT,
        ]
        .map(|kind| mesh.contains_attribute(kind))
    }

    #[test]
    fn corners_get_only_what_nobody_can_see() {
        let bare = || {
            let mut mesh = Mesh::from(Cuboid::from_length(1.0));
            mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0);
            mesh
        };
        assert_eq!(filled(bare(), true, true), [true; 3]);
        // A texture that no corner has a place in stays unseen, and directions without a way are worked out in the picture.
        assert_eq!(filled(bare(), false, false), [true, false, false]);
    }

    #[test]
    fn what_the_file_says_of_a_corner_stays() {
        let mut mesh = Draft::cube().mesh;
        let before = mesh.clone();
        let missing = Missing {
            places: true,
            tangents: true,
        };
        fill_up(&mut mesh, missing);
        for kind in [Mesh::ATTRIBUTE_COLOR, Mesh::ATTRIBUTE_UV_0] {
            let [was, is] = [&before, &mesh].map(|mesh| mesh.attribute(kind));
            assert_eq!(
                was.map(VertexAttributeValues::get_bytes),
                is.map(VertexAttributeValues::get_bytes)
            );
        }
    }
}
