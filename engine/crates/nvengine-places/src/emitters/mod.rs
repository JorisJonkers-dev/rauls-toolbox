// SPDX-License-Identifier: GPL-3.0-only

//! Fire, smoke and dust: which of the things around the camera give particles, and since when.
//!
//! Every thing of the scene whose model has a system of particles becomes an [`EmitterState`] of [`Place::emitters`], with the
//! same id. So does each addon node that its model fastens. Where the particles are is a function of that state and of
//! [`Place::time`], so whoever draws needs nothing more.
//!
//! | File | Holds |
//! | --- | --- |
//! | `file.rs` | What in a model gives particles |
//! | `time.rs` | [`Place::time`], by which everything moves that moves by itself |
//!
//! **Which things.** Those of the scene of the last frame, so exactly those whose model is seen. What moves is one frame late.
//!
//! **Since when.** What was placed or switched on while the game ran began then. Everything else has always been there: its
//! [`born`](EmitterState::born) is zero, and whoever draws shows a fire that burns, not one that begins. That the game does the
//! same is a `[hypothesis]`.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod file;
#[cfg(test)]
mod tests;
mod time;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use bevy::app::{App, Plugin, Update};
use bevy::asset::{AssetServer, Assets, Handle};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Res, ResMut};
use nvdata_resolve::FormId;
use nvengine_assets::{AssetLoader, ConverterPlugin, Loads};
use nvengine_loop::{Deltas, RunningGame, Stage, follow as follow_rows};
use nvengine_mirror::RowHistory;
use nvengine_render::place::{EmitterState, SourceId};
use nvengine_render::{InstanceId, MeshState, Place, Scene, SceneFrame};
use nvengine_world::{CameraSystems, ReferenceMirror};
use nvsim_scenery::addon::addon;
use nvsim_world::rows::reference::ReferenceRow;

use file::{Gives, GivesConverter, Node};

/// The things whose particles are in the place, and those that could have some.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Emitters {
    /// The things of the scene, with what their model gives. A handle keeps it loaded.
    things: BTreeMap<FormId, Thing>,
    /// Those whose model is on its way.
    waiting: BTreeSet<FormId>,
    /// Those that have to be worked out in this frame. One that is between two places is so in the next one too.
    due: BTreeSet<FormId>,
    /// Since when something is there that was placed or switched on in play.
    began: BTreeMap<FormId, Duration>,
    /// What gives particles, by the number of the addon node. The ids are those of the emitters.
    fastened: BTreeMap<u32, BTreeSet<SourceId>>,
    /// The numbers of those addon nodes of which one is gone.
    fewer: BTreeSet<u32>,
}

#[derive(Debug)]
struct Thing {
    model: Arc<str>,
    gives: Handle<Gives>,
    /// The emitters that it has in the place, each with the number of its addon node.
    has: Vec<(SourceId, Option<u32>)>,
}

/// Notes what was placed or switched on in this frame.
fn follow(
    rows: Res<'_, Deltas<ReferenceRow>>,
    history: Res<'_, RowHistory<ReferenceMirror>>,
    place: Res<'_, Place>,
    mut emitters: ResMut<'_, Emitters>,
) {
    if rows.start.is_some() {
        emitters.began.clear();
    }
    for delta in &rows.ticks {
        for id in &delta.removed {
            emitters.began.remove(id);
        }
        for (id, _) in &delta.added {
            emitters.began.insert(*id, place.time);
        }
        for (id, row) in &delta.changed {
            let before = history.previous(*id);
            if row.model.is_some() && before.is_some_and(|before| before.model.is_none()) {
                emitters.began.insert(*id, place.time);
            }
        }
    }
}

/// Takes in the things that are others in the scene now, and asks for the files of new ones.
fn take_in(
    scene: Res<'_, Scene>,
    mut loader: AssetLoader<'_, Gives>,
    mut emitters: ResMut<'_, Emitters>,
    mut place: ResMut<'_, Place>,
) {
    let meshes = &scene.frame().meshes;
    for InstanceId(id) in meshes.changed() {
        let Some(state) = meshes.current(InstanceId(id)) else {
            emitters.forget(id, &mut place);
            continue;
        };
        emitters.due.insert(id);
        let known = emitters.things.get(&id);
        if known.is_some_and(|thing| thing.model == state.model) {
            continue;
        }
        emitters.forget(id, &mut place);
        let thing = Thing {
            model: Arc::clone(&state.model),
            gives: loader.load(&state.model, ()),
            has: Vec::new(),
        };
        emitters.things.insert(id, thing);
        emitters.waiting.insert(id);
    }
}

/// Writes the emitters that are others now than in the last frame.
fn show(
    scene: Res<'_, Scene>,
    game: Option<Res<'_, RunningGame>>,
    files: Res<'_, Assets<Gives>>,
    mut emitters: ResMut<'_, Emitters>,
    mut place: ResMut<'_, Place>,
) {
    let Emitters {
        things,
        waiting,
        due,
        ..
    } = &mut *emitters;
    waiting.retain(|id| {
        let gives = things.get(id).map(|thing| &thing.gives);
        let is_there = gives.is_none_or(|gives| files.contains(gives));
        if is_there {
            due.insert(*id);
        }
        !is_there
    });
    let mut others = BTreeSet::new();
    let game = game.as_deref();
    for id in std::mem::take(&mut emitters.due) {
        emitters.bring(id, scene.frame(), &files, game, &mut place, &mut others);
    }
    // The limit of an addon node is shared by all of its kind, so when one comes or goes the others get another one.
    others.append(&mut emitters.fewer);
    for number in others {
        emitters.share_out(number, game, &mut place);
    }
}

