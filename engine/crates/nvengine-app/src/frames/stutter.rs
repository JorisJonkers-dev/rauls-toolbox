// SPDX-License-Identifier: GPL-3.0-only

//! Which frame was a stutter, and why.
//!
//! A frame is judged by what is usual at that moment: what its parts took above the usual is what made it late. So a game that is
//! slow all the time does not stutter, and a tick that comes in every eighth frame does when it is long.

use std::collections::VecDeque;
use std::fmt;

use super::clock::{Frame, Happens, Of, Part};
use super::kernel::Counters;

/// How many frames say what is usual.
const USUAL: usize = 128;
/// After how many frames that is looked up again.
const LOOKS: usize = 32;
/// A stutter takes so many times as long as usual, and at least so many milliseconds more: at 500 frames in a second that is
/// one picture that is missing.
const TIMES: f64 = 2.0;
const MORE: f64 = 2.0;
/// A cause has at least this share of what is above the usual.
const SHARE: f64 = 1.0 / 3.0;
/// Whoever reads so many bytes from files in a frame waits for them. Less than that is a message to a window.
const READS: u64 = 4096;
/// How far back something still belongs to a stutter, in milliseconds.
const BACK: f64 = 500.0;
/// So many things that happened before it are in the line.
const NOTES: usize = 6;

/// Why a frame was late.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cause {
    /// The game made its ticks.
    Ticks,
    /// The main thread read files.
    Files,
    /// What came from the disk was put into the world.
    Loading,
    /// The main world did something else.
    Game,
    /// The render world made a pipeline.
    Pipelines,
    /// The render world gave the card textures and meshes.
    Uploads,
    /// The render world did something else.
    Drawing,
    /// The card was too slow, and somebody waited for it.
    Card,
    /// The system gave the processor to somebody else.
    Taken,
    /// Nothing of it holds a third.
    Unknown,
}

impl Cause {
    /// All of them.
    pub const ALL: [Self; 10] = [
        Self::Ticks,
        Self::Files,
        Self::Loading,
        Self::Game,
        Self::Pipelines,
        Self::Uploads,
        Self::Drawing,
        Self::Card,
        Self::Taken,
        Self::Unknown,
    ];

    /// In a word or two.
    #[must_use]
    pub const fn says(self) -> &'static str {
        match self {
            Self::Ticks => "ticks",
            Self::Files => "reading files",
            Self::Loading => "loading",
            Self::Game => "the main world",
            Self::Pipelines => "making pipelines",
            Self::Uploads => "uploading",
            Self::Drawing => "the render world",
            Self::Card => "the card",
            Self::Taken => "other programs",
            Self::Unknown => "unknown",
        }
    }
}

/// A frame that was late.
#[derive(Debug, Clone, PartialEq)]
pub struct Stutter {
    /// The frame.
    pub frame: Frame,
    /// The frame whose picture the render world made meanwhile: the one before when it has a thread of its own, or the same one.
    pub drawn: Frame,
    /// What a frame took at that time.
    pub usual: f64,
    /// Why it was late.
    pub cause: Cause,
    /// What is above the usual, and of it what each cause has, the greatest first. All in milliseconds.
    pub above: f64,
    /// See [`Stutter::above`].
    pub shares: Vec<(Cause, f64)>,
    /// How much the main thread read from files.
    pub read: u64,
    /// What happened before it, the newest first, each with its age in milliseconds.
    pub before: Vec<(f64, Happens, u32)>,
    /// What the frames before it took, the newest last.
    pub last: Vec<f64>,
}

impl Stutter {
    /// What a part took while the frame went on. Those of the render world are parts of the frame that it drew then.
    #[must_use]
    pub fn part(&self, part: Part) -> f64 {
        match part.of() {
            Of::Main => self.frame.part(part),
            Of::Render => self.drawn.part(part),
        }
    }
}

