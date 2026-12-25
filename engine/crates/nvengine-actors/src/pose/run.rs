// SPDX-License-Identifier: GPL-3.0-only

//! What has to be remembered of how somebody moves, and the system that takes everybody through the ticks of a frame.

use std::collections::HashMap;

use bevy::app::{App, Plugin, Update};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, Stage, follow};
use nvengine_mirror::RowHistory;
use nvengine_settings::Settings;
use nvsim_actors::Velocity;
use nvsim_actors::rows::person::PersonRow;
use nvsim_core::ProjectionDelta;

use super::does::{Does, Doing, Takes, Went};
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
}

impl Moving {
    /// Somebody who has just come into view or was put elsewhere. They are in the middle of their movement.
    fn first(row: &PersonRow) -> Self {
        Self {
            row: *row,
            doing: Doing::first(&Went::of(row, row)),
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
            *self = Self::first(&row);
            return;
        }
        let went = Went::of(&before, &row);
        self.doing.tick(&went, Takes::default(), seconds);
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
        let ticks = ticks.iter().map(|tick| tick.get(&person.0).copied());
        if let Some(mut moving) = moving {
            // Who is new in this frame has an entity that is new.
            ticks.for_each(|said| moving.tick(said.map(|(row, _)| row), seconds));
        } else if let Some(moving) = begin(ticks, rows.current(person.0), seconds) {
            commands.entity(entity).insert(moving);
        }
    }
}

/// Somebody who came in one of these ticks, after the last of them. Whoever was there before begins with the row that they
/// have `now`.
fn begin<'a>(
    ticks: impl Iterator<Item = Option<(&'a PersonRow, bool)>>,
    now: Option<&PersonRow>,
    seconds: f32,
) -> Option<Moving> {
    let mut came: Option<Moving> = None;
    for said in ticks {
        match (said, &mut came) {
            (Some((row, true)), _) => came = Some(Moving::first(row)),
            (said, Some(moving)) => moving.tick(said.map(|(row, _)| row), seconds),
            (_, None) => {}
        }
    }
    came.or_else(|| now.map(Moving::first))
}

/// Keeps a [`Moving`] for every person.
#[derive(Debug, Clone, Copy, Default)]
pub struct PosePlugin;

impl Plugin for PosePlugin {
    fn build(&self, app: &mut App) {
        follow::<PersonRow>(app);
        let go_on = go_on.after(Stage::Mirror).before(Stage::Present);
        app.init_resource::<Me>().add_systems(Update, go_on);
    }
}
