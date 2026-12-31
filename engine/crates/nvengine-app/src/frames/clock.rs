// SPDX-License-Identifier: GPL-3.0-only

//! The clock that both worlds of the engine write to, and the frames that come out of it.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::kernel;
use super::looks::Waited;

/// Of so many frames nothing is thrown away before somebody takes them.
const KEPT: usize = 60_000;
/// After so many frames a frame is whole, whatever is still missing in it.
const WHOLE_AFTER: u64 = 6;

/// Which thread of a frame something belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Of {
    /// The game: input, ticks, everything that is worked out for the picture.
    Main,
    /// What makes work for the graphics card of it.
    Render,
}

macro_rules! parts {
    ($($name:ident, $of:ident, $says:literal;)*) => {
        /// What a frame consists of, in the order of its time.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(u8)]
        pub enum Part { $(#[doc = $says] $name,)* }

        impl Part {
            /// All of them, in their order.
            pub const ALL: [Self; [$(Self::$name),*].len()] = [$(Self::$name),*];

            /// In a few words, for a table.
            #[must_use]
            pub const fn says(self) -> &'static str {
                match self { $(Self::$name => $says,)* }
            }

            /// In which of the two worlds it is.
            #[must_use]
            pub const fn of(self) -> Of {
                match self { $(Self::$name => Of::$of,)* }
            }
        }
    };
}

parts! {
    Early, Main, "before the update";
    Input, Main, "input";
    Ticks, Main, "ticks of the game";
    Mirror, Main, "following the game";
    Present, Main, "picture, sound, menus";
    Late, Main, "after the update";
    Waits, Main, "waiting for the render world";
    Extract, Main, "copying to the render world";
    Beside, Main, "while the render world draws";
    Idle, Render, "waiting for the main world";
    Prepare, Render, "preparing";
    Record, Render, "recording";
    Submit, Render, "submitting";
    Finish, Render, "after submitting";
    Card, Render, "waiting for the card";
}

/// How many parts there are.
const PARTS: usize = Part::ALL.len();

/// What can happen in a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Happens {
    /// The game made a tick.
    Tick,
    /// A cell came near, or is not near any more.
    Cell,
    /// A menu opened or closed.
    Menu,
    /// A texture is there for the card.
    Texture,
    /// A mesh is.
    Mesh,
    /// So many KiB of textures.
    TextureSize,
    /// The render world asked for a new pipeline.
    Pipeline,
    /// The player sees the loading screen and nothing of the place.
    Hidden,
}

impl Happens {
    /// All of them.
    pub const ALL: [Self; 8] = [
        Self::Tick,
        Self::Cell,
        Self::Menu,
        Self::Texture,
        Self::Mesh,
        Self::TextureSize,
        Self::Pipeline,
        Self::Hidden,
    ];

    /// The word behind its count.
    #[must_use]
    pub const fn says(self) -> &'static str {
        match self {
            Self::Tick => "ticks",
            Self::Cell => "cells",
            Self::Menu => "menus",
            Self::Texture => "textures",
            Self::Mesh => "meshes",
            Self::TextureSize => "KiB of textures",
            Self::Pipeline => "pipelines",
            Self::Hidden => "behind the loading screen",
        }
    }

    /// Whether it can explain a frame that comes after it. A tick is in every eighth frame.
    #[must_use]
    pub const fn is_told(self) -> bool {
        !matches!(self, Self::Tick)
    }
}

/// How many things can happen.
const HAPPENS: usize = Happens::ALL.len();

/// One frame, as it was played. All times are in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Frame {
    /// Its number, from 1.
    pub number: u64,
    /// When it began, since the program did.
    pub begins: f64,
    /// How long it was until the next one began.
    pub took: f64,
    /// What each part took, in the order of [`Part::ALL`].
    parts: [f32; PARTS],
    /// How often each thing happened, in the order of [`Happens::ALL`].
    happened: [u32; HAPPENS],
    /// How long the card worked on it. Nothing when the driver cannot say it, or has not said it yet.
    pub card: Option<f64>,
    /// When the card was ready with it, by the clock of the card.
    pub card_ends: Option<f64>,
    /// How long its threads waited for a processor. Nothing until a [`Watch`](super::Watch) has seen it, or when the system does
    /// not say it.
    pub waited: Option<Waited>,
}

