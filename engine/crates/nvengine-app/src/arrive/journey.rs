// SPDX-License-Identifier: GPL-3.0-only

//! [`Journey`]: a place far away is made ready before the player goes there.

use std::time::Duration;

use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::Vec3;
use bevy::time::{Real, Time};
use nvengine_loop::RunningGame;
use nvengine_ui_bevy::LoadingScreen;
use nvengine_world::Portion;
use nvengine_world::axes::to_plugin;
use nvsim_world::Space;

use super::{Arrival, LATEST, is_elsewhere};

/// After so long the player goes there all the same, or sees the place. What is missing then is made by the ticks there.
const PATIENCE: Duration = Duration::from_secs(5);

/// The way of the player to a place far away, such as with fast travel.
///
/// The first tick there needs the models of all things around the player. A tick that has to read them itself is many frames
/// long. So whoever sends him there asks [`is_ready_for`](Self::is_ready_for) in every frame, and sends him when that is true.
/// The loading screen covers the world meanwhile, so nobody sees how the old place goes and the new one comes.
///
/// A door needs none of this: what is behind the doors around a player is always made ready. Where a game begins nobody sends
/// him, but its first ticks need the same. So the loading screen stays until [`has_what_ticks_need`](Self::has_what_ticks_need).
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Journey {
    to: Option<(Space, Vec3)>,
    is_ready: bool,
    waited: Duration,
    /// Where the player is.
    pub(super) from: Option<(Space, Vec3)>,
    /// Frames have a limit here. Without one everything comes at once and nobody waits.
    waits: bool,
}

impl Journey {
    /// Whether the player can go to this place, in metres, without a frame that is late because of it.
    pub fn is_ready_for(&mut self, space: Space, place: Vec3) -> bool {
        let to = Some((space, place));
        if !self.waits || !is_elsewhere(self.from, to) {
            self.ends();
            return true;
        }
        if self.to != to {
            self.to = to;
            self.is_ready = false;
            self.waited = Duration::ZERO;
        }
        self.is_ready
    }

    /// Whether the player is on the way and not there yet.
    pub(super) const fn is_under_way(&self) -> bool {
        self.to.is_some()
    }

    /// Whether the ticks after the loading screen have what they need where the player is, so that none of them is long.
    pub(super) const fn has_what_ticks_need(&self) -> bool {
        self.is_ready || !self.waits
    }

    pub(super) const fn ends(&mut self) {
        self.to = None;
    }
}

/// Lets the simulation make the place ready.
pub(super) fn make_ready(
    mut journey: ResMut<'_, Journey>,
    arrival: Res<'_, Arrival>,
    game: Option<ResMut<'_, RunningGame>>,
    portion: Res<'_, Portion>,
    screen: Res<'_, LoadingScreen>,
    time: Option<Res<'_, Time<Real>>>,
) {
    let waits = portion.is_limited();
    if journey.waits != waits {
        journey.waits = waits;
    }
    let Some(mut game) = game else {
        return;
    };
    let here = journey.from.filter(|_| waits && arrival.way.is_some());
    let expected = journey.to.or(here);
    let expected = expected.map(|(space, place)| (space, to_plugin(place)));
    let before = game.expected();
    if before != expected {
        game.expect(expected);
    }
    if expected.is_none() {
        return;
    }
    if before.is_none() {
        journey.waited = Duration::ZERO;
    }
    // A frame in which the whole program stood still is no time in which somebody read.
    journey.waited += time.map_or_default(|time| time.delta()).min(LATEST);
    journey.is_ready = game.is_ready() && screen.covers() || journey.waited >= PATIENCE;
}

#[cfg(test)]
mod tests {
    use nvsim_testkit::id;

    use super::*;

    #[test]
    fn only_who_goes_far_waits_and_only_where_frames_have_a_limit() {
        let world = Space::World(id(0, 0x10));
        let mut journey = Journey {
            from: Some((world, Vec3::ZERO)),
            ..Journey::default()
        };
        assert!(journey.is_ready_for(world, Vec3::X * 900.0));
        journey.waits = true;
        assert!(journey.is_ready_for(world, Vec3::X * 9.0));
        assert!(!journey.is_under_way());
        assert!(!journey.is_ready_for(world, Vec3::X * 900.0));
        assert!(journey.is_under_way());
        journey.is_ready = true;
        assert!(journey.is_ready_for(world, Vec3::X * 900.0));
        // Another place is not ready because this one is.
        assert!(!journey.is_ready_for(Space::Inside(id(0, 0x20)), Vec3::X * 900.0));
    }
}