/// What is usual, and the frames that say it.
#[derive(Debug, Default)]
pub struct Judge {
    frames: VecDeque<Frame>,
    usual: Option<Frame>,
    seen: usize,
}

/// The part of `now` that is above the usual one.
fn above(now: f64, usual: f64) -> f64 {
    (now - usual).max(0.0)
}

impl Judge {
    /// Forgets what was usual, because somebody is elsewhere now.
    pub fn forgets(&mut self) {
        *self = Self::default();
    }

    /// Looks at a frame. The numbers of the two threads are what they got while it went on.
    pub fn looks(&mut self, frame: Frame, [main, render]: [Counters; 2]) -> Option<Stutter> {
        let is_known = self.frames.len() >= LOOKS;
        if self.usual.is_none() || self.seen.is_multiple_of(LOOKS) {
            self.usual = is_known.then(|| self.middle());
        }
        self.seen += 1;
        let stutter = self.usual.as_ref().and_then(|usual| {
            let is_late = frame.took > usual.took * TIMES && frame.took > usual.took + MORE;
            is_late.then(|| self.why(frame, usual, main, render))
        });
        self.frames.push_back(frame);
        if self.frames.len() > USUAL {
            self.frames.pop_front();
        }
        stutter
    }

    /// The frame in the middle, part by part.
    fn middle(&self) -> Frame {
        let middle = |of: &dyn Fn(&Frame) -> f64| {
            let mut all: Vec<_> = self.frames.iter().map(of).collect();
            let place = all.len() / 2;
            *all.select_nth_unstable_by(place, f64::total_cmp).1
        };
        let mut usual = Frame::new(0, 0.0, middle(&|frame| frame.took));
        for part in Part::ALL {
            usual.set(part, middle(&|frame| frame.part(part)));
        }
        usual
    }

    fn why(&self, frame: Frame, usual: &Frame, main: Counters, render: Counters) -> Stutter {
        // With a thread of its own the render world draws the frame before this one meanwhile.
        let drawn = if frame.part(Part::Waits) > frame.part(Part::Beside) {
            self.frames.back().copied().unwrap_or(frame)
        } else {
            frame
        };
        let part = |part: Part| above(frame.part(part), usual.part(part));
        let parts = |parts: &[Part]| parts.iter().map(|one| part(*one)).sum::<f64>();
        let of_picture = |part: Part| above(drawn.part(part), usual.part(part));
        let of_pictures = |parts: &[Part]| parts.iter().map(|one| of_picture(*one)).sum::<f64>();
        let happened = |what: Happens| frame.happened(what) > 0 || drawn.happened(what) > 0;

        let late = above(frame.took, usual.took);
        // The main world only loses what it waited for the render world, however long that took.
        let waited = parts(&[Part::Waits, Part::Beside]);
        let of_render = |time: f64| time.min(waited);
        let ticks = part(Part::Ticks);
        let rest = parts(&[
            Part::Early,
            Part::Input,
            Part::Mirror,
            Part::Present,
            Part::Late,
            Part::Extract,
        ]);
        let makes = of_render(of_pictures(&[
            Part::Prepare,
            Part::Record,
            Part::Submit,
            Part::Finish,
        ]));
        let taken = milliseconds(main.waited)
            + if waited > late * SHARE {
                milliseconds(render.waited)
            } else {
                0.0
            };
        let is_loading = happened(Happens::Texture) || happened(Happens::Mesh);

        let mut shares = Vec::new();
        let mut add = |cause: Cause, time: f64| {
            if time > 0.0 {
                shares.push((cause, time));
            }
        };
        add(Cause::Taken, taken.min(late));
        add(Cause::Card, of_render(of_picture(Part::Card)));
        if main.read >= READS {
            add(Cause::Files, ticks + rest);
        } else {
            add(Cause::Ticks, ticks);
            add(
                if is_loading {
                    Cause::Loading
                } else {
                    Cause::Game
                },
                rest,
            );
        }
        let of_drawing = if happened(Happens::Pipeline) {
            Cause::Pipelines
        } else if is_loading {
            Cause::Uploads
        } else {
            Cause::Drawing
        };
        add(of_drawing, makes);
        shares.sort_by(|one, other| other.1.total_cmp(&one.1));
        // Who had no processor was late with everything that it did then.
        let cause = if taken >= late * SHARE {
            Cause::Taken
        } else {
            let first = shares.first();
            let first = first.filter(|(_, time)| *time >= late * SHARE);
            first.map_or(Cause::Unknown, |(cause, _)| *cause)
        };
        Stutter {
            frame,
            drawn,
            usual: usual.took,
            cause,
            above: late,
            shares,
            read: main.read,
            before: self.before(&frame),
            last: self
                .frames
                .iter()
                .rev()
                .take(5)
                .rev()
                .map(|frame| frame.took)
                .collect(),
        }
    }

