// SPDX-License-Identifier: GPL-3.0-only

//! Who has fallen down limp: the picture takes the places of the bones from the simulation and no longer from an animation.
//!
//! The simulation begins a fall with the pose of the skeleton file, because no two machines are at the same moment of a step.
//! So how far each bone is from there in the picture is kept, and it goes away within [`GOES_OVER`] seconds. The movement goes
//! on from the last frame of the animation, and there is no jump. See `docs/design/bodies-that-fall.md`.

mod pose;

use std::collections::HashMap;
use std::sync::Arc;

use bevy::app::{App, Plugin, Update};
use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::ecs::world::Ref;
use bevy::transform::components::{GlobalTransform, Transform};
use nvdata_resolve::FormId;
use nvengine_assets::Pose;
use nvengine_loop::{Deltas, Frame, Stage, follow};
use nvengine_settings::Settings;
use nvsim_physics::limp::{FallenRow, Limbs};

use crate::figure::fill;
use crate::person::Person;
use crate::pose::{Posed, Rig, go_on};
use crate::settings::seconds_of_a_tick;
use pose::{Bones, Off, figure_of};

/// How long the last pose of the animation can still be seen in a fall, in seconds.
const GOES_OVER: f32 = 0.3;

/// The last two rows of everybody who has fallen, between which a frame shows them.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct FallenBodies(HashMap<FormId, Falls>);

impl FallenBodies {
    /// Whether the bones of somebody are where the simulation has them.
    pub fn has(&self, person: FormId) -> bool {
        let falls = self.0.get(&person);
        falls.is_some_and(|falls| !falls.now.parts.is_empty())
    }
}

#[derive(Debug, Clone)]
struct Falls {
    before: FallenRow,
    now: FallenRow,
    /// How long ago the parts were there for the first time. It is without an end for somebody who lay there already when this
    /// machine came.
    since: f32,
}

/// What is kept of somebody who falls from one frame to the next.
#[derive(Component, Debug, Clone)]
// state: presentation
pub struct Limp {
    rig: Arc<Rig>,
    limbs: Arc<Limbs>,
    /// The number of the bone of each part.
    bones: Bones,
    /// How far each part was from its place when the fall began.
    off: Vec<Off>,
    /// The last pose of the animation, for the bones without a part: nobody who lies there moves a finger.
    last: Pose,
}

/// Takes in what the ticks of this frame say of the bodies.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn hear(
    deltas: Res<'_, Deltas<FallenRow>>,
    settings: Res<'_, Settings>,
    mut bodies: ResMut<'_, FallenBodies>,
) {
    let seconds = seconds_of_a_tick(&settings);
    if deltas.all().next().is_none() {
        return;
    }
    let bodies = &mut bodies.0;
    // Whoever comes with a game that begins lies there already, and a later part of it is no tick for the others.
    let lay = deltas.start.iter().chain(&deltas.more);
    let ticks = deltas.ticks.iter().map(|delta| (delta, true));
    for (delta, is_tick) in lay.map(|delta| (delta, false)).chain(ticks) {
        if delta.full {
            bodies.clear();
        }
        if is_tick {
            for falls in bodies.values_mut() {
                falls.before.clone_from(&falls.now);
                falls.since += seconds;
            }
        }
        for (id, row) in delta.added.iter().chain(&delta.changed) {
            let new = || Falls {
                before: row.clone(),
                now: row.clone(),
                since: if is_tick && !delta.full {
                    0.0
                } else {
                    f32::INFINITY
                },
            };
            let falls = bodies.entry(*id).or_insert_with(new);
            if falls.now.parts.is_empty() {
                // Now the parts are there.
                falls.before = row.clone();
                if falls.since.is_finite() {
                    falls.since = 0.0;
                }
            }
            falls.now = row.clone();
        }
        for id in &delta.removed {
            bodies.remove(id);
        }
    }
}

/// A person as [`lie`] sees them.
type One<'a> = (
    Entity,
    &'a Person,
    &'a Transform,
    Ref<'a, GlobalTransform>,
    &'a mut Posed,
    Option<&'a Limp>,
);

/// Puts the bones of everybody who has fallen where the simulation has them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn lie(
    mut commands: Commands<'_, '_>,
    bodies: Res<'_, FallenBodies>,
    frame: Res<'_, Frame>,
    settings: Res<'_, Settings>,
    mut people: Query<'_, '_, One<'static>>,
) {
    let tick = seconds_of_a_tick(&settings);
    for (entity, person, feet, last, mut posed, limp) in &mut people {
        let falls = bodies.0.get(&person.0);
        let Some(falls) = falls.filter(|falls| !falls.now.parts.is_empty()) else {
            if limp.is_some() {
                commands.entity(entity).remove::<Limp>();
            }
            continue;
        };
        let is_over = falls.now.rests && falls.before == falls.now && falls.since > GOES_OVER;
        let is_there = limp.is_some_and(|limp| Arc::ptr_eq(&limp.rig, &posed.rig));
        if is_over && is_there && !posed.is_changed() {
            // Whoever lies still has this pose already.
            continue;
        }
        let size = posed.files.size;
        let figure = figure_of(feet, size);
        let mut new = None;
        let known = limp.filter(|limp| Arc::ptr_eq(&limp.rig, &posed.rig));
        let limp = if let Some(known) = known {
            known
        } else {
            let Some(mut limp) = Limp::new(&posed, size, &falls.now) else {
                continue;
            };
            if falls.since < GOES_OVER {
                // The simulation puts the person under the hip in the first tick, and who sat is elsewhere by that. So it counts
                // where they were seen last, and only who is new was not seen.
                let last = if last.is_added() {
                    figure
                } else {
                    figure_of(&last.compute_transform(), size)
                };
                limp.keep_off(&posed, &last, &falls.before);
            }
            new.insert(limp)
        };
        let since = falls.since + frame.fraction * tick;
        let left = 1.0 - (since / GOES_OVER).clamp(0.0, 1.0);
        let places = limp.places(&falls.before, &falls.now, frame.fraction, left);
        posed.pose.clone_from(&limp.last);
        limp.bones
            .pose(limp.rig.skeleton(), &figure, &places, &mut posed.pose);
        if let Some(new) = new {
            commands.entity(entity).insert(new);
        }
    }
}

/// Shows everybody who has fallen the way that the simulation has them.
#[derive(Debug, Clone, Copy, Default)]
pub struct LimpPlugin;

impl Plugin for LimpPlugin {
    fn build(&self, app: &mut App) {
        follow::<FallenRow>(app);
        let hear = hear.after(Stage::Mirror).before(go_on);
        let lie = lie.after(go_on).before(fill).before(Stage::Present);
        app.init_resource::<FallenBodies>()
            .add_systems(Update, (hear, lie));
    }
}

#[cfg(test)]
mod tests;
