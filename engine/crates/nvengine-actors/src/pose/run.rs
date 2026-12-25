// SPDX-License-Identifier: GPL-3.0-only

//! What has to be remembered of how somebody moves, and the system that takes everybody through the ticks of a frame.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::app::{App, Plugin, Update};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, SystemParam};
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, Stage, follow};
use nvengine_mirror::RowHistory;
use nvengine_settings::Settings;
use nvsim_actors::Velocity;
use nvsim_actors::rows::person::PersonRow;
use nvsim_core::ProjectionDelta;

use super::does::{Does, Doing, Takes, Went};
use super::files::FilesOfPeople;
use super::load::{Rigs, ask, put_together};
use super::rig::Rig;
use crate::eyes::leaps;
use crate::own::Me;
use crate::person::{Person, PersonMirror, PlayedBy};
use crate::settings::seconds_of_a_tick;

/// How a person moves: everything that has to be remembered of it from one tick to the next.
///
/// The player whose picture this is has none, because nobody sees their own body yet.
#[derive(Component, Debug, Clone)]
// state: presentation
pub struct Moving {
    row: PersonRow,
    doing: Doing,
    /// What moves them. Somebody without files has none, and neither has one whose files are being loaded.
    rig: Option<Arc<Rig>>,
}

impl Moving {
    /// Somebody who has just come into view or was put elsewhere. They are in the middle of their movement.
    fn first(row: &PersonRow, rig: Option<&Arc<Rig>>) -> Self {
        Self {
            row: *row,
            doing: Doing::first(&Went::of(row, row)),
            rig: rig.cloned(),
        }
    }

    /// What the person does since the last tick.
    #[must_use]
    pub const fn does(&self) -> Does {
        self.doing.does()
    }

    /// A tick of so many seconds went by. It gives the row when that is another one. Without one the body is at rest.
    fn tick(&mut self, changed: Option<&PersonRow>, seconds: f32) {
        let mut row = self.row;
        row.velocity = Velocity::default();
        let row = changed.copied().unwrap_or(row);
        let before = std::mem::replace(&mut self.row, row);
        if leaps(&before, &row) {
            *self = Self::first(&row, self.rig.as_ref());
            return;
        }
        let went = Went::of(&before, &row);
        let takes = self
            .rig
            .as_ref()
            .map_or(Takes::default(), |rig| rig.takes());
        self.doing.tick(&went, takes, seconds);
    }
}

/// What moves everybody.
#[derive(SystemParam)]
struct Movers<'w> {
    files: Res<'w, FilesOfPeople>,
    rigs: Res<'w, Rigs>,
}

impl Movers<'_> {
    /// What moves a person who has files, as soon as they are there.
    fn of(&self, person: FormId) -> Option<&Arc<Rig>> {
        self.rigs.ready(&self.files.of(person)?.moves)
    }
}

/// What a tick says of a person: the row, and whether they are new.
type Said<'a> = HashMap<FormId, (&'a PersonRow, bool)>;

fn said(delta: &ProjectionDelta<PersonRow>) -> Said<'_> {
    let changed = delta.changed.iter().map(|(id, row)| (*id, (row, false)));
    let added = delta.added.iter().map(|(id, row)| (*id, (row, true)));
    changed.chain(added).collect()
}

/// Takes everybody through the ticks of this frame, in their order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn go_on(
    mut commands: Commands<'_, '_>,
    deltas: Res<'_, Deltas<PersonRow>>,
    rows: Res<'_, RowHistory<PersonMirror>>,
    movers: Movers<'_>,
    settings: Res<'_, Settings>,
    me: Res<'_, Me>,
    mut people: Query<'_, '_, (Entity, &Person, &PlayedBy, Option<&mut Moving>)>,
) {
    let seconds = seconds_of_a_tick(&settings);
    let ticks: Vec<_> = deltas.start.iter().chain(&deltas.ticks).map(said).collect();
    for (entity, person, player, moving) in &mut people {
        if player.0 == Some(me.0) {
            if moving.is_some() {
                commands.entity(entity).remove::<Moving>();
            }
            continue;
        }
        let rig = movers.of(person.0);
        let ticks = ticks.iter().map(|tick| tick.get(&person.0).copied());
        if let Some(mut moving) = moving {
            moving.rig = rig.cloned();
            // Who is new in this frame has an entity that is new.
            ticks.for_each(|said| moving.tick(said.map(|(row, _)| row), seconds));
        } else if let Some(moving) = begin(ticks, rows.current(person.0), rig, seconds) {
            commands.entity(entity).insert(moving);
        }
    }
}

/// Somebody who came in one of these ticks, after the last of them. Whoever was there before begins with the row that they
/// have `now`.
fn begin<'a>(
    ticks: impl Iterator<Item = Option<(&'a PersonRow, bool)>>,
    now: Option<&PersonRow>,
    rig: Option<&Arc<Rig>>,
    seconds: f32,
) -> Option<Moving> {
    let mut came: Option<Moving> = None;
    for said in ticks {
        match (said, &mut came) {
            (Some((row, true)), _) => came = Some(Moving::first(row, rig)),
            (said, Some(moving)) => moving.tick(said.map(|(row, _)| row), seconds),
            (_, None) => {}
        }
    }
    came.or_else(|| now.map(|row| Moving::first(row, rig)))
}

/// Keeps a [`Moving`] for every person, and loads the files that move them.
///
/// `AssetPlugins` of `nvengine-assets` has to be in the app.
#[derive(Debug, Clone, Copy, Default)]
pub struct PosePlugin;

impl Plugin for PosePlugin {
    fn build(&self, app: &mut App) {
        follow::<PersonRow>(app);
        let systems = (ask, put_together, go_on).chain();
        app.init_resource::<Me>()
            .init_resource::<FilesOfPeople>()
            .init_resource::<Rigs>()
            .add_systems(Update, systems.after(Stage::Mirror).before(Stage::Present));
    }
}
