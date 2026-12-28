// SPDX-License-Identifier: GPL-3.0-only

//! From the components of the mirrors to the scene of a frame.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::entity::Entity;
use bevy::ecs::lifecycle::RemovedComponents;
use bevy::ecs::query::Changed;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Local, Query, Res, ResMut, SystemParam};
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_loop::{Frame, RunningGame};
use nvengine_mirror::RowHistory;
use nvengine_settings::Settings;
use nvengine_world::axes::{to_bevy, to_plugin, turn_to_bevy};
use nvengine_world::{
    CELLS_AROUND, CameraSpace, Cells, Near, PlacedReference, ReferenceMirror, Spot, Things,
};
use nvsim_world::rows::reference::ReferenceRow;

use crate::figure::Figures;
use crate::frame::{CameraState, InstanceId, MeshState, SceneFrame};
use crate::ground::{CellId, DefaultGround, GroundState};
use crate::place::Place;
use crate::sky::Sky;

/// The scene of this frame, to read it. It is made in
/// [`Stage::Present`](nvengine_loop::Stage::Present).
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Scene(SceneFrame);

impl Scene {
    /// What is drawn.
    #[must_use]
    pub const fn frame(&self) -> &SceneFrame {
        &self.0
    }
}

/// A small place that code made, which is shown while no game runs, such as that beside the settings of the first screen.
///
/// Its lamps, its fog and everything else that is no thing are in [`Place`], its time of the day is that of the sky, and
/// [`CameraState`] says from where it is seen, as in a game. With a game it is not shown.
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct SceneStage {
    /// Its things.
    pub things: BTreeMap<InstanceId, MeshState>,
    /// Its ground.
    pub ground: BTreeMap<CellId, Arc<GroundState>>,
}

/// Makes a [`SceneFrame`] from what the mirrors show. It can only read what they wrote.
#[derive(SystemParam)]
pub struct SceneBuilder<'w, 's> {
    frame: Res<'w, Frame>,
    camera: Res<'w, CameraState>,
    figures: Res<'w, Figures>,
    sky: Res<'w, Sky>,
    place: Res<'w, Place>,
    /// The mirror writes the place of a reference whenever its last two rows are others than
    /// before. Between two ticks it does so too, and then the scene sees that both are the same.
    placed: Query<'w, 's, (Entity, &'static PlacedReference), Changed<Transform>>,
    rows: Res<'w, RowHistory<ReferenceMirror>>,
    gone: RemovedComponents<'w, 's, PlacedReference>,
    /// What the entities show, because nothing can be read of one that is gone.
    shown: Local<'s, HashMap<Entity, InstanceId>>,
    space: Res<'w, CameraSpace>,
    settings: Res<'w, Settings>,
    cells: Res<'w, Cells>,
    default_ground: Res<'w, DefaultGround>,
    near: ResMut<'w, Near>,
    /// Where each thing is that has a model.
    things: Local<'s, Things>,
    /// The cells whose ground is in the scene.
    ground: Local<'s, HashMap<Spot, CellId>>,
    stage: Option<Res<'w, SceneStage>>,
    game: Option<Res<'w, RunningGame>>,
    /// The scene has what is on the stage.
    is_on_stage: Local<'s, bool>,
}

impl SceneBuilder<'_, '_> {
    /// Brings the scene of the last frame up to date.
    fn collect(&mut self, scene: &mut SceneFrame) {
        scene.fraction = self.frame.fraction;
        scene.camera = *self.camera;
        scene.sky.clone_from(&self.sky.0);
        scene.place.follow(&self.place);
        let stage = self.stage.as_deref().filter(|_| self.game.is_none());
        if stage.is_some() || *self.is_on_stage {
            *self.is_on_stage = stage.is_some();
            let nothing = SceneStage::default();
            let SceneStage { things, ground } = stage.unwrap_or(&nothing);
            // Nothing of a game is there, so nothing of one is lost.
            scene.meshes.follow(things);
            scene.ground.follow(ground);
            scene.figures.follow(&BTreeMap::new());
            if stage.is_some() {
                return;
            }
        } else {
            scene.meshes.begin();
            scene.ground.begin();
        }
        // A load gives a reference a new entity, so the old one goes first.
        for entity in self.gone.read() {
            if let Some(id) = self.shown.remove(&entity) {
                self.things.put(id.0, None);
                scene.meshes.remove(id);
            }
        }
        let new = self.follow();
        for (entity, reference) in &self.placed {
            let id = InstanceId(reference.id);
            self.shown.insert(entity, id);
            let row = row(&self.rows, id.0);
            let spot = spot(row);
            // Something without a model is seen as nothing, wherever it is. One with a position beyond any grid is too far
            // away from every camera.
            let there = row.model.is_some() && (spot.is_some() || row.space.is_none());
            let spot = spot.filter(|_| there);
            self.things.put(id.0, spot);
            if there && self.near.shows(spot) {
                show(&self.rows, scene, id);
            } else {
                scene.meshes.remove(id);
            }
        }
        if let Some(new) = &new {
            self.leave(scene);
            for spot in new {
                for id in self.things.at(*spot) {
                    show(&self.rows, scene, InstanceId(id));
                }
            }
        }
        if self.cells.is_changed() {
            let all: Vec<_> = self.near.spots().collect();
            self.lay(scene, &all);
        } else if let Some(new) = &new {
            self.lay(scene, new);
        }
        self.people(scene);
    }

