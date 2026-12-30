// SPDX-License-Identifier: GPL-3.0-only

//! What the ticks of one frame gave, and the system that makes them.

use bevy::ecs::resource::Resource;
use bevy::ecs::world::{Mut, World};
use bevy::time::{Real, Time};
use nvsim_core::{Answered, EventRecord};
use nvsim_game::Event;

use crate::deltas::{Followers, Moment, in_a_frame};
use crate::game::RunningGame;

/// What the ticks of this frame gave besides rows. It is written in
/// [`Stage::Step`](crate::Stage::Step) and holds for the rest of the frame.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
// state: mirror
pub struct Frame {
    /// How many ticks the frame made.
    pub ticks: u32,
    /// How far the frame is between the last tick and the next, from 0 up to 1. What is drawn stands
    /// that far between the last two ticks, so it is always one tick behind the simulation.
    pub fraction: f32,
    /// What happened in these ticks, the oldest first. Every event is in one frame.
    pub events: Vec<EventRecord<Event>>,
    /// What became of the commands of these ticks.
    pub answers: Vec<Answered>,
}

/// Hands the wall time of the frame to the game, and lets every follower read before the first tick
/// and after each one.
pub fn step(world: &mut World) {
    let wall = world.resource::<Time<Real>>().delta();
    let most = in_a_frame(world);
    let frame = world.resource_scope(|world, followers: Mut<'_, Followers>| {
        let tell = |world: &mut World, moment: Moment<'_>| {
            for read in &followers.0 {
                read(world, moment, most);
            }
        };
        let frame = world.try_resource_scope(|world, mut game: Mut<'_, RunningGame>| {
            game.advance(wall, |moment| tell(world, moment))
        });
        frame.unwrap_or_else(|| {
            tell(world, Moment::Start(None));
            Frame::default()
        })
    });
    *world.resource_mut::<Frame>() = frame;
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::app::App;
    use bevy::time::TimeUpdateStrategy;
    use nvsim_core::{CommandSource, Origin, Tick};
    use nvsim_world::rows::reference::ReferenceRow;

    use super::*;
    use crate::testing::{moved, simulation, there};
    use crate::{Deltas, LoopPlugins, follow};

    /// The time of three ticks.
    const THREE: Duration = Duration::from_millis(50);

    /// An app that has shown one frame of the game, in which no time went by.
    fn app(game: RunningGame) -> App {
        let mut app = App::new();
        app.add_plugins(LoopPlugins).insert_resource(game);
        follow::<ReferenceRow>(&mut app);
        frame(&mut app, Duration::ZERO);
        app
    }

    /// Shows a frame after this much time.
    fn frame(app: &mut App, wall: Duration) -> &Frame {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(wall));
        app.update();
        app.world().resource::<Frame>()
    }

    fn deltas(app: &App) -> &Deltas<ReferenceRow> {
        app.world().resource()
    }

    /// Where the reference stands by the first delivery, which has nothing else.
    fn at_start(app: &App) -> Option<[f32; 3]> {
        let start = deltas(app).start.as_ref()?;
        assert!(start.full && start.changed.is_empty() && start.removed.is_empty());
        let (id, row) = start.added.first()?;
        assert_eq!((*id, start.added.len()), (there(), 1));
        Some(row.position.xyz())
    }

    #[test]
    fn a_frame_with_three_ticks_offers_three_deltas_in_order() {
        let mut app = app(RunningGame::new(simulation(true)));
        assert_eq!(at_start(&app), Some([70.0, 0.0, 0.0]));
        assert_eq!(deltas(&app).ticks, []);

        let after = frame(&mut app, THREE);
        assert_eq!((after.ticks, after.fraction), (3, 0.0));
        let happened: Vec<_> = after.events.iter().map(|event| event.tick).collect();
        let order = [Tick(1), Tick(2), Tick(3)];
        assert_eq!(happened, order);

        let deltas = deltas(&app);
        assert_eq!(deltas.start, None);
        let ticks: Vec<_> = deltas.ticks.iter().map(|delta| delta.tick).collect();
        assert_eq!(ticks, order);
        // The reference turns around the middle: every tick has its own place, and only that.
        let x = |at: usize| deltas.ticks[at].changed[0].1.position.xyz()[0];
        assert!(70.0 > x(0) && x(0) > x(1) && x(1) > x(2), "{deltas:?}");
        assert!(deltas.ticks.iter().all(|delta| !delta.full));
    }

    #[test]
    fn a_frame_without_a_tick_moves_only_the_fraction() {
        let mut app = app(RunningGame::new(simulation(true)));
        frame(&mut app, THREE);
        // A fifth of a tick each time.
        let short = THREE / 15;
        for fifths in [1_u8, 2] {
            let after = frame(&mut app, short);
            let (want, off) = (f32::from(fifths) / 5.0, 0.001);
            assert!((after.fraction - want).abs() < off, "{after:?}");
            let fraction = after.fraction;
            let nothing = Frame {
                fraction,
                ..Frame::default()
            };
            assert_eq!(*after, nothing);
            assert_eq!((at_start(&app), &deltas(&app).ticks[..]), (None, &[][..]));
            let world = app.world().resource::<RunningGame>().world();
            assert_eq!(world.tick(), Tick(3));
        }
    }

    #[test]
    fn a_command_is_answered_in_the_frame_that_applies_it() {
        let mut app = app(RunningGame::new(simulation(false)));
        let mut game = app.world_mut().resource_mut::<RunningGame>();
        let to = moved(there(), [1.0; 3]);
        let sent = game.send(CommandSource::Lab, to);
        assert_eq!(sent, Ok(1));
        assert_eq!(frame(&mut app, Duration::ZERO).answers, []);
        let after = frame(&mut app, THREE);
        assert_eq!((after.answers.len(), after.answers[0].seq), (1, 1));
        let origin = Origin::Command {
            source: CommandSource::Lab,
            seq: 1,
        };
        assert_eq!(after.events.len(), 1);
        assert_eq!(after.events[0].origin, origin);
        let changed = |delta: &nvsim_core::ProjectionDelta<_>| delta.changed.len();
        let ticks: Vec<_> = deltas(&app).ticks.iter().map(changed).collect();
        assert_eq!(ticks, [1, 0, 0]);
    }

    #[test]
    fn a_load_and_the_end_of_a_game_reach_the_followers_without_a_tick() {
        let mut app = app(RunningGame::new(simulation(true)));
        let new = app.world().resource::<RunningGame>().save().unwrap();
        frame(&mut app, THREE);
        let mut game = app.world_mut().resource_mut::<RunningGame>();
        game.load(new).unwrap();
        assert_eq!(frame(&mut app, Duration::ZERO).ticks, 0);
        assert_eq!(at_start(&app), Some([70.0, 0.0, 0.0]));
        // Only what happens from now on is new.
        assert_eq!(frame(&mut app, THREE).events.len(), 3);

        app.world_mut().remove_resource::<RunningGame>();
        assert_eq!(*frame(&mut app, THREE), Frame::default());
        let start = deltas(&app).start.as_ref().unwrap();
        assert!(start.full && start.added.is_empty());
        frame(&mut app, THREE);
        assert_eq!((&deltas(&app).start, deltas(&app).ticks.len()), (&None, 0));
    }

    #[test]
    fn asking_twice_for_a_kind_of_row_is_asking_once() {
        let mut app = app(RunningGame::new(simulation(true)));
        follow::<ReferenceRow>(&mut app);
        frame(&mut app, THREE);
        assert_eq!(deltas(&app).ticks.len(), 3);
    }
}
