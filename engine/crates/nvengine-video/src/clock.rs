// SPDX-License-Identifier: GPL-3.0-only

//! How far a film is.

use std::time::Duration;

/// How far the pictures may be ahead of what the sound device last told. It tells its place once for each piece that it plays,
/// and between two of them the time of the frame goes on.
pub const LEAD: Duration = Duration::from_millis(60);

/// How long the sound may stand still although it has samples. After that its device is taken for gone.
pub const STANDS: Duration = Duration::from_secs(2);

/// The clock of a film. The sound leads it: a small fault in the time of a picture is not seen, and one in the sound is heard.
/// It never goes back.
#[derive(Debug, Clone, Default)]
pub struct FilmClock {
    now: Duration,
    /// Where the sound was last.
    heard: Duration,
    /// For how long it has been there.
    still: Duration,
}

impl FilmClock {
    /// How far the film is.
    pub const fn now(&self) -> Duration {
        self.now
    }

    /// Goes on by itself, by the time of the frame, and never further than `until`.
    pub fn free(&mut self, passed: Duration, until: Duration) {
        self.now = self.now.max((self.now + passed).min(until));
    }

    /// Goes on with the sound, which is `at` this place. `is_fed` says whether the sound had samples to go on with. Says
    /// whether the sound still leads.
    pub fn follow(&mut self, passed: Duration, at: Duration, is_fed: bool) -> bool {
        if at != self.heard {
            self.heard = at;
            self.still = Duration::ZERO;
        } else if is_fed {
            self.still += passed;
        }
        let next = (self.now + passed).clamp(at, at + LEAD);
        self.now = self.now.max(next);
        self.still <= STANDS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(count: u64) -> Duration {
        Duration::from_millis(count)
    }

    #[test]
    fn between_two_words_of_the_sound_the_frame_goes_on_and_never_far() {
        let mut clock = FilmClock::default();
        // The device tells its place every 40 ms, and the frames are 10 ms long.
        for frame in 1..100 {
            assert!(clock.follow(ms(10), ms(frame / 4 * 40), true));
            let real = ms(frame * 10);
            assert!(
                clock.now() <= real && clock.now() + ms(40) > real,
                "{clock:?}"
            );
        }
        // A frame that takes long is caught up with at once.
        assert!(clock.follow(ms(500), ms(1480), true));
        assert_eq!(clock.now(), ms(1490));
    }

    #[test]
    fn a_sound_that_stands_holds_the_pictures_and_leads_no_more_after_a_while() {
        let mut clock = FilmClock::default();
        clock.follow(ms(10), ms(100), true);
        // It has no samples, so it is not the fault of the device.
        for _ in 0..500 {
            assert!(clock.follow(ms(10), ms(100), false));
        }
        assert_eq!(clock.now(), ms(100) + LEAD);
        let frames = (0..500).take_while(|_| clock.follow(ms(10), ms(100), true));
        assert_eq!(frames.count(), 200);
        clock.free(ms(10), ms(1000));
        assert_eq!(clock.now(), ms(110) + LEAD);
        clock.free(ms(5000), ms(1000));
        clock.free(ms(10), ms(500));
        assert_eq!(
            clock.now(),
            ms(1000),
            "it waits for the film and never goes back"
        );
    }
}