impl Emitters {
    /// Whether the file of every thing in the scene is read, so that all of its emitters are in the place. A loading screen can
    /// wait for it.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.waiting.is_empty()
    }

    /// Takes away a thing and its emitters.
    fn forget(&mut self, id: FormId, place: &mut Place) {
        let Some(thing) = self.things.remove(&id) else {
            return;
        };
        for (source, number) in thing.has {
            place.emitters.remove(&source);
            if let Some(number) = number
                && let Some(kind) = self.fastened.get_mut(&number)
            {
                kind.remove(&source);
                self.fewer.insert(number);
            }
        }
    }

    /// Puts the emitters of a thing where they are now. `others` gets the number of each addon node of which there is one more.
    fn bring(
        &mut self,
        id: FormId,
        frame: &SceneFrame,
        files: &Assets<Gives>,
        game: Option<&RunningGame>,
        place: &mut Place,
        others: &mut BTreeSet<u32>,
    ) {
        let states = [
            frame.meshes.previous(InstanceId(id)),
            frame.meshes.current(InstanceId(id)),
        ];
        let ([Some(previous), Some(current)], Some(thing)) = (states, self.things.get_mut(&id))
        else {
            return;
        };
        let Some(gives) = files.get(&thing.gives) else {
            return;
        };
        if !gives.has_systems && gives.nodes.is_empty() {
            return;
        }
        if previous != current {
            self.due.insert(id);
        }
        let now = between(previous, current, frame.fraction);
        let born = self.began.get(&id).copied().unwrap_or_default();
        let mut put = |number: u16, model: Arc<str>, node: Option<&Node>| {
            let source = SourceId { form: id, number };
            let state = state(source, model, &now, node, born);
            let limit = place.emitters.get(&source).and_then(|before| before.limit);
            place
                .emitters
                .insert(source, EmitterState { limit, ..state });
            let addon = node.map(|node| node.number);
            if !thing.has.iter().any(|(known, _)| *known == source) {
                thing.has.push((source, addon));
            }
            if let Some(number) = addon
                && self.fastened.entry(number).or_default().insert(source)
            {
                others.insert(number);
            }
        };
        if gives.has_systems {
            put(0, Arc::clone(&current.model), None);
        }
        for (number, node) in (1_u16..).zip(&gives.nodes) {
            let model = game.and_then(|game| {
                let stores = game.world().stores();
                let (_, form) = addon(stores.forms(), node.number)?;
                Some(format!("meshes\\{}", form.model.as_ref()?))
            });
            if let Some(model) = model {
                put(number, model.into(), Some(node));
            }
        }
    }

    /// Gives each emitter of an addon node its part of the limit that the record has for all of them.
    fn share_out(&self, number: u32, game: Option<&RunningGame>, place: &mut Place) {
        let sources = &self.fastened[&number];
        let limit = game.and_then(|game| {
            let form = addon(game.world().stores().forms(), number)?.1;
            // A record without a number says nothing, and one with 0 would show nothing at all.
            let limit = u32::from(form.limit.filter(|limit| *limit > 0)?);
            let count = u32::try_from(sources.len()).unwrap_or(u32::MAX).max(1);
            Some((limit / count).max(1))
        });
        for source in sources {
            if let Some(state) = place.emitters.get_mut(source) {
                state.limit = limit;
            }
        }
    }
}

/// Where a thing is in a frame between two ticks.
fn between(previous: &MeshState, current: &MeshState, fraction: f32) -> MeshState {
    MeshState {
        model: Arc::clone(&current.model),
        place: previous.place.lerp(current.place, fraction),
        rotation: previous.rotation.slerp(current.rotation, fraction),
        size: current.size,
    }
}

/// The emitter of a thing, or of a node in it.
fn state(
    source: SourceId,
    model: Arc<str>,
    thing: &MeshState,
    node: Option<&Node>,
    born: Duration,
) -> EmitterState {
    let (place, rotation, size) = node.map_or((thing.place, thing.rotation, thing.size), |node| {
        (
            thing.place + thing.rotation * (node.place * thing.size),
            thing.rotation * node.rotation,
            thing.size * node.size,
        )
    });
    EmitterState {
        model,
        place,
        rotation,
        size,
        // The same on every machine of a game that is played together.
        seed: source.form.as_u64().rotate_left(16) ^ u64::from(source.number),
        born,
        limit: None,
        share: 1.0,
    }
}

/// Lets the engine read [`Gives`] from its files. The assets can come after this crate, or not at all in an engine that shows
/// nothing, so it waits until every plugin is there.
struct ReadsFiles;

impl ReadsFiles {
    fn add(app: &mut App) {
        let has_assets = app.world().contains_resource::<AssetServer>();
        if has_assets && !app.world().contains_resource::<Loads<Gives>>() {
            ConverterPlugin::<GivesConverter>::default().build(app);
        }
    }
}

impl Plugin for ReadsFiles {
    fn build(&self, app: &mut App) {
        Self::add(app);
    }

    fn finish(&self, app: &mut App) {
        Self::add(app);
    }
}

/// Adds the systems of the emitters. The build calls it.
pub fn register(app: &mut App) {
    app.add_plugins(ReadsFiles);
    follow_rows::<ReferenceRow>(app);
    let has_place = resource_exists::<Place>;
    let show = (follow, take_in, show)
        .chain()
        .run_if(resource_exists::<Loads<Gives>>)
        .run_if(resource_exists::<Scene>)
        .run_if(resource_exists::<RowHistory<ReferenceMirror>>);
    app.init_resource::<Emitters>().add_systems(
        Update,
        (time::follow, show)
            .chain()
            .run_if(has_place)
            .after(Stage::Mirror)
            .after(CameraSystems)
            .before(Stage::Present),
    );
}
