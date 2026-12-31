// SPDX-License-Identifier: GPL-3.0-only

//! While a game is made the loading screen draws no more frames than it needs.
//!
//! Nothing else is in the picture then, and nothing comes in with a frame. With as many frames as the machine can draw, 450 in a
//! second, the thread that makes the game needed a fifth longer than with ten.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::time::{Duration, Instant};

use bevy::ecs::system::{Local, Query, Res};
use bevy::window::Monitor;
use nvengine_ui_bevy::LoadingScreen;

use super::Session;

/// What turns on the loading screen needs no more frames in a second.
const MOST: u32 = 120;
/// With fewer it would not turn. A screen that says that it shows fewer is not believed.
const LEAST: u32 = 30;
/// A screen that shows fewer sets the pace itself, when it does. So the pace here is quicker by this part of it, or the two would
/// miss each other.
const QUICKER: u32 = 10;

/// How long a frame is at least on screens that show so many pictures in a thousand seconds.
fn shortest(screens: impl IntoIterator<Item = u32>) -> Duration {
    let shown = screens.into_iter().max().unwrap_or(u32::MAX);
    let shown = shown.saturating_add(shown / QUICKER);
    let shown = shown.clamp(LEAST * 1000, MOST * 1000);
    Duration::from_secs(1000) / shown
}

/// When the last frame ended.
#[derive(Debug, Default)]
pub struct Pace(Option<Duration>);

impl Pace {
    /// How long this frame waits yet, which could end now, when a frame is so long at least. Nothing says that it can end at once.
    fn waits(&mut self, now: Duration, shortest: Option<Duration>) -> Duration {
        let due = self.0.zip(shortest).map(|(last, frame)| last + frame);
        let ends = due.map_or(now, |due| due.max(now));
        self.0 = Some(ends);
        ends.saturating_sub(now)
    }
}

/// Waits at the end of a frame that comes too early.
pub fn keep(
    mut pace: Local<'_, Pace>,
    mut zero: Local<'_, Option<Instant>>,
    session: Res<'_, Session>,
    screen: Option<Res<'_, LoadingScreen>>,
    screens: Query<'_, '_, &Monitor>,
) {
    let now = zero.get_or_insert_with(Instant::now).elapsed();
    let is_slow = session.is_making() && screen.is_some_and(|screen| screen.covers());
    let rates = screens.iter().filter_map(|one| one.refresh_rate_millihertz);
    let waits = pace.waits(now, is_slow.then(|| shortest(rates)));
    if !waits.is_zero() {
        std::thread::sleep(waits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MILLISECOND: Duration = Duration::from_millis(1);

    #[test]
    fn a_game_that_is_made_has_as_many_frames_as_the_screen_needs_and_the_world_as_many_as_there_are()
     {
        let mut pace = Pace::default();
        let mut now = Duration::ZERO;
        // Each frame works for a millisecond.
        let mut frame = |shortest| {
            now += MILLISECOND;
            let waits = pace.waits(now, shortest);
            now += waits;
            (now, waits)
        };
        frame(None);
        let shortest = Some(shortest([]));
        let frames = (0..).take_while(|_| frame(shortest).0 < Duration::from_secs(1));
        assert_eq!(frames.count(), 119);
        // The first frame of the world does not wait, and none after it.
        assert_eq!([frame(None).1, frame(None).1], [Duration::ZERO; 2]);
        // Neither does one that is long by itself.
        assert_eq!(pace.waits(now + 9 * MILLISECOND, shortest), Duration::ZERO);
    }

    #[test]
    fn a_screen_that_shows_fewer_pictures_gets_fewer() {
        let in_a_second = |screens: &[u32]| {
            let frame = shortest(screens.iter().copied());
            1.0 / frame.as_secs_f64()
        };
        let is_near = |one: f64, other: f64| (one - other).abs() < 0.1;
        assert!(is_near(in_a_second(&[]), 120.0));
        assert!(is_near(in_a_second(&[59_940]), 65.9));
        // Nobody knows on which of them the window is, so the quickest counts.
        assert!(is_near(in_a_second(&[60_000, 100_000]), 110.0));
        assert!(is_near(in_a_second(&[240_000]), 120.0));
        assert!(is_near(in_a_second(&[0]), 30.0));
    }
}