    /// Shows everybody who is near, as they are in this frame.
    fn people(&self, scene: &mut SceneFrame) {
        let figures = &self.figures.0;
        scene.figures.begin();
        let near = |id: InstanceId| {
            let Some(state) = figures.get(&id) else {
                return false;
            };
            // The reference says in which space somebody is, and the figure where. Without a reference nobody says it.
            let space = self.rows.current(id.0).and_then(|row| row.space);
            space.is_none_or(|space| {
                let spot = Spot::of(space, to_plugin(state.place));
                spot.is_some() && self.near.shows(spot)
            })
        };
        let gone: Vec<_> = scene.figures.keys().filter(|id| !near(*id)).collect();
        for id in gone {
            scene.figures.remove(id);
        }
        for (id, state) in figures.iter().filter(|(id, _)| near(**id)) {
            scene.figures.set(*id, state.clone(), state.clone());
        }
    }

    /// Moves what is near to where the camera is, and gives the spots that are new.
    fn follow(&mut self) -> Option<Vec<Spot>> {
        let place = to_plugin(self.camera.place);
        let camera = self.space.0.and_then(|space| Spot::of(space, place));
        let around = u32::try_from(self.settings.get(CELLS_AROUND)).unwrap_or(0);
        self.near.follow(camera, around)
    }

    /// Takes away what is not near any more.
    fn leave(&mut self, scene: &mut SceneFrame) {
        let far = |id: &InstanceId| !self.near.shows(self.things.spot(id.0));
        let far: Vec<_> = scene.meshes.keys().filter(far).collect();
        for id in far {
            scene.meshes.remove(id);
        }
        self.ground.retain(|spot, id| {
            let stays = self.near.shows(Some(*spot));
            if !stays {
                scene.ground.remove(*id);
            }
            stays
        });
    }

    /// Lays the ground of these cells.
    fn lay(&mut self, scene: &mut SceneFrame, spots: &[Spot]) {
        for spot in spots {
            let land = self.cells.land(*spot);
            let id = land.map(|(id, _)| CellId(id));
            let before = match id {
                Some(id) => self.ground.insert(*spot, id),
                None => self.ground.remove(spot),
            };
            if let Some(before) = before.filter(|before| Some(*before) != id) {
                scene.ground.remove(before);
            }
            if let Some((_, land)) = land
                && let Some(id) = id
            {
                let state = Arc::new(GroundState::new(spot.grid, land, &self.default_ground));
                scene.ground.set(id, Arc::clone(&state), state);
            }
        }
    }
}

type Rows = RowHistory<ReferenceMirror>;

fn row(rows: &Rows, id: FormId) -> &ReferenceRow {
    rows.current(id)
        .expect("the mirror keeps the rows of what it shows")
}

/// Where a reference is, when somebody says so.
fn spot(row: &ReferenceRow) -> Option<Spot> {
    Spot::of(row.space?, row.position.xyz())
}

/// Puts a thing into the scene, or its states when it is there.
fn show(rows: &Rows, scene: &mut SceneFrame, id: InstanceId) {
    let current = rows.current(id.0);
    // From one space to another there is no way in between, and what was just switched on had nothing to see before.
    let previous = rows.previous(id.0).map(|row| match current {
        Some(now) if now.space != row.space || row.model.is_none() => now,
        _ => row,
    });
    let states = [previous, current].map(|row| {
        let row = row?;
        Some(MeshState {
            model: row.model.clone()?,
            place: to_bevy(row.position.xyz()),
            rotation: turn_to_bevy(row.turn.radians()),
            size: row.size.times(),
        })
    });
    if let [Some(previous), Some(current)] = states {
        scene.meshes.set(id, previous, current);
    }
}

/// Makes the scene of this frame.
pub fn build(mut builder: SceneBuilder<'_, '_>, mut scene: ResMut<'_, Scene>) {
    builder.collect(&mut scene.0);
}
