// SPDX-License-Identifier: GPL-3.0-only

//! What is different in a model on one person: its textures, the shape and the colour of the face, and the parts that are not
//! shown.

use bevy::asset::{Assets, Handle};
use bevy::ecs::system::{Res, SystemParam};
use bevy::image::Image;
use bevy::mesh::Mesh;
use nvengine_assets::material::Shading;
use nvengine_assets::{
    AssetLoader, FaceColours, FaceShapes, Part, Skeleton, SkinnedModel, TextureKind,
};
use nvengine_render::{ModelChanges, PartsOf, SkinModel};

/// The files of one model on one person.
pub struct Files {
    pub model: Handle<SkinnedModel>,
    pub textures: Vec<(PartsOf, Handle<Image>)>,
    pub shapes: Option<Handle<FaceShapes>>,
    pub colours: Option<Handle<FaceColours>>,
}

impl Files {
    /// Whether something is worked out for this person alone.
    pub fn has_face(&self) -> bool {
        self.shapes.is_some() || self.colours.is_some()
    }

    /// The texture that a part has instead of its own.
    pub fn texture(&self, name: &str, part: &Part) -> Option<Handle<Image>> {
        let mut textures = self.textures.iter().rev();
        let found = textures.find(|(parts, _)| is_of(parts, name, part));
        found.map(|(_, texture)| texture.clone())
    }
}

/// What asks for the files of people.
#[derive(SystemParam)]
pub struct Loaders<'w> {
    skeletons: AssetLoader<'w, Skeleton>,
    models: AssetLoader<'w, SkinnedModel>,
    images: AssetLoader<'w, Image>,
    shapes: AssetLoader<'w, FaceShapes>,
    colours: AssetLoader<'w, FaceColours>,
}

impl Loaders<'_> {
    pub fn skeleton(&mut self, path: &str) -> Handle<Skeleton> {
        self.skeletons.load(path, ())
    }

    pub fn files(&mut self, model: &SkinModel) -> Files {
        let none = ModelChanges::default();
        let changes = model.changes.as_deref().unwrap_or(&none);
        let textures = changes.textures.iter().map(|(parts, path)| {
            let texture = self.images.load(path, TextureKind::Colour);
            (parts.clone(), texture)
        });
        let shapes = changes.shape.as_ref();
        let colours = changes.shade.as_ref();
        Files {
            textures: textures.collect(),
            model: self.models.load(&model.path, ()),
            shapes: shapes.map(|of| self.shapes.load(&of.file, ())),
            colours: colours.map(|(_, of)| self.colours.load(&of.file, ())),
        }
    }
}

/// The files with faces that are there.
#[derive(SystemParam)]
pub struct Faces<'w> {
    shapes: Res<'w, Assets<FaceShapes>>,
    pub colours: Res<'w, Assets<FaceColours>>,
}

impl Faces<'_> {
    pub fn has(&self, files: &Files) -> bool {
        let shapes = files.shapes.iter().all(|file| self.shapes.contains(file));
        shapes && files.colours.iter().all(|file| self.colours.contains(file))
    }

    /// The number of the part that is the face, with its mesh in the shape of this person. A file with shapes is for one part:
    /// the one with the most corners for which it has enough.
    pub fn on(
        &self,
        files: &Files,
        changes: &ModelChanges,
        model: &SkinnedModel,
        shown: &[bool],
        meshes: &Assets<Mesh>,
    ) -> Option<(usize, Mesh)> {
        let shapes = self.shapes.get(files.shapes.as_ref()?)?;
        let numbers = changes.shape.as_ref()?;
        let parts = model.parts.iter().enumerate().filter(|(at, _)| shown[*at]);
        let parts = parts.filter_map(|(at, part)| Some((at, meshes.get(&part.mesh)?)));
        let fitting = parts.filter(|(_, mesh)| shapes.fits(mesh.count_vertices()));
        let (at, mesh) =
            fitting.max_by_key(|(at, mesh)| (mesh.count_vertices(), usize::MAX - at))?;
        let mesh = shapes.on(mesh, &numbers.both_sides, &numbers.one_side)?;
        Some((at, mesh))
    }
}

/// Whether a part with this name is one of those.
pub fn is_of(parts: &PartsOf, name: &str, part: &Part) -> bool {
    match parts {
        PartsOf::All => true,
        PartsOf::Named(one) => one.eq_ignore_ascii_case(name),
        PartsOf::Skin => part.material.shading == Shading::Skin,
    }
}

/// Which parts are shown when those are left out whose names begin like this. When it would be none, it is all of them.
pub fn shown(names: &[String], without: Option<&str>) -> Vec<bool> {
    let begins = |name: &String, with: &str| {
        let start = name.as_bytes().get(..with.len());
        start.is_some_and(|start| start.eq_ignore_ascii_case(with.as_bytes()))
    };
    let is_shown = |name| !without.is_some_and(|without| begins(name, without));
    let shown: Vec<_> = names.iter().map(is_shown).collect();
    if shown.contains(&true) {
        shown
    } else {
        vec![true; names.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hair_shows_one_of_its_two_shapes() {
        let names = ["NoHat:0", "Hat:0", "Scalp"].map(str::to_owned);
        assert_eq!(shown(&names, None), [true; 3]);
        assert_eq!(shown(&names, Some("hat")), [true, false, true]);
        assert_eq!(shown(&names, Some("nohat")), [false, true, true]);
        // A hair with one shape is never left out as a whole.
        assert_eq!(shown(&names[1..2], Some("hat")), [true]);
    }

    #[test]
    fn a_part_is_meant_by_its_name_or_by_its_skin() {
        let part = |shading| Part {
            mesh: Handle::default(),
            colour: None,
            look: nvengine_assets::Look::default(),
            material: nvengine_assets::Material {
                shading,
                ..nvengine_assets::Material::default()
            },
        };
        let (skin, cloth) = (part(Shading::Skin), part(Shading::Lit));
        let named = PartsOf::Named("Arms".into());
        assert!(is_of(&PartsOf::Skin, "", &skin) && !is_of(&PartsOf::Skin, "", &cloth));
        assert!(is_of(&named, "ARMS", &cloth) && !is_of(&named, "Arms:1", &cloth));
        assert!(is_of(&PartsOf::All, "", &cloth));
        // The last word counts.
        let [one, other] = [1, 2].map(|_| Handle::<Image>::default());
        let files = Files {
            model: Handle::default(),
            textures: vec![(PartsOf::All, one), (named, other)],
            shapes: None,
            colours: None,
        };
        assert!(files.texture("arms", &cloth).is_some() && !files.has_face());
    }
}
