// SPDX-License-Identifier: GPL-3.0-only

//! From the components of the mirrors to the scene of a frame.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Local, Res, ResMut, SystemParam};
use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvengine_loop::{Frame, RunningGame, drop_beside};
use nvengine_mirror::RowHistory;
use nvengine_settings::Settings;
use nvengine_world::axes::{to_bevy, to_plugin, turn_to_bevy};
use nvengine_world::{
    CELLS_AROUND, CameraSpace, Cells, Near, Portion, ReferenceMirror, Spot, Things,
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
    /// The last two rows of every reference, and which of them this frame shows otherwise than the last one.
    rows: Res<'w, RowHistory<ReferenceMirror>>,
    space: Res<'w, CameraSpace>,
    settings: Res<'w, Settings>,
    cells: Res<'w, Cells>,
    default_ground: Res<'w, DefaultGround>,
    near: ResMut<'w, Near>,
    portion: Res<'w, Portion>,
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
        // After a load a reference of the same form is another one, so the old one goes first.
        if self.rows.is_new() {
            drop_beside(std::mem::take(&mut *self.things));
            let old: Vec<_> = scene.meshes.keys().collect();
            for id in old {
                scene.meshes.remove(id);
            }
        }
        for id in self.rows.left() {
            self.things.put(*id, None);
            scene.meshes.remove(InstanceId(*id));
        }
        self.follow();
        // Between two ticks this has what moves too, and then the scene sees that both states are the same.
        for id in self.rows.shown() {
            let id = InstanceId(*id);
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
        self.leave(scene);
        if self.cells.is_changed() {
            let all: Vec<_> = self.near.spots().collect();
            for spot in all {
                self.lay(scene, spot);
            }
        }
        self.come(scene);
        self.people(scene);
    }

    /// Shows the cells that are new, with everything in them, as many as the portion of this frame allows.
    fn come(&mut self, scene: &mut SceneFrame) {
        if self.near.coming() == 0 {
            return;
        }
        let portion = self.portion.begins();
        while let Some(spot) = self.near.take() {
            for id in self.things.at(spot) {
                show(&self.rows, scene, InstanceId(id));
            }
            self.lay(scene, spot);
            if portion.is_over() {
                break;
            }
        }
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

    /// Moves what is near to where the camera is.
    fn follow(&mut self) {
        let CameraState {
            place, rotation, ..
        } = *self.camera;
        let camera = self
            .space
            .0
            .and_then(|space| Spot::of(space, to_plugin(place)));
        let around = u32::try_from(self.settings.get(CELLS_AROUND)).unwrap_or(0);
        let [east, north, _] = to_plugin(rotation * Vec3::NEG_Z);
        self.near.follow(camera, around, [east, north]);
    }

    /// Takes away the cells that are not near any more, with everything in them, as many as the portion of this frame allows.
    fn leave(&mut self, scene: &mut SceneFrame) {
        let Some(mut spot) = self.near.leaves() else {
            return;
        };
        let portion = self.portion.begins();
        loop {
            for id in self.things.at(spot) {
                scene.meshes.remove(InstanceId(id));
            }
            if let Some(ground) = self.ground.remove(&spot) {
                scene.ground.remove(ground);
            }
            if portion.is_over() {
                break;
            }
            let Some(next) = self.near.leaves() else {
                break;
            };
            spot = next;
        }
    }

    /// Lays the ground of this cell.
    fn lay(&mut self, scene: &mut SceneFrame, spot: Spot) {
        let land = self.cells.land(spot);
        let id = land.map(|(id, _)| CellId(id));
        let before = match id {
            Some(id) => self.ground.insert(spot, id),
            None => self.ground.remove(&spot),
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
