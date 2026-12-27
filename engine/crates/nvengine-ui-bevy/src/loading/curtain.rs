// SPDX-License-Identifier: GPL-3.0-only

//! How long the loading screen is there, and how it comes and goes. It knows no clock: whoever draws says how long the last
//! picture was on the screen.

use std::time::Duration;

/// The loading screen is never there for less than this, or nobody could see what it was.
pub const LEAST: Duration = Duration::from_millis(500);
/// How long it takes to come out of the dark. It goes in the same time: half of it into the dark, and half for the world to come
/// out of it.
pub const FADE: Duration = Duration::from_millis(333);
/// How long it stays when everything is loaded, so the ball falls into its pocket and a player sees that the bar is full.
const FULL: Duration = Duration::from_millis(150);
/// The longest step of a fade. After a picture that took long, it goes on from where it was seen.
const LATEST: Duration = Duration::from_millis(50);

/// What is on the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum Does {
    /// The world.
    #[default]
    World,
    /// The loading screen, for so long already. When everything is loaded, that is so for as long as the second one says.
    Loads(Duration, Option<Duration>),
    /// The loading screen goes into the dark.
    Darkens,
    /// The world comes out of the dark.
    Clears,
}

/// Opens and closes the loading screen.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Curtain {
    does: Does,
    /// How dark it is over everything, from 0 to 1.
    dark: f32,
}

impl Curtain {
    /// Goes on after a picture that was seen for so long. `loads` says that something is loaded now. With `still` nothing fades.
    pub fn step(&mut self, seen: Duration, loads: bool, still: bool) {
        let soft = |time: Duration| {
            if still {
                1.0
            } else {
                seen.min(LATEST).as_secs_f32() / time.as_secs_f32()
            }
        };
        self.does = match self.does {
            Does::World | Does::Clears if loads => {
                // The place that was there is gone at once, so what comes first is the dark.
                self.dark = if still { 0.0 } else { 1.0 };
                Does::Loads(Duration::ZERO, None)
            }
            Does::Darkens if loads => Does::Loads(LEAST, None),
            Does::Loads(open, full) => {
                self.dark = (self.dark - soft(FADE)).max(0.0);
                let open = open + seen;
                let full = (!loads).then(|| full.map_or(Duration::ZERO, |full| full + seen));
                match full {
                    Some(full) if full >= FULL && open >= LEAST => Does::Darkens,
                    _ => Does::Loads(open, full),
                }
            }
            Does::Darkens => {
                self.dark = (self.dark + soft(FADE / 2)).min(1.0);
                if self.dark >= 1.0 {
                    self.dark = if still { 0.0 } else { 1.0 };
                    Does::Clears
                } else {
                    Does::Darkens
                }
            }
            Does::Clears => {
                self.dark = (self.dark - soft(FADE / 2)).max(0.0);
                if self.dark <= 0.0 {
                    Does::World
                } else {
                    Does::Clears
                }
            }
            Does::World => Does::World,
        };
    }

    /// Whether the loading screen is there.
    pub const fn is_open(&self) -> bool {
        matches!(self.does, Does::Loads(..) | Does::Darkens)
    }

    /// How dark it is over everything, from 0 to 1.
    pub const fn dark(&self) -> f32 {
        self.dark
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_micros(16_667);

    /// Goes on until it is so, and says for how long that took.
    fn until(
        curtain: &mut Curtain,
        loads: bool,
        still: bool,
        is_so: impl Fn(&Curtain) -> bool,
    ) -> Duration {
        let mut time = Duration::ZERO;
        while !is_so(curtain) {
            curtain.step(FRAME, loads, still);
            time += FRAME;
            assert!(time < Duration::from_secs(5), "{curtain:?}");
        }
        time
    }

    fn is_about(is: Duration, millis: u64) -> bool {
        is.abs_diff(Duration::from_millis(millis)) <= 3 * FRAME
    }

    #[test]
    fn it_stays_for_half_a_second_however_fast_the_place_is_there() {
        let mut curtain = Curtain::default();
        curtain.step(FRAME, true, false);
        assert!(curtain.is_open());
        let open = until(&mut curtain, false, false, |curtain| !curtain.is_open());
        // It is not less by the picture that was seen last, and it goes in half of a third of a second.
        assert!(open >= LEAST && is_about(open, 500 + 167), "{open:?}");
    }

    #[test]
    fn it_comes_and_goes_in_a_third_of_a_second() {
        let mut curtain = Curtain::default();
        curtain.step(FRAME, true, false);
        // Nothing of an empty place is seen before it.
        assert_eq!(curtain.dark(), 1.0);
        let comes = until(&mut curtain, true, false, |curtain| curtain.dark() == 0.0);
        assert!(is_about(comes, 333), "{comes:?}");
        for _ in 0..60 {
            curtain.step(FRAME, true, false);
            assert_eq!((curtain.is_open(), curtain.dark()), (true, 0.0));
        }
        until(&mut curtain, false, false, |curtain| curtain.dark() > 0.0);
        let mut last = curtain.dark();
        let mut time = FRAME;
        while curtain != Curtain::default() {
            curtain.step(FRAME, false, false);
            time += FRAME;
            // No picture is much darker or lighter than the one before, and it is dark when the menu goes.
            assert!((curtain.dark() - last).abs() < 0.12, "{curtain:?}");
            last = curtain.dark();
        }
        assert!(is_about(time, 333), "{time:?}");
    }

    #[test]
    fn a_picture_that_was_late_does_not_make_the_fade_jump() {
        let mut curtain = Curtain::default();
        curtain.step(FRAME, true, false);
        curtain.step(Duration::from_millis(200), true, false);
        assert!(curtain.dark() > 0.8, "{curtain:?}");
        // But the player saw the screen for that long.
        curtain.step(LEAST, false, false);
        curtain.step(FULL, false, false);
        let closes = until(&mut curtain, false, false, |curtain| !curtain.is_open());
        assert!(closes < Duration::from_millis(250), "{closes:?}");
    }

    #[test]
    fn with_less_motion_it_is_there_or_not() {
        let mut curtain = Curtain::default();
        curtain.step(FRAME, true, true);
        let mut open = Duration::ZERO;
        while curtain != Curtain::default() {
            assert_eq!(curtain.dark(), 0.0);
            curtain.step(FRAME, false, true);
            open += FRAME;
        }
        assert!(is_about(open, 500), "{open:?}");
    }

    #[test]
    fn the_next_place_opens_it_again_while_it_goes() {
        let mut curtain = Curtain::default();
        curtain.step(FRAME, true, false);
        until(&mut curtain, false, false, |curtain| {
            curtain.does == Does::Darkens
        });
        curtain.step(FRAME, false, false);
        let dark = curtain.dark();
        curtain.step(FRAME, true, false);
        assert!(curtain.is_open());
        until(&mut curtain, true, false, |curtain| curtain.dark() == 0.0);
        assert!(dark > 0.0);
        // And over the world that comes out of the dark, too.
        until(&mut curtain, false, false, |curtain| !curtain.is_open());
        curtain.step(FRAME, true, false);
        assert_eq!((curtain.is_open(), curtain.dark()), (true, 1.0));
    }
}
