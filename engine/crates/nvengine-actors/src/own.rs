// SPDX-License-Identifier: GPL-3.0-only

//! The player whose picture this is: which body is theirs, where they look, and where the picture is seen from.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::BTreeMap;

use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, Frame, TICKS_PER_SECOND};
use nvengine_render::CameraState;
use nvengine_settings::Settings;
use nvengine_world::axes::{direction_to_bevy, to_bevy};
use nvsim_actors::rows::person::PersonRow;
use nvsim_actors::{FIRST, Look};
use nvsim_core::{PeerId, ProjectionDelta};

use crate::eyes::Eyes;
use crate::settings::{FIELD_OF_VIEW, HEIGHT_OF_EYES};
use crate::view::View;

/// The number of the player whose picture this is. It is that of a player who is alone, which is also that of a host. A
/// machine that joins a session sets it to the number that it got there.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
// state: presentation
pub struct Me(pub PeerId);

impl Default for Me {
    fn default() -> Self {
        Self(FIRST)
    }
}

/// The player's own body in this picture, and where they look.
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct OwnBody {
    /// Where the player looks.
    view: View,
    /// The body that the last delivery had, and its eyes.
    body: Option<(FormId, Eyes)>,
    /// The row of everybody whom a player plays, whichever player that is.
    played: BTreeMap<FormId, PersonRow>,
}

impl OwnBody {
    /// The reference that is the body. There is none before the player has joined and after they left.
    #[must_use]
    pub fn id(&self) -> Option<FormId> {
        self.body.as_ref().map(|(id, _)| *id)
    }

    /// Where the player looks.
    #[must_use]
    pub fn look(&self) -> Look {
        self.view.look()
    }

    /// Takes in what one tick changed, or what is there when a reader starts anew.
    fn follow(&mut self, me: PeerId, delta: &ProjectionDelta<PersonRow>, seconds: f32) {
        if delta.full {
            self.forget();
        }
        for id in &delta.removed {
            self.played.remove(id);
        }
        for (id, row) in delta.added.iter().chain(&delta.changed) {
            if row.player.is_some() {
                self.played.insert(*id, *row);
            } else {
                self.played.remove(id);
            }
        }
        if let Some((id, eyes)) = &mut self.body {
            let changed = delta.changed.iter().find(|(changed, _)| changed == id);
            eyes.tick(changed.map(|(_, row)| row), seconds);
            // A form that is gone and there again in one delivery is another body.
            if delta.removed.contains(id) || delta.added.iter().any(|(added, _)| added == id) {
                self.body = None;
            }
        }
        self.choose(me);
    }

    /// Takes the body that has this number, unless the one that the player has still has it.
    fn choose(&mut self, me: PeerId) {
        let is_mine = |row: &PersonRow| row.player == Some(me);
        let id = self.id();
        if id.is_some_and(|id| self.played.get(&id).is_some_and(is_mine)) {
            return;
        }
        let mine = self.played.iter().find(|(_, row)| is_mine(row));
        self.body = mine.map(|(id, row)| (*id, Eyes::new(row)));
        if let Some((_, eyes)) = &self.body {
            // The body may have been away for long, so the player looks where it looks.
            self.view = View::of(eyes.row().look);
        }
    }

    /// Another game goes on. What is there is known with its first delivery.
    fn forget(&mut self) {
        self.played.clear();
        self.body = None;
    }

    /// Where the feet are for the eyes and where the player looks, this far after the last tick.
    fn shown(&self, fraction: f32, seconds: f32) -> Option<(Vec3, View)> {
        let (_, eyes) = self.body.as_ref()?;
        Some((eyes.feet(fraction, seconds), self.view))
    }
}

/// Puts the camera where the eyes of the player are, after the stage `Mirror` and before `Present`. Without a body of the
/// player it stays where it is.
pub fn see(
    deltas: Res<'_, Deltas<PersonRow>>,
    me: Res<'_, Me>,
    frame: Res<'_, Frame>,
    settings: Res<'_, Settings>,
    mut own: ResMut<'_, OwnBody>,
    mut camera: ResMut<'_, CameraState>,
) {
    let seconds = 1.0 / number(settings.get(TICKS_PER_SECOND).max(1));
    for delta in deltas.start.iter().chain(&deltas.ticks) {
        own.follow(me.0, delta, seconds);
    }
    // The player can get another number without a tick.
    own.choose(me.0);
    let Some((feet, view)) = own.shown(frame.fraction, seconds) else {
        return;
    };
    let height = number(settings.get(HEIGHT_OF_EYES)) / 100.0;
    let seen = CameraState {
        place: to_bevy(feet.into()) + direction_to_bevy([0.0, 0.0, 1.0]) * height,
        rotation: view.rotation(),
        field_of_view: number(settings.get(FIELD_OF_VIEW)).to_radians(),
    };
    if *camera != seen {
        *camera = seen;
    }
}

/// The value of a setting. All of them are small.
fn number(setting: i64) -> f32 {
    f32::from(u16::try_from(setting).unwrap_or(u16::MAX))
}
