// SPDX-License-Identifier: GPL-3.0-only

//! What was read of a film ahead of what is seen, and the thread that reads it.

use std::collections::VecDeque;
use std::fmt;
use std::ops::RangeInclusive;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use nvengine_audio::{Live, LiveSound};

use crate::source::{FilmFrame, FilmInfo, FilmSource, LARGEST, Piece};

/// Opens a film, on the thread that reads it.
pub type Open = Box<dyn FnOnce() -> Result<Box<dyn FilmSource>, String> + Send>;

/// How far the pictures and the sound are read ahead, when so many pictures do not take too much memory. A frame that takes
/// that long costs nothing but the pictures of that time.
const AHEAD: Duration = Duration::from_millis(500);
/// How many pictures are read ahead at most for their own sake.
const FRAMES: usize = 12;
/// How many pictures wait at most, when a file has its sound far behind them. One of 1280 by 720 pixels takes almost 4 MB.
const MOST_FRAMES: usize = 24;
/// How much sound waits at most, when a file has its pictures far behind it.
const MOST_SOUND: Duration = Duration::from_secs(20);
/// How far the time of the next samples may be from the end of the ones before. Less than that is how a file rounds its times.
/// More is a piece that was lost, or one that comes too late.
const GAP: Duration = Duration::from_millis(100);
/// How many samples are taken at once.
const SAMPLES: usize = 2048;
/// How many pieces of a film may be damaged. After that nothing more is read.
const MOST_FAULTS: usize = 100;

/// What was read of a film and not used yet. The film's thread puts it in, and the frame and the sound device take it out.
#[derive(Default)]
pub struct Line {
    ahead: Mutex<Ahead>,
    /// Somebody took something out, or nobody wants more.
    taken: Condvar,
    /// The thread waits or is through. Only a test waits for that.
    rests: Condvar,
}

/// How many samples a second a sound may have.
const RATES: RangeInclusive<u32> = 1000..=384_000;

/// What there is of a film.
#[derive(Default)]
pub struct Ahead {
    /// How large it is and what it has. Nothing while it is being opened.
    pub info: Option<FilmInfo>,
    pub frames: VecDeque<FilmFrame>,
    /// When the last picture that was read is over.
    pub frames_end: Duration,
    /// The samples of the sound that is heard.
    pub sound: VecDeque<[f32; 2]>,
    /// How long that sound is, as far as it was read.
    pub sound_end: Duration,
    /// What the thread does.
    stage: Stage,
    /// The first thing that was wrong.
    pub fault: Option<String>,
    /// How far the film was shown.
    pub now: Duration,
    /// How many samples were read.
    samples: u64,
    /// Which sound of the film is heard, when it has that one.
    chosen: usize,
    /// Nobody hears the sound, so it is not kept.
    is_deaf: bool,
    /// Nobody wants more of the film.
    stops: bool,
}

/// What the thread of a film does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Stage {
    #[default]
    Reads,
    /// As much was read ahead as there is room for.
    Waits,
    /// Everything was read.
    Over,
}

impl fmt::Debug for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ahead = self.look();
        f.debug_struct("Line")
            .field("frames", &ahead.frames.len())
            .field("samples", &ahead.sound.len())
            .field("stage", &ahead.stage)
            .finish_non_exhaustive()
    }
}

impl Ahead {
    /// Whether everything was read.
    pub fn is_over(&self) -> bool {
        self.stage == Stage::Over
    }

    /// Whether the film could not be opened at all.
    pub fn is_refused(&self) -> bool {
        self.is_over() && self.info.is_none()
    }

    /// Whether the thread asks the file for more.
    pub fn is_reading(&self) -> bool {
        self.stage == Stage::Reads
    }

    /// How much came so far: where the pictures end, and how many samples there were.
    pub const fn came(&self) -> (Duration, u64) {
        (self.frames_end, self.samples)
    }

    /// How many samples a second has of the sound that is heard.
    pub fn rate(&self) -> Option<u32> {
        self.info.as_ref()?.sounds.get(self.chosen).copied()
    }