impl Frame {
    /// What a part took.
    #[must_use]
    pub fn part(&self, part: Part) -> f64 {
        self.parts[part as usize].into()
    }

    /// A frame of which no part is known.
    #[must_use]
    pub fn new(number: u64, begins: f64, took: f64) -> Self {
        Self {
            number,
            begins,
            took,
            ..Self::default()
        }
    }

    /// Says what a part took.
    pub(super) fn set(&mut self, part: Part, took: f64) {
        #[expect(clippy::cast_possible_truncation, reason = "a time in a table")]
        let took = took as f32;
        self.parts[part as usize] = took;
    }

    /// How often something happened in it.
    #[must_use]
    pub const fn happened(&self, what: Happens) -> u32 {
        self.happened[what as usize]
    }

    /// It happened so many times more.
    #[cfg(test)]
    pub(super) fn adds(&mut self, what: Happens, count: u32) {
        let happened = &mut self.happened[what as usize];
        *happened = happened.saturating_add(count);
    }

    /// How long the main world worked: not waiting, and not while the render world drew in the same thread.
    #[must_use]
    pub fn main(&self) -> f64 {
        self.sum(Of::Main, &[Part::Waits, Part::Beside])
    }

    /// How long the render world worked, without waiting for the main world or for the card.
    #[must_use]
    pub fn render(&self) -> f64 {
        self.sum(Of::Render, &[Part::Idle, Part::Card])
    }

    fn sum(&self, of: Of, without: &[Part]) -> f64 {
        let parts = Part::ALL.into_iter();
        let parts = parts.filter(|part| part.of() == of && !without.contains(part));
        parts.map(|part| self.part(part)).sum()
    }
}

/// Where a thread is.
#[derive(Debug)]
struct Track {
    /// The part in the highest byte, and since when in the rest, in billionths of a second.
    now: AtomicU64,
    took: [AtomicU64; PARTS],
    happened: [AtomicU32; HAPPENS],
    /// The number of its thread, by which the system knows it. 0 when that is not known.
    thread: AtomicU64,
}

const SINCE: u64 = (1 << 56) - 1;

impl Track {
    fn new(part: Part) -> Self {
        Self {
            now: AtomicU64::new((part as u64) << 56),
            took: [const { AtomicU64::new(0) }; PARTS],
            happened: [const { AtomicU32::new(0) }; HAPPENS],
            thread: AtomicU64::new(0),
        }
    }

    /// The part in which it is, and since when.
    fn is_in(&self) -> (Part, u64) {
        let now = self.now.load(Ordering::Relaxed);
        let part = usize::try_from(now >> 56).unwrap_or(0);
        (Part::ALL[part], now & SINCE)
    }

    /// This thread is the one of this world.
    fn is_here(&self) {
        if self.thread.load(Ordering::Relaxed) == 0 {
            let number = kernel::own_number().unwrap_or(0);
            self.thread.store(number, Ordering::Relaxed);
        }
    }

    fn goes_on(&self, part: Part, now: u64) {
        let before = self.now.swap((part as u64) << 56 | now, Ordering::Relaxed);
        let took = now.saturating_sub(before & SINCE);
        let part = usize::try_from(before >> 56).unwrap_or(0);
        self.took[part].fetch_add(took, Ordering::Relaxed);
    }

