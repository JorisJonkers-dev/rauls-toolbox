// SPDX-License-Identifier: GPL-3.0-only

//! People and creatures whom a plugin put somewhere and whom the simulation does not move.
//!
//! The simulation gives a row to the players, and near them to everybody in a game in which somebody has a task. Everybody
//! else has only their reference, whose object is a person or a creature. So they stand at its place here, for as long as
//! they have no row of their own.

use std::collections::{BTreeMap, BTreeSet};

use bevy::app::{App, Plugin, Update};
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Res, ResMut, SystemParam};
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, Frame, RunningGame, Stage, follow};
use nvengine_mirror::RowHistory;
use nvengine_render::CameraState;
use nvengine_world::axes::{to_bevy, to_plugin};
use nvengine_world::{Near, ReferenceMirror, Spot, Things};
use nvsim_actors::Look;
use nvsim_actors::forms::looks::CreatureLook;
use nvsim_actors::forms::person::Person as PersonForm;
use nvsim_actors::rows::person::PersonRow;
use nvsim_world::Position;
use nvsim_world::rows::reference::ReferenceRow;

use crate::own::see;
use crate::person::{LooksUp, Person, PersonMirror, PlayedBy};
use crate::pose::go_on;
use crate::view::View;

/// How near somebody has to come, in units of a plugin file along the ground, so that a bystander turns to them: 5 metres.
const NOTICES: f32 = 350.0;
/// How far a bystander turns in one tick, in the steps of a [`Look`]: half a turn in a little more than half a second.
const TURNS: i16 = 900;

/// Everybody who stands where a plugin put them.
///
/// Only who is near the camera has an entity, because a game has thousands of people. They are turned as their plugin has
/// them. A person looks at whoever comes near, which is a choice of this engine. A creature does not: a gun on a wall or a
/// screen would turn away from what holds it.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Bystanders {
    /// Where each of them is.
    everybody: Things,
    near: BTreeMap<FormId, Bystander>,
}

#[derive(Debug, Clone, Copy)]
struct Bystander {
    entity: Entity,
    /// Whether it turns to whoever comes near.
    notices: bool,
    position: Position,
    /// How they were turned before the last tick, and after it.
    around: [u16; 2],
    /// Where the entity stands, as soon as it has been told.
    feet: Option<Transform>,
}

impl Bystander {
    fn turn(&mut self, to: u16) {
        let now = self.around[1];
        let way = to.wrapping_sub(now).cast_signed().clamp(-TURNS, TURNS);
        self.around = [now, now.wrapping_add_signed(way)];
    }
}

impl Bystanders {
    /// The row of one of them who is near, as if the simulation had said it.
    #[must_use]
    pub fn row(&self, person: FormId) -> Option<PersonRow> {
        let Bystander {
            position, around, ..
        } = self.near.get(&person)?;
        Some(PersonRow::standing(*position, Look::level(around[1])))
    }
}

/// An angle from north over the east in the steps of a [`Look`], to the nearest one. So the last bit of an
/// arc tangent, in which the platforms differ, does not matter for the four main directions.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a turn has 65,536 steps, and more than one turn is one again"
)]
fn steps(radians: f32) -> u16 {
    (radians / std::f32::consts::TAU * 65_536.0).round() as i64 as u16
}

/// How somebody at the first place is turned who looks at the second, when that is near.
fn looks_at(from: [f32; 3], to: [f32; 3]) -> Option<u16> {
    let [east, north] = [0, 1].map(|axis| to[axis] - from[axis]);
    let is_near = (1.0..NOTICES).contains(&east.hypot(north));
    is_near.then(|| steps(east.atan2(north)))
}

/// What the simulation says of the references, and who has a row of their own.
#[derive(SystemParam)]
pub struct Said<'w> {
    game: Option<Res<'w, RunningGame>>,
    deltas: Res<'w, Deltas<ReferenceRow>>,
    references: Res<'w, RowHistory<ReferenceMirror>>,
    persons: Res<'w, RowHistory<PersonMirror>>,
}