    /// Whether more has to be read.
    fn is_hungry(&self) -> bool {
        let no_frames = self.frames.len() < FRAMES && self.frames_end < self.now + AHEAD;
        let Some(rate) = self.rate().filter(|_| !self.is_deaf) else {
            return no_frames;
        };
        let holds = |time| count(time, rate).is_some_and(|samples| self.sound.len() >= samples);
        let is_full = self.frames.len() >= MOST_FRAMES || holds(MOST_SOUND);
        !is_full && (no_frames || !holds(AHEAD))
    }

    /// Takes in what comes next of the sound.
    fn add(&mut self, rate: u32, samples: impl ExactSizeIterator<Item = [f32; 2]>) {
        self.samples += samples.len() as u64;
        self.sound_end = length(self.samples, rate);
        if !self.is_deaf {
            self.sound.extend(samples);
        }
    }

    /// The file goes on without sound, and there is no room for more pictures: puts silence up to the last of them. Otherwise
    /// the pictures would wait for a sound that never comes.
    fn go_on_silently(&mut self, rate: u32) {
        if self.frames.len() >= MOST_FRAMES
            && let Some(last) = self.frames.back()
        {
            let silence = count(last.at.saturating_sub(self.sound_end), rate);
            let silence = silence.unwrap_or(0).min(SAMPLES);
            self.add(rate, std::iter::repeat_n([0.0; 2], silence));
        }
    }

    /// Takes a piece in. Says what is wrong with it.
    fn put(&mut self, piece: Piece) -> Result<(), String> {
        match piece {
            Piece::Frame(frame) => {
                let size = self.info.as_ref().map(|info| info.size);
                if Some(frame.picture.size()) != size {
                    return Err("a picture has another size than the film".to_owned());
                }
                if self.frames.back().is_some_and(|last| last.at > frame.at) {
                    return Err("a picture comes before the one that it follows".to_owned());
                }
                self.frames_end = self.frames_end.max(frame.end());
                self.frames.push_back(frame);
            }
            Piece::Sound { of, at, samples } if of == self.chosen => {
                let Some(rate) = self.rate() else {
                    return Ok(());
                };
                let gap = at.saturating_sub(self.sound_end);
                if gap > GAP {
                    let silence = count(gap, rate)
                        .filter(|_| gap < MOST_SOUND)
                        .ok_or("a piece of the sound comes too long after the one before")?;
                    self.add(rate, std::iter::repeat_n([0.0; 2], silence));
                }
                let late = self.sound_end.saturating_sub(at);
                let missed = if late > GAP { count(late, rate) } else { None };
                self.add(rate, samples.into_iter().skip(missed.unwrap_or(0)));
            }
            Piece::Sound { .. } => {}
        }
        Ok(())
    }
}

/// How many samples a while has.
fn count(time: Duration, rate: u32) -> Option<usize> {
    let samples = time.as_nanos() * u128::from(rate) / 1_000_000_000;
    usize::try_from(samples).ok()
}

/// How long so many samples are.
fn length(samples: u64, rate: u32) -> Duration {
    let rate = u64::from(rate.max(1));
    let rest = samples % rate * 1_000_000_000 / rate;
    Duration::from_secs(samples / rate) + Duration::from_nanos(rest)
}

fn check(info: &FilmInfo) -> Result<(), String> {
    let [wide, high] = info.size;
    let fits = 1..=LARGEST;
    if !fits.contains(&wide) || !fits.contains(&high) {
        return Err(format!("the film is {wide} by {high} pixels large"));
    }
    match info.sounds.iter().find(|rate| !RATES.contains(rate)) {
        Some(rate) => Err(format!("a sound of the film has {rate} samples a second")),
        None => Ok(()),
    }
}

impl Line {
    /// Opens a film and reads it on a thread of its own, of which this sound is heard.
    ///
    /// # Errors
    ///
    /// Returns why there is no thread.
    pub fn read(open: Open, chosen: usize) -> Result<Arc<Self>, String> {
        let line = Self::default();
        line.look().chosen = chosen;
        let line = Arc::new(line);
        let reads = Arc::clone(&line);
        let thread = std::thread::Builder::new().name("film".to_owned());
        let thread = thread.spawn(move || reads.run(open));
        thread.map_err(|error| format!("there is no thread for the film: {error}"))?;
        Ok(line)
    }