    /// What the parts of this world took since the last time, and what happened in them.
    fn takes(&self, into: &mut Frame) {
        for (took, into) in self.took.iter().zip(&mut into.parts) {
            let took = took.swap(0, Ordering::Relaxed);
            if took > 0 {
                *into += milliseconds_32(took);
            }
        }
        for (happened, into) in self.happened.iter().zip(&mut into.happened) {
            *into += happened.swap(0, Ordering::Relaxed);
        }
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a program runs for some days, which are 53 bits of billionths"
)]
pub(super) fn milliseconds(nanos: u64) -> f64 {
    nanos as f64 / 1e6
}

#[expect(clippy::cast_possible_truncation, reason = "a time in a table")]
fn milliseconds_32(nanos: u64) -> f32 {
    milliseconds(nanos) as f32
}

/// The frames that are not taken yet, the oldest first and without a gap.
#[derive(Debug, Default)]
struct Book(VecDeque<Frame>);

impl Book {
    /// The frame with this number. There is none when it is over for long.
    fn at(&mut self, number: u64) -> Option<&mut Frame> {
        let next = |last: &Frame| last.number + 1;
        let mut new = self.0.back().map_or(number, next);
        while new <= number {
            self.0.push_back(Frame {
                number: new,
                ..Frame::default()
            });
            new += 1;
        }
        while self.0.len() > KEPT {
            self.0.pop_front();
        }
        let first = self.0.front()?.number;
        let place = usize::try_from(number.checked_sub(first)?).ok()?;
        self.0.get_mut(place)
    }
}

