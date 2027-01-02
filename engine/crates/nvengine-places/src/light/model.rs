// SPDX-License-Identifier: GPL-3.0-only

//! Where the light of a lamp is in the model of that lamp: claim C36 of `specs/light/rooms-and-lamps.md`.
//!
//! A lamp without a model shines from the place of its reference, and so does one whose model does not say anything else. Few
//! lamps have a model, and those of one kind share it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bevy::app::{App, Plugin};
use bevy::asset::{Asset, AssetServer, Assets, Handle};
use bevy::ecs::system::{Res, ResMut};
use bevy::math::Vec3;
use bevy::reflect::TypePath;
use nvdata_nif::figure::Figure;
use nvdata_resolve::FormId;
use nvengine_assets::{AssetLoader, ConvertCtx, Converter, ConverterPlugin, EngineAsset, Loads};
use nvengine_render::{InstanceId, Scene};
use nvengine_world::axes::to_bevy;

use super::Lights;

/// The name of the node at which the light is. Some files have a number behind it.
const NODE: &str = "AttachLight";

/// The place of the light in one file, with the axes and the unit of the scene. Nothing for a model that says none, that is
/// missing or that cannot be read: the reader of what is drawn says what is wrong with a file.
#[derive(Asset, TypePath, Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Shines(Option<Vec3>);

impl EngineAsset for Shines {
    type Kind = ();
    type Needs = ();

    fn placeholder((): ()) -> Self {
        Self::default()
    }
}

/// Reads [`Shines`] from a model.
#[derive(Debug)]
pub(super) struct ShinesConverter;

impl Converter for ShinesConverter {
    const EXTENSION: &'static str = "nif";
    type Out = Shines;

    fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<Shines, String> {
        let Ok(figure) = Figure::read(bytes) else {
            return Ok(Shines::default());
        };
        let places = figure.places(|_, node| node.transform);
        let mut nodes = figure.nodes.iter().zip(places);
        let found = nodes.find(|(node, _)| is_of_the_light(&node.name));
        let place = found.map(|(_, place)| to_bevy(place.translation));
        Ok(Shines(place.filter(|place| place.is_finite())))
    }
}

/// Whether a node with this name is the one of the light.
fn is_of_the_light(name: &str) -> bool {
    let number = name.strip_prefix(NODE);
    number.is_some_and(|number| number.bytes().all(|byte| byte.is_ascii_digit()))
}

/// The lamps with a model.
#[derive(Debug, Default)]
pub(super) struct Models {
    /// What each has, by its reference.
    of: BTreeMap<FormId, Model>,
    /// Those whose row or whose thing in the scene is another one now.
    pub(super) due: BTreeSet<FormId>,
    /// Those whose file is on its way.
    waiting: BTreeSet<FormId>,
}

#[derive(Debug)]
struct Model {
    path: Arc<str>,
    /// Keeps the file loaded.
    file: Handle<Shines>,
    /// How large the reference makes it.
    size: f32,
    /// What the file says, once it is there.
    place: Option<Vec3>,
}

impl Models {
    /// How far from the place of its reference the light of a lamp is, before the reference turns it.
    pub(super) fn off(&self, lamp: FormId) -> Vec3 {
        let model = self.of.get(&lamp);
        let place = model.and_then(|model| Some(model.place? * model.size));
        place.unwrap_or(Vec3::ZERO)
    }
}

/// Asks for the models of the lamps that are in the scene. A lamp keeps its last known model while its mesh is not there,
/// because the lamps are seen one ring wider than the meshes: without it its light would jump to the foot of its reference.
pub(super) fn ask(
    scene: Res<'_, Scene>,
    mut loader: AssetLoader<'_, Shines>,
    mut lights: ResMut<'_, Lights>,
) {
    let Lights {
        lamps, models, due, ..
    } = &mut *lights;
    let meshes = &scene.frame().meshes;
    let changed = meshes.changed().map(|InstanceId(id)| id);
    models
        .due
        .extend(changed.filter(|id| lamps.contains_key(id)));
    for id in std::mem::take(&mut models.due) {
        if !lamps.contains_key(&id) {
            models.waiting.remove(&id);
            if models.of.remove(&id).is_some() {
                due.insert(id);
            }
            continue;
        }
        let Some(state) = meshes.current(InstanceId(id)) else {
            continue;
        };
        match models.of.get_mut(&id) {
            Some(model) if model.path == state.model => {
                model.size = state.size;
                due.insert(id);
            }
            _ => {
                let model = Model {
                    path: Arc::clone(&state.model),
                    file: loader.load(&state.model, ()),
                    size: state.size,
                    place: None,
                };
                models.of.insert(id, model);
                models.waiting.insert(id);
            }
        }
    }
}

/// Takes in the files that came.
pub(super) fn take_in(files: Res<'_, Assets<Shines>>, mut lights: ResMut<'_, Lights>) {
    let Lights { models, due, .. } = &mut *lights;
    models.waiting.retain(|id| {
        let Some(model) = models.of.get_mut(id) else {
            return false;
        };
        let Some(Shines(place)) = files.get(&model.file) else {
            return true;
        };
        model.place = *place;
        due.insert(*id);
        false
    });
}

/// Lets the engine read [`Shines`] from its files. The assets can come after this crate, or not at all in an engine that shows
/// nothing, so it waits until every plugin is there.
pub(super) struct ReadsModels;

impl ReadsModels {
    fn add(app: &mut App) {
        let has_assets = app.world().contains_resource::<AssetServer>();
        if has_assets && !app.world().contains_resource::<Loads<Shines>>() {
            ConverterPlugin::<ShinesConverter>::default().build(app);
        }
    }
}

impl Plugin for ReadsModels {
    fn build(&self, app: &mut App) {
        Self::add(app);
    }

    fn finish(&self, app: &mut App) {
        Self::add(app);
    }
}