    /// A thread that broke off leaves nothing half done here.
    pub fn look(&self) -> MutexGuard<'_, Ahead> {
        self.ahead.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn run(&self, open: Open) {
        // The film is gone before anybody hears that it is over, so its file is free then.
        let done = catch_unwind(AssertUnwindSafe(|| self.read_all(open)));
        let mut ahead = self.look();
        if done.is_err() {
            let broke = || "what reads the film broke off".to_owned();
            ahead.fault.get_or_insert_with(broke);
        }
        ahead.stage = Stage::Over;
        self.rests.notify_all();
    }

    fn read_all(&self, open: Open) {
        let film = open().and_then(|film| {
            let info = film.info();
            check(&info)?;
            Ok((film, info))
        });
        let (mut film, info) = match film {
            Ok(film) => film,
            Err(reason) => {
                self.look().fault = Some(reason);
                return;
            }
        };
        self.look().info = Some(info);
        let mut faults = 0;
        while let Some(now) = self.wait() {
            let done = match film.next(now) {
                Ok(None) => return,
                Ok(Some(piece)) => self.look().put(piece),
                Err(reason) => Err(reason),
            };
            if let Err(reason) = done {
                self.look().fault.get_or_insert(reason);
                faults += 1;
                if faults > MOST_FAULTS {
                    return;
                }
            }
        }
    }

    /// Waits until more has to be read, and says how far the film was shown. There is nothing when nobody wants more.
    fn wait(&self) -> Option<Duration> {
        let mut ahead = self.look();
        while !ahead.stops && !ahead.is_hungry() {
            ahead.stage = Stage::Waits;
            self.rests.notify_all();
            let woken = self.taken.wait(ahead);
            ahead = woken.unwrap_or_else(PoisonError::into_inner);
        }
        ahead.stage = Stage::Reads;
        (!ahead.stops).then_some(ahead.now)
    }

    /// Says how far the film was shown, after what was seen was taken out.
    pub fn shown(&self, mut ahead: MutexGuard<'_, Ahead>, now: Duration) {
        ahead.now = now;
        drop(ahead);
        self.taken.notify_all();
    }

    /// Nobody hears the sound from now on.
    pub fn is_deaf(&self) {
        let mut ahead = self.look();
        ahead.is_deaf = true;
        ahead.sound = VecDeque::new();
        drop(ahead);
        self.taken.notify_all();
    }

    /// Nobody wants more of the film. Its thread ends as soon as it is through with the piece that it reads, and the file and
    /// everything that was read are free then.
    pub fn stop(&self) {
        let mut ahead = self.look();
        ahead.stops = true;
        ahead.frames.clear();
        ahead.sound = VecDeque::new();
        drop(ahead);
        self.taken.notify_all();
    }

    /// Waits until as much was read ahead as there is room for.
    #[cfg(test)]
    pub fn settle(&self) {
        let mut ahead = self.look();
        while !ahead.is_over() && (ahead.is_hungry() || ahead.stage != Stage::Waits) {
            ahead = self.rests.wait(ahead).unwrap();
        }
    }
}

/// The sound of a film, for what plays it.
pub struct FilmSound {
    pub line: Arc<Line>,
    pub rate: u32,
}

impl LiveSound for FilmSound {
    fn rate(&self) -> u32 {
        self.rate
    }

    fn next(&self, out: &mut Vec<[f32; 2]>) -> Live {
        let mut ahead = self.line.look();
        if ahead.stops || ahead.is_deaf {
            return Live::Over;
        }
        if ahead.sound.is_empty() {
            if ahead.is_over() {
                return Live::Over;
            }
            ahead.go_on_silently(self.rate);
            if ahead.sound.is_empty() {
                return Live::Later;
            }
        }
        let count = ahead.sound.len().min(SAMPLES);
        out.extend(ahead.sound.drain(..count));
        drop(ahead);
        self.line.taken.notify_all();
        Live::Samples
    }
}