impl Said<'_> {
    /// Whether this object is a creature.
    fn is_creature(&self, base: FormId) -> bool {
        let game = self.game.as_ref();
        game.is_some_and(|game| CreatureLook::is_of(game.world().stores().forms(), base))
    }

    /// Finds out who is new or somewhere else, and who is gone.
    fn hear(&self, everybody: &mut Things) {
        if self.deltas.start.is_some() {
            *everybody = Things::default();
        }
        let forms = self.game.as_ref().map(|game| game.world().stores().forms());
        let is_somebody = |id| {
            forms.is_some_and(|forms| {
                forms.get::<PersonForm>(id).is_some() || CreatureLook::is_of(forms, id)
            })
        };
        for delta in self.deltas.start.iter().chain(&self.deltas.ticks) {
            for id in &delta.removed {
                everybody.put(*id, None);
            }
            let there = delta.added.iter().chain(&delta.changed);
            for (id, row) in there.filter(|(_, row)| is_somebody(row.base)) {
                // Somebody who is switched off, or of whom nobody says where they are, is nowhere.
                let spot = row
                    .space
                    .filter(|_| !row.is_disabled)
                    .and_then(|space| Spot::of(space, row.position.xyz()));
                everybody.put(*id, spot);
            }
        }
    }
}

/// Gives everybody who is near an entity like that of a person with a row, and turns them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn stand(
    mut commands: Commands<'_, '_>,
    said: Said<'_>,
    near: Res<'_, Near>,
    camera: Res<'_, CameraState>,
    frame: Res<'_, Frame>,
    mut bystanders: ResMut<'_, Bystanders>,
) {
    let Bystanders {
        everybody,
        near: shown,
    } = &mut *bystanders;
    let is_new = said.deltas.start.is_some();
    said.hear(everybody);
    let there: BTreeSet<_> = near.spots().flat_map(|spot| everybody.at(spot)).collect();
    let stays = |id: &FormId| there.contains(id) && said.persons.current(*id).is_none();
    shown.retain(|id, bystander| {
        // After a load nobody is who they were.
        let stays = stays(id) && !is_new;
        if !stays {
            commands.entity(bystander.entity).despawn();
        }
        stays
    });
    let eyes = to_plugin(camera.place);
    for id in there.iter().filter(|id| stays(id)) {
        let Some(row) = said.references.current(*id) else {
            continue;
        };
        let at = row.position.xyz();
        let own = steps(row.turn.radians()[2]);
        let to = |notices| {
            let seen = looks_at(at, eyes).filter(|_| notices);
            seen.unwrap_or(own)
        };
        let bystander = shown.entry(*id).or_insert_with(|| {
            let person = (Person(*id), PlayedBy(None), LooksUp(0.0));
            let notices = !said.is_creature(row.base);
            Bystander {
                entity: commands.spawn(person).id(),
                notices,
                position: row.position,
                around: [to(notices); 2],
                feet: None,
            }
        });
        bystander.position = row.position;
        let to = to(bystander.notices);
        for _ in 0..frame.ticks {
            bystander.turn(to);
        }
        let [before, now] = bystander.around.map(Look::level);
        let turned = View::between(before, now, frame.fraction).rotation();
        let feet = Transform::from_translation(to_bevy(at)).with_rotation(turned);
        // Many steps look at everybody who was moved, so whoever stands still is not told again where that is.
        if bystander.feet != Some(feet) {
            bystander.feet = Some(feet);
            commands.entity(bystander.entity).insert(feet);
        }
    }
}

/// Lets the people of the plugins stand in the picture. It needs `WorldPlugins` and the mirror of the people, which keep
/// the rows that it reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct BystanderPlugin;

impl Plugin for BystanderPlugin {
    fn build(&self, app: &mut App) {
        follow::<ReferenceRow>(app);
        app.init_resource::<Bystanders>()
            .init_resource::<CameraState>()
            .init_resource::<Near>();
        let stand = stand.after(Stage::Mirror).after(see).before(go_on);
        app.add_systems(Update, stand.before(Stage::Present));
    }
}

#[cfg(test)]
mod tests;
