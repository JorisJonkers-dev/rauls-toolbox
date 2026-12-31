// SPDX-License-Identifier: GPL-3.0-only

//! The rows that the engine follows, as the ticks of one frame changed them.

use std::fmt;

use bevy::app::App;
use bevy::ecs::resource::Resource;
use bevy::ecs::world::World;
use bevy::time::TimeUpdateStrategy;
use nvsim_core::{EventSeq, Projection, ProjectionDelta, Subscription, Tick};

use crate::GameWorld;

/// So many rows of each kind come in one frame when a game begins or is loaded. A large game has a million references, and the
/// picture would stand still for two seconds if all of them came at once.
const IN_A_FRAME: usize = 20_000;
/// The first frame takes this part of it, because everybody drops what he has of the game before in that frame.
const FIRST: usize = 10;

/// A kind of row that the engine can follow: every [`Projection`] whose rows may go from one thread
/// to another.
pub trait Followed: Projection<Row: Send + Sync> {}

impl<P: Projection<Row: Send + Sync>> Followed for P {}

/// What changed in the rows of one kind in this frame. [`follow`] asks for it. It is written in
/// [`Stage::Step`](crate::Stage::Step) and holds for the rest of the frame.
#[derive(Resource)]
// state: mirror
pub struct Deltas<P: Followed> {
    /// What there is before the first tick of this frame, when the reader has to start anew: in the
    /// first frame of a game, and after a load. When the game is gone, it is full and empty. It has
    /// the first rows of a large game, and those that it leaves out come in the next frames.
    pub start: Option<ProjectionDelta<P::Row>>,
    /// The next rows that the last [`start`](Self::start) left out, as they are before the first tick of this frame. The game
    /// goes on meanwhile. No tick says anything of a form whose row has not come.
    pub more: Option<ProjectionDelta<P::Row>>,
    /// One delivery for every tick of this frame, the oldest first.
    pub ticks: Vec<ProjectionDelta<P::Row>>,
    place: Option<Subscription<P>>,
    /// How many rows the last start still leaves out.
    left: usize,
}

impl<P: Followed> Default for Deltas<P> {
    fn default() -> Self {
        Self {
            start: None,
            more: None,
            ticks: Vec::new(),
            place: None,
            left: 0,
        }
    }
}

impl<P: Followed> fmt::Debug for Deltas<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Deltas")
            .field("start", &self.start.is_some())
            .field("left", &self.left)
            .field("ticks", &self.ticks.len())
            .finish_non_exhaustive()
    }
}