    /// What happened in the frame and shortly before it.
    fn before(&self, frame: &Frame) -> Vec<(f64, Happens, u32)> {
        let frames = std::iter::once(frame).chain(self.frames.iter().rev());
        let near = frames.take_while(|one| frame.begins - one.begins <= BACK);
        let notes = near.flat_map(|one| {
            let age = frame.begins - one.begins;
            let all = Happens::ALL.into_iter().filter(|what| what.is_told());
            all.map(move |what| (age, what, one.happened(what)))
        });
        notes
            .filter(|(_, _, count)| *count > 0)
            .take(NOTES)
            .collect()
    }
}

#[expect(clippy::cast_precision_loss, reason = "a time in a line")]
fn milliseconds(nanos: u64) -> f64 {
    nanos as f64 / 1e6
}

/// One line.
impl fmt::Display for Stutter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { frame, usual, .. } = self;
        write!(
            f,
            "frame {} took {:.1} ms instead of {usual:.1}: {}",
            frame.number,
            frame.took,
            self.cause.says()
        )?;
        let shares = self.shares.iter().filter(|(_, time)| *time >= 0.1);
        let shares: Vec<_> = shares
            .map(|(cause, time)| format!("{} {time:.1}", cause.says()))
            .collect();
        write!(f, " ({})", shares.join(", "))?;
        if self.read >= READS {
            write!(f, ", {} KiB read", self.read / 1024)?;
        }
        let before = self.before.iter().map(|(age, what, count)| {
            if *age > 0.0 {
                format!("{count} {} {age:.0} ms before", what.says())
            } else {
                format!("{count} {}", what.says())
            }
        });
        let before: Vec<_> = before.collect();
        if !before.is_empty() {
            write!(f, "; {}", before.join(", "))?;
        }
        let last: Vec<_> = self.last.iter().map(|took| format!("{took:.1}")).collect();
        write!(f, "; before it {}", last.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame with these parts, one thread for both worlds.
    fn frame(number: u64, parts: &[(Part, f64)]) -> Frame {
        #[expect(clippy::cast_precision_loss, reason = "a few hundred frames")]
        let begins = number as f64 * 2.0;
        let mut frame = Frame::new(number, begins, 0.0);
        let usual = [(Part::Late, 0.5), (Part::Beside, 1.0), (Part::Prepare, 0.9)];
        for (part, took) in usual.iter().chain(parts) {
            frame.set(*part, *took);
        }
        frame.took = [
            Part::Ticks,
            Part::Mirror,
            Part::Present,
            Part::Late,
            Part::Beside,
        ]
        .map(|part| frame.part(part))
        .iter()
        .sum();
        frame
    }

    /// What is said of a frame with these parts after a hundred usual ones.
    fn says(parts: &[(Part, f64)], happened: &[(Happens, u32)], main: Counters) -> Option<Stutter> {
        let mut judge = Judge::default();
        for number in 0..100 {
            let usual = frame(number, &[]);
            assert_eq!(judge.looks(usual, [Counters::default(); 2]), None);
        }
        let mut late = frame(100, parts);
        for (what, count) in happened {
            late.adds(*what, *count);
        }
        judge.looks(late, [main, Counters::default()])
    }

    #[test]
    fn each_cause_is_found_by_the_part_that_is_above_the_usual() {
        let none = Counters::default();
        let cause = |parts: &[_], happened: &[_], main| says(parts, happened, main).unwrap().cause;
        assert_eq!(
            cause(&[(Part::Ticks, 6.0)], &[(Happens::Tick, 1)], none),
            Cause::Ticks
        );
        let reads = Counters { read: 9000, ..none };
        assert_eq!(cause(&[(Part::Ticks, 6.0)], &[], reads), Cause::Files);
        let taken = Counters {
            waited: 5_000_000,
            ..none
        };
        assert_eq!(cause(&[(Part::Ticks, 6.0)], &[], taken), Cause::Taken);
        assert_eq!(
            cause(&[(Part::Mirror, 6.0)], &[(Happens::Mesh, 3)], none),
            Cause::Loading
        );
        assert_eq!(cause(&[(Part::Present, 6.0)], &[], none), Cause::Game);
        let draws = [(Part::Beside, 9.0), (Part::Prepare, 8.9)];
        assert_eq!(cause(&draws, &[], none), Cause::Drawing);
        assert_eq!(
            cause(&draws, &[(Happens::Texture, 2)], none),
            Cause::Uploads
        );
        assert_eq!(
            cause(&draws, &[(Happens::Pipeline, 1)], none),
            Cause::Pipelines
        );
        let card = [(Part::Beside, 9.0), (Part::Card, 8.0)];
        assert_eq!(cause(&card, &[], none), Cause::Card);
        assert_eq!(cause(&[(Part::Beside, 9.0)], &[], none), Cause::Unknown);
        // A little late is no stutter.
        assert_eq!(says(&[(Part::Ticks, 1.6)], &[], none), None);
    }

    #[test]
    fn a_line_has_the_cause_and_what_happened_before() {
        let mut judge = Judge::default();
        for number in 0..100 {
            let mut usual = frame(number, &[]);
            if number == 98 {
                usual.adds(Happens::Cell, 5);
            }
            judge.looks(usual, [Counters::default(); 2]);
        }
        let late = frame(100, &[(Part::Ticks, 38.5)]);
        let main = Counters {
            read: 2048 * 1024,
            ..Counters::default()
        };
        let line = judge.looks(late, [main, Counters::default()]).unwrap();
        assert_eq!(
            line.to_string(),
            "frame 100 took 40.0 ms instead of 1.5: reading files (reading files 38.5), 2048 KiB read; 5 cells 4 ms before; before it 1.5 1.5 1.5 1.5 1.5"
        );
    }

    #[test]
    fn with_a_thread_of_its_own_the_render_world_draws_the_frame_before() {
        let mut judge = Judge::default();
        let usual = |number| {
            let parts = [(Part::Beside, 0.0), (Part::Waits, 1.0)];
            let mut frame = frame(number, &parts);
            frame.took = 1.5;
            frame
        };
        for number in 0..100 {
            judge.looks(usual(number), [Counters::default(); 2]);
        }
        let mut drawn = usual(100);
        drawn.set(Part::Record, 7.0);
        drawn.adds(Happens::Pipeline, 1);
        assert_eq!(judge.looks(drawn, [Counters::default(); 2]), None);
        let mut waits = usual(101);
        waits.set(Part::Waits, 8.0);
        waits.took = 8.5;
        let stutter = judge.looks(waits, [Counters::default(); 2]).unwrap();
        assert_eq!(stutter.cause, Cause::Pipelines);
        // Whoever looks where the time went finds it, although it is a part of another frame.
        assert!((stutter.part(Part::Record) - 7.0).abs() < 1e-6);
        assert!((stutter.part(Part::Waits) - 8.0).abs() < 1e-6);
    }
}
