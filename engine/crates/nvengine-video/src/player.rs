// SPDX-License-Identifier: GPL-3.0-only

//! Plays a film: which picture is seen when, and when the film is over.

use std::sync::Arc;
use std::time::Duration;

use nvengine_audio::LiveSound;

use crate::clock::FilmClock;
use crate::line::{FilmSound, Line, Open};
use crate::source::{FilmFrame, FilmSource};

/// How long the sound may take to begin. After that the film goes on without it.
const LATEST_SOUND: Duration = Duration::from_secs(1);

/// How long nothing that is seen or heard may come from a file. After that the film is over, so a file that never answers holds
/// nobody.
pub const PATIENCE: Duration = Duration::from_secs(10);

/// What a frame counts for at most in that. One that took longer says something of the machine and nothing of the file.
const LONGEST: Duration = Duration::from_millis(500);

/// What is known of the sound of a film in a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heard {
    /// Nobody plays it, or the film has none.
    Nothing,
    /// It was asked for and has not begun.
    Soon,
    /// It is at this place.
    At(Duration),
}

/// How a film ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilmEnd {
    /// It was shown to its end.
    Whole,
    /// Some of it could not be read, for this reason. What could be was shown.
    Damaged(String),
    /// Nothing of it was shown, for this reason.
    Refused(String),
    /// The player ended it, or something else in the engine did.
    Ended,
}

/// A film that plays. It knows no app, no sound device and no clock of the machine: who plays it says in every frame how much
/// time went by and how far the sound is.
///
/// The film is read on a thread of its own. When this goes, the thread ends and lets go of the file as soon as it is through with
/// the piece that it reads. One that waits for a file that never answers goes with the program.
#[derive(Debug)]
pub struct FilmPlayer {
    line: Arc<Line>,
    clock: FilmClock,
    seen: Option<FilmFrame>,
    /// How long nothing has come from the file.
    starved: Duration,
    /// How much had come of it in the last frame.
    came: (Duration, u64),
    /// How long the sound has not begun.
    waited: Duration,
    is_deaf: bool,
    left_out: u32,
    end: Option<FilmEnd>,
}

impl Drop for FilmPlayer {
    fn drop(&mut self) {
        self.line.stop();
    }
}

impl FilmPlayer {
    /// Begins to read a film, which is opened on a thread of its own. Of several sounds this one is heard.
    #[must_use]
    pub fn new(
        open: impl FnOnce() -> Result<Box<dyn FilmSource>, String> + Send + 'static,
        sound: usize,
    ) -> Self {
        let open: Open = Box::new(open);
        let (line, end) = match Line::read(open, sound) {
            Ok(line) => (line, None),
            Err(reason) => (Arc::default(), Some(FilmEnd::Refused(reason))),
        };
        Self {
            line,
            clock: FilmClock::default(),
            seen: None,
            starved: Duration::ZERO,
            came: <(Duration, u64)>::default(),
            waited: Duration::ZERO,
            is_deaf: false,
            left_out: 0,
            end,
        }
    }

    /// The sound of the film. There is one as soon as its first picture is there, so ask in every frame until then.
    #[must_use]
    pub fn sound(&self) -> Option<Arc<dyn LiveSound>> {
        let ahead = self.line.look();
        let is_ready = !ahead.frames.is_empty() || self.seen.is_some() || ahead.is_over();
        let rate = ahead.rate().filter(|_| is_ready && !self.is_deaf)?;
        let line = Arc::clone(&self.line);
        Some(Arc::new(FilmSound { line, rate }))
    }

    /// Whether the film goes on without its sound, because nobody plays it. It never comes back in this film.
    #[must_use]
    pub const fn is_deaf(&self) -> bool {
        self.is_deaf
    }

    /// How far the film is.
    #[must_use]
    pub const fn now(&self) -> Duration {
        self.clock.now()
    }

    /// How many pictures came too late to be seen.
    #[must_use]
    pub const fn left_out(&self) -> u32 {
        self.left_out
    }