/// The moments of a frame at which the rows are read.
#[derive(Clone, Copy)]
pub enum Moment<'a> {
    /// Before the first tick, also when there is none in this frame. Nothing when no game runs.
    Start(Option<&'a GameWorld>),
    /// After a tick.
    Tick(&'a GameWorld),
}

impl<P: Followed> Deltas<P> {
    /// Everything that a reader has to learn in this frame, in the order in which it happened.
    pub fn all(&self) -> impl Iterator<Item = &ProjectionDelta<P::Row>> {
        self.start.iter().chain(&self.more).chain(&self.ticks)
    }

    /// How many rows of a game that began are still to come in the next frames.
    #[must_use]
    pub const fn left(&self) -> usize {
        self.left
    }

    /// Takes at most `most` rows of a game that begins.
    fn read(&mut self, moment: Moment<'_>, most: usize) {
        match moment {
            Moment::Start(game) => {
                self.ticks.clear();
                (self.start, self.more, self.left) = (None, None, 0);
                let Some(world) = game else {
                    self.start = self.place.take().map(|_| nothing());
                    return;
                };
                let place = self.place.get_or_insert_default();
                place.takes((most / FIRST).max(1));
                // Nothing has changed since the last tick, unless this is another world.
                self.start = Some(world.project(place)).filter(|delta| delta.full);
                if self.start.is_none() {
                    place.takes(most);
                    self.more = world.project_more(place);
                }
                self.left = world.still_to_come(place);
            }
            Moment::Tick(world) => {
                let place = self.place.get_or_insert_default();
                self.ticks.push(world.project(place));
            }
        }
    }
}

/// How many rows of a game that begins one frame takes. All of them when a test or a picture says how long a frame is: it has
/// to show the same in every run.
pub fn in_a_frame(world: &World) -> usize {
    let given = world.get_resource::<TimeUpdateStrategy>();
    let is_played = given.is_none_or(|given| matches!(given, TimeUpdateStrategy::Automatic));
    if is_played { IN_A_FRAME } else { usize::MAX }
}

/// The delivery with which a reader drops all it has.
const fn nothing<R>() -> ProjectionDelta<R> {
    ProjectionDelta {
        tick: Tick(0),
        events: EventSeq(0),
        full: true,
        added: Vec::new(),
        changed: Vec::new(),
        removed: Vec::new(),
    }
}

/// How the rows of one kind are read, without the kind. The number is the most that one frame takes of a game that begins.
pub type Read = fn(&mut World, Moment<'_>, usize);

/// Every kind of row that is followed.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Followers(pub Vec<Read>);

/// Asks for the rows of this kind. From then on [`Deltas`] of the kind is in the app. Asking twice
/// is the same as asking once.
pub fn follow<P: Followed>(app: &mut App) {
    if app.world().contains_resource::<Deltas<P>>() {
        return;
    }
    let read: Read = |world, moment, most| {
        world.resource_mut::<Deltas<P>>().read(moment, most);
    };
    app.init_resource::<Deltas<P>>()
        .init_resource::<Followers>();
    app.world_mut().resource_mut::<Followers>().0.push(read);
}

#[cfg(test)]
mod tests {
    use bevy::app::App;
    use nvsim_core::CommandSource;
    use nvsim_testkit::{id, placed};
    use nvsim_world::rows::reference::ReferenceRow;

    use super::*;
    use crate::testing::{moved, of};
    use crate::{LoopPlugins, RunningGame};

    #[test]
    fn a_large_game_comes_in_parts_while_it_goes_on() {
        let placed = [1, 2, 3, 4, 5].map(|at| placed(0x10 + at, 7, [70.0, 0.0, 0.0]));
        let begins = || RunningGame::new(of(&[("Base.esm", &[], &placed)]));
        let (mut game, after) = (begins(), begins());
        let mut rows = Deltas::<ReferenceRow>::default();
        let ids = |rows: &Deltas<ReferenceRow>| {
            let came = rows.all().flat_map(|delta| &delta.added);
            let came: Vec<_> = came
                .map(|(id, _)| id.as_u64() - self::id(0, 0x10).as_u64())
                .collect();
            (rows.start.is_some(), came, rows.left())
        };
        rows.read(Moment::Start(Some(game.world())), 2);
        assert_eq!(ids(&rows), (true, vec![1], 4));

        // Two things move before the row of the second one has come.
        for at in [1, 5] {
            let to = moved(id(0, 0x10 + at), [9.0; 3]);
            game.send(CommandSource::Lab, to).unwrap();
        }
        let tick = game.ticks_per_second().get();
        let tick = std::time::Duration::from_secs(1) / tick * 11 / 10;
        game.advance(tick, |moment| rows.read(moment, 2));
        assert_eq!(ids(&rows), (false, vec![2, 3], 2));
        let changed: Vec<_> = rows.ticks[0].changed.iter().map(|(id, _)| *id).collect();
        assert_eq!(changed, [id(0, 0x11)]);
        rows.read(Moment::Start(Some(game.world())), 2);
        assert_eq!(ids(&rows), (false, vec![4, 5], 0));
        let row = &rows.more.as_ref().unwrap().added[1].1;
        assert_eq!(row.position.xyz(), [9.0; 3]);
        rows.read(Moment::Start(Some(game.world())), 2);
        assert_eq!(ids(&rows), (false, vec![], 0));

        // Another game begins from the front, and its end takes everything away.
        rows.read(Moment::Start(Some(after.world())), 2);
        assert_eq!(ids(&rows), (true, vec![1], 4));
        rows.read(Moment::Start(None), 2);
        assert_eq!(ids(&rows), (true, vec![], 0));
    }

    #[test]
    fn only_a_picture_that_somebody_waits_for_takes_all_at_once() {
        let mut app = App::new();
        app.add_plugins(LoopPlugins);
        assert_eq!(in_a_frame(app.world()), IN_A_FRAME);
        let frame = std::time::Duration::from_millis(16);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(frame));
        assert_eq!(in_a_frame(app.world()), usize::MAX);
    }
}
