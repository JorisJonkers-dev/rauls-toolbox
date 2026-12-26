// SPDX-License-Identifier: GPL-3.0-only

//! The two numbers of the clock as settings.

use std::num::NonZeroU32;

use bevy::ecs::system::ResMut;
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, TakesEffect};
use nvsim_core::TickClock;

use crate::RunningGame;

/// How many ticks a second of the game has. It belongs to the save, and a new value counts from the
/// load of a save that is made after the change.
pub const TICKS_PER_SECOND: SettingKey<i64> = SettingKey::new("loop.ticks-per-second");

/// How many ticks one frame makes at most. It is a matter of the machine, and counts at once.
pub const MOST_TICKS_PER_FRAME: SettingKey<i64> = SettingKey::new("loop.most-ticks-per-frame");

/// Both settings. The defaults are those of a new clock, which are a choice of this engine and say
/// nothing about how any game steps.
pub fn defs() -> [SettingDef; 2] {
    let clock = TickClock::default();
    [
        SettingDef::number(
            TICKS_PER_SECOND,
            "Simulation rate",
            "How many times per second the game works out what happens. More are finer and need a faster \
             processor. The number is saved with the game, and a new one counts after you save and \
             load.",
            20..=240,
            clock.per_second().get().into(),
        )
        .takes_effect(TakesEffect::NextLoad)
        .of_the_game(),
        SettingDef::number(
            MOST_TICKS_PER_FRAME,
            "Max simulation steps per frame",
            "How many steps the game may catch up on between two frames. When the computer is too \
             slow, a low number makes the game run slower, and a high one makes it stutter.",
            1..=60,
            clock.most_at_once().get().into(),
        ),
    ]
}

/// Hands the game its numbers before the stages of a frame, and tells the settings which rate a game
/// has that was started or loaded since the last frame.
pub fn follow(mut settings: ResMut<'_, Settings>, game: Option<ResMut<'_, RunningGame>>) {
    let Some(mut game) = game else {
        return;
    };
    if game.started {
        game.started = false;
        let rate = SettingValue::Integer(game.ticks_per_second().get().into());
        settings.game_started([(TICKS_PER_SECOND.name(), rate)]);
    }
    let rate = above_zero(settings.get_chosen(TICKS_PER_SECOND));
    game.set_clock(rate, above_zero(settings.get(MOST_TICKS_PER_FRAME)));
}

/// The range of both settings begins above zero, and a save has no rate of zero.
fn above_zero(number: i64) -> NonZeroU32 {
    let number = u32::try_from(number).unwrap_or(u32::MAX);
    NonZeroU32::new(number).unwrap_or(NonZeroU32::MIN)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::app::App;
    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::testing::simulation;
    use crate::{Frame, LoopPlugins};

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(LoopPlugins)
            .insert_resource(RunningGame::new(simulation(false)));
        frame(&mut app, 0);
        app
    }

    /// Shows a frame after this many milliseconds and gives its ticks.
    fn frame(app: &mut App, milliseconds: u64) -> u32 {
        let wall = Duration::from_millis(milliseconds);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(wall));
        app.update();
        app.world().resource::<Frame>().ticks
    }

    fn set(app: &mut App, key: SettingKey<i64>, value: i64) -> TakesEffect {
        let mut settings = app.world_mut().resource_mut::<Settings>();
        settings
            .set(key.name(), SettingValue::Integer(value))
            .unwrap()
    }

    /// The rate in force and the one that was chosen.
    fn rates(app: &App) -> (i64, i64) {
        let settings = app.world().resource::<Settings>();
        (
            settings.get(TICKS_PER_SECOND),
            settings.get_chosen(TICKS_PER_SECOND),
        )
    }

    #[test]
    fn a_new_limit_counts_in_the_next_frame() {
        let mut app = app();
        assert_eq!(frame(&mut app, 1000), 5);
        assert_eq!(set(&mut app, MOST_TICKS_PER_FRAME, 8), TakesEffect::AtOnce);
        assert_eq!(frame(&mut app, 1000), 8);
    }

    #[test]
    fn a_new_rate_is_saved_and_counts_from_the_load() {
        let mut app = app();
        let old = app.world().resource::<RunningGame>().save().unwrap();
        assert_eq!(set(&mut app, TICKS_PER_SECOND, 30), TakesEffect::NextLoad);
        // The game goes on with its own rate.
        assert_eq!((frame(&mut app, 50), rates(&app)), (3, (60, 30)));
        let new = app.world().resource::<RunningGame>().save().unwrap();

        // Every save has its own rate, whatever was chosen in the game before it.
        for (save, rate, ticks) in [(old.clone(), 60, 3), (new, 30, 1), (old, 60, 3)] {
            set(&mut app, TICKS_PER_SECOND, 100);
            let mut game = app.world_mut().resource_mut::<RunningGame>();
            assert!(game.load(save).unwrap().is_empty());
            assert_eq!((frame(&mut app, 50), rates(&app)), (ticks, (rate, rate)));
        }
        // A new game has the default again.
        set(&mut app, TICKS_PER_SECOND, 100);
        app.insert_resource(RunningGame::new(simulation(false)));
        assert_eq!((frame(&mut app, 50), rates(&app)), (3, (60, 60)));
    }
}