    /// The picture that is seen. There is none before the first one comes.
    #[must_use]
    pub const fn seen(&self) -> Option<&FilmFrame> {
        self.seen.as_ref()
    }

    /// How the film ended, when it is over.
    #[must_use]
    pub const fn end(&self) -> Option<&FilmEnd> {
        self.end.as_ref()
    }

    /// Goes on by one frame, in which so much time passed.
    ///
    /// - The film is where its sound is. A picture that is late is left out, and the one that is seen stays meanwhile.
    /// - When the sound is shorter than the pictures, it is silent for the rest. When it is longer, the last picture stays.
    /// - Where nobody plays the sound, the time of the frame leads, and the film waits for a picture that is late.
    /// - Where a piece of the file is damaged, the film goes on behind it.
    pub fn go_on(&mut self, passed: Duration, heard: Heard) {
        if self.end.is_some() {
            return;
        }
        let line = Arc::clone(&self.line);
        let mut ahead = line.look();
        if ahead.is_refused() {
            let reason = ahead.fault.take().unwrap_or_default();
            self.end = Some(FilmEnd::Refused(reason));
            return;
        }
        // Nobody hears a sound before the first picture, so one that comes alone is as good as nothing.
        let is_silent = self.seen.is_none() || ahead.sound.is_empty();
        // A picture that is ahead may wait for a sound that the file never gives.
        let stands = ahead.is_reading() && ahead.came() == self.came;
        self.came = ahead.came();
        let nothing = stands || ahead.frames.is_empty() && is_silent && !ahead.is_over();
        if nothing {
            self.starved += passed.min(LONGEST);
            if self.starved > PATIENCE {
                let reason = "nothing came from the file for too long".to_owned();
                self.end = Some(if self.seen.is_some() {
                    FilmEnd::Damaged(reason)
                } else {
                    FilmEnd::Refused(reason)
                });
                return;
            }
        } else {
            self.starved = Duration::ZERO;
        }
        if self.seen.is_none() && ahead.frames.is_empty() && !ahead.is_over() {
            return;
        }

        let sound_ends = ahead.sound_end;
        let known = if ahead.is_over() {
            Duration::MAX
        } else {
            ahead.frames_end
        };
        let has_sound = ahead.rate().is_some();
        let is_fed = !ahead.sound.is_empty() || ahead.is_over();
        let leads = match heard {
            _ if self.is_deaf || !has_sound => false,
            Heard::Nothing => false,
            Heard::Soon => {
                self.waited += passed.min(LONGEST);
                self.waited <= LATEST_SOUND
            }
            Heard::At(at) => self.clock.follow(passed, at, is_fed),
        };
        if !leads {
            self.clock.free(passed, known);
        }
        let now = self.clock.now();
        let mut came = 0;
        while let Some(frame) = ahead.frames.pop_front_if(|frame| frame.at <= now) {
            self.seen = Some(frame);
            came += 1;
        }
        self.left_out += u32::try_from(came).unwrap_or(0).saturating_sub(1);
        let is_over = ahead.is_over() && ahead.frames.is_empty();
        if is_over && now >= ahead.frames_end.max(sound_ends) {
            self.end = Some(match (ahead.fault.take(), &self.seen) {
                (Some(reason), None) => FilmEnd::Refused(reason),
                (Some(reason), Some(_)) => FilmEnd::Damaged(reason),
                (None, None) => FilmEnd::Refused("there is no picture in the film".to_owned()),
                (None, Some(_)) => FilmEnd::Whole,
            });
        }
        line.shown(ahead, now);
        if !leads && !self.is_deaf {
            self.is_deaf = true;
            self.line.is_deaf();
        }
    }

    /// Waits until the thread has read as far ahead as it does.
    #[cfg(test)]
    pub(crate) fn settle(&self) {
        self.line.settle();
    }
}

#[cfg(test)]
pub mod tests;