/// The clock of the frames. See the [module](super).
#[derive(Debug)]
pub struct Clock {
    zero: Instant,
    main: Track,
    render: Track,
    /// The number of the frame of the main world and when it began, and the number of the one that the render world draws.
    frame: AtomicU64,
    began: AtomicU64,
    drawn: AtomicU64,
    book: Mutex<Book>,
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock {
    /// A clock that begins now.
    #[must_use]
    pub fn new() -> Self {
        Self {
            zero: Instant::now(),
            main: Track::new(Part::Early),
            render: Track::new(Part::Idle),
            frame: AtomicU64::new(0),
            began: AtomicU64::new(0),
            drawn: AtomicU64::new(0),
            book: Mutex::default(),
        }
    }

    fn now(&self) -> u64 {
        u64::try_from(self.zero.elapsed().as_nanos()).unwrap_or(SINCE) & SINCE
    }

    fn write(&self, number: u64, what: impl FnOnce(&mut Frame)) {
        let mut book = self.book.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(frame) = book.at(number) {
            what(frame);
        }
    }

    const fn track(&self, of: Of) -> &Track {
        match of {
            Of::Main => &self.main,
            Of::Render => &self.render,
        }
    }

    /// The thread of this part goes on to it from the one in which it was.
    pub fn goes_on(&self, part: Part) {
        self.track(part.of()).goes_on(part, self.now());
    }

    /// Something happened in the frame that this world works on.
    pub fn happens(&self, of: Of, what: Happens, count: u32) {
        if count > 0 {
            self.track(of).happened[what as usize].fetch_add(count, Ordering::Relaxed);
        }
    }

    /// The part in which a world is, and since when.
    #[must_use]
    pub fn is_in(&self, of: Of) -> (Part, Duration) {
        let (part, since) = self.track(of).is_in();
        (part, Duration::from_nanos(self.now().saturating_sub(since)))
    }

    /// The number of the thread of a world, by which the system knows it.
    #[must_use]
    pub fn thread(&self, of: Of) -> Option<u64> {
        let number = self.track(of).thread.load(Ordering::Relaxed);
        Some(number).filter(|number| *number > 0)
    }

    /// The time since the clock began, in milliseconds, as [`Frame::begins`] has it.
    #[must_use]
    pub fn milliseconds(&self) -> f64 {
        milliseconds(self.now())
    }

    /// The main world begins a frame, and the one before it is over.
    pub fn begins(&self) {
        self.main.is_here();
        let now = self.now();
        self.main.goes_on(Part::Early, now);
        let began = self.began.swap(now, Ordering::Relaxed);
        let number = self.frame.fetch_add(1, Ordering::Release);
        self.write(number, |frame| {
            frame.begins = milliseconds(began);
            frame.took = milliseconds(now.saturating_sub(began));
            self.main.takes(frame);
        });
    }

    /// The render world has everything of this frame, and the main world goes on.
    pub fn hands_over(&self) {
        let number = self.frame.load(Ordering::Relaxed);
        self.drawn.store(number, Ordering::Relaxed);
        self.goes_on(Part::Beside);
    }

    /// The render world begins with its frame.
    pub fn picture_begins(&self) {
        self.render.is_here();
        self.goes_on(Part::Prepare);
    }

    /// The render world has done all for its frame.
    pub fn picture_ends(&self) {
        self.goes_on(Part::Idle);
        self.write(self.draws(), |frame| self.render.takes(frame));
    }

    /// The number of the frame that the render world draws.
    #[must_use]
    pub fn draws(&self) -> u64 {
        self.drawn.load(Ordering::Relaxed)
    }

    /// The card worked on a frame from then to then, by its own clock.
    pub fn card(&self, number: u64, [begins, ends]: [f64; 2]) {
        self.write(number, |frame| {
            frame.card = Some(ends - begins);
            frame.card_ends = Some(ends);
        });
    }

    /// The number of the frame that the main world is in.
    #[must_use]
    pub fn number(&self) -> u64 {
        self.frame.load(Ordering::Relaxed)
    }

    /// The number of the frame that the main world is in, and how long it goes on.
    #[must_use]
    pub fn goes(&self) -> (u64, Duration) {
        // In this order: when the frame ends between the two, the old one seems short, and not the new one long.
        let number = self.frame.load(Ordering::Acquire);
        let began = self.began.load(Ordering::Relaxed);
        let took = self.now().saturating_sub(began);
        (number, Duration::from_nanos(took))
    }

    /// All frames that are whole and that nobody has taken, the oldest first.
    #[must_use]
    pub fn takes(&self) -> Vec<Frame> {
        let whole = self.number().saturating_sub(WHOLE_AFTER);
        let mut book = self.book.lock().unwrap_or_else(PoisonError::into_inner);
        let count = book.0.partition_point(|frame| frame.number <= whole);
        book.0.drain(..count).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_is_whole_when_both_worlds_and_the_card_have_written_to_it() {
        let clock = Clock::new();
        for number in 1..=20 {
            clock.begins();
            assert_eq!(clock.number(), number);
            clock.goes_on(Part::Ticks);
            std::thread::sleep(std::time::Duration::from_micros(200));
            clock.goes_on(Part::Extract);
            clock.hands_over();
            clock.picture_begins();
            clock.happens(Of::Render, Happens::Pipeline, 2);
            std::thread::sleep(std::time::Duration::from_micros(100));
            clock.picture_ends();
            if number > 2 {
                clock.card(number - 2, [1.0, 3.5]);
            }
        }
        let frames = clock.takes();
        // The time before the first frame is a frame too, with the number 0.
        let numbers: Vec<_> = frames.iter().map(|frame| frame.number).collect();
        assert_eq!(numbers, (0..=14).collect::<Vec<_>>());
        for frame in &frames[1..] {
            assert!(frame.part(Part::Ticks) >= 0.2, "{frame:?}");
            assert!(frame.part(Part::Prepare) >= 0.1, "{frame:?}");
            assert_eq!(frame.happened(Happens::Pipeline), 2);
            assert!(
                frame.main() >= 0.2 && frame.main() < frame.took,
                "{frame:?}"
            );
            assert!(frame.render() >= 0.1, "{frame:?}");
            let parts = Part::ALL.into_iter().filter(|part| part.of() == Of::Main);
            let sum: f64 = parts.map(|part| frame.part(part)).sum();
            assert!((sum - frame.took).abs() < 0.001, "{sum} {frame:?}");
            assert_eq!(frame.card, Some(2.5));
        }
        assert_eq!(clock.takes(), []);
    }
}
