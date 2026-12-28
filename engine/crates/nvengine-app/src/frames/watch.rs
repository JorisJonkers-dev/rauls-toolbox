// SPDX-License-Identifier: GPL-3.0-only

//! The thread that watches the frames. It judges each one after it is over, so that the threads that draw need not, and it sees
//! when one does not end.

use std::collections::VecDeque;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::clock::{Clock, Frame, Of};
use super::kernel::{Counters, Thread, memory};
use super::stop::{Stop, Stops, everybody};
use super::stutter::{Judge, Stutter};

/// How often it looks.
const LOOKS: Duration = Duration::from_millis(1);
/// So many looks are kept: a frame that took longer than that is one whose beginning nobody knows.
const KEPT: usize = 4096;
/// So many frames and stutters are kept until somebody takes them.
const FRAMES: usize = 100_000;
const STUTTERS: usize = 1_000;
/// So many stops are kept, the first ones.
const STOPS: usize = 100;
/// How long a frame may take before it hangs, unless somebody says another time.
const PATIENCE: Duration = Duration::from_secs(10);
/// When the watch itself did nothing for so long, the system had stopped the whole program, and no frame hangs because of that.
const STOPPED: Duration = Duration::from_secs(1);

/// What the two threads had at one moment.
#[derive(Debug, Clone, Copy)]
struct Look {
    /// In milliseconds since the clock began.
    at: f64,
    of: [Counters; 2],
}

/// A frame that does not end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hang {
    /// What the program was doing, as [`Watch::is_at`] was told.
    pub place: String,
    /// The number of the frame, and since when the thread is in the same part of it.
    pub frame: u64,
    /// See [`Hang::frame`].
    pub since: Duration,
    /// Where the two threads are: the part of the frame, and what the system says about them. After that what all threads do.
    pub threads: Vec<String>,
}

impl fmt::Display for Hang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: nothing for {:.1} s in the frame {}. {}",
            self.place,
            self.since.as_secs_f64(),
            self.frame,
            self.threads.join(". ")
        )
    }
}

/// What a program says about a moment.
type Asks = Box<dyn Fn() -> Vec<String> + Send>;

/// What it knows.
#[derive(Default)]
struct Known {
    place: String,
    patience: Option<Duration>,
    frames: VecDeque<Frame>,
    stutters: VecDeque<Stutter>,
    stops: Vec<Stop>,
    asks: Option<Asks>,
    memory: u64,
    /// Somebody is elsewhere since the last look, so nothing is usual yet.
    is_new: bool,
}

/// What somebody does with a stutter when it is found, and with a hang.
type Tells<T> = Box<dyn Fn(&T) + Send>;

/// Watches the frames of a [`Clock`] until it is dropped.
pub struct Watch {
    known: Arc<Mutex<Known>>,
    ends: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl fmt::Debug for Watch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Watch").finish_non_exhaustive()
    }
}

fn open<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Watch {
    /// Begins to watch. `late` gets each stutter some frames after it, and `hangs` each frame that does not end, once.
    ///
    /// # Panics
    ///
    /// When the system gives no thread.
    #[must_use]
    pub fn new(
        clock: Arc<Clock>,
        late: impl Fn(&Stutter) + Send + 'static,
        hangs: impl Fn(&Hang) + Send + 'static,
    ) -> Self {
        let known = Arc::<Mutex<Known>>::default();
        let ends = Arc::<AtomicBool>::default();
        let watches = Watches {
            clock,
            known: Arc::clone(&known),
            late: Box::new(late),
            hangs: Box::new(hangs),
            threads: [None, None],
            looks: VecDeque::new(),
            judge: Judge::default(),
            stops: Stops::default(),
            told: None,
            awake: Instant::now(),
        };
        let is_over = Arc::clone(&ends);
        let thread = std::thread::Builder::new().name("frame watch".to_owned());
        let thread = thread.spawn(move || watches.goes_on(&is_over));
        Self {
            known,
            ends,
            thread: Some(thread.expect("the system has a thread left")),
        }
    }

    /// Says what the program does from now on, and how long one frame of it may take.
    pub fn is_at(&self, place: &str, patience: Duration) {
        let mut known = open(&self.known);
        place.clone_into(&mut known.place);
        known.patience = Some(patience);
    }

    /// Each look at a frame that stands still also asks this, and [`StopLook::also`](super::StopLook::also) has the answers.
    pub fn asks(&self, asks: impl Fn() -> Vec<String> + Send + 'static) {
        open(&self.known).asks = Some(Box::new(asks));
    }

    /// What was usual before counts no more, because the frames are of another kind now.
    pub fn forgets(&self) {
        open(&self.known).is_new = true;
    }

    /// The frames that nobody has taken, the oldest first. The last ones are not whole yet.
    #[must_use]
    pub fn takes(&self) -> Vec<Frame> {
        open(&self.known).frames.drain(..).collect()
    }

    /// The stutters that nobody has taken.
    #[must_use]
    pub fn stutters(&self) -> Vec<Stutter> {
        open(&self.known).stutters.drain(..).collect()
    }

    /// The frames that took longer than a tenth of a second and that nobody has taken, with what every thread did meanwhile.
    #[must_use]
    pub fn stops(&self) -> Vec<Stop> {
        std::mem::take(&mut open(&self.known).stops)
    }

    /// The most memory that the program had, in bytes.
    #[must_use]
    pub fn memory(&self) -> u64 {
        open(&self.known).memory
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.ends.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            // A panic there has been said already.
            let _ = thread.join();
        }
    }
}

/// The thread itself.
struct Watches {
    clock: Arc<Clock>,
    known: Arc<Mutex<Known>>,
    late: Tells<Stutter>,
    hangs: Tells<Hang>,
    /// The threads of the two worlds, each with its number.
    threads: [Option<(u64, Thread)>; 2],
    looks: VecDeque<Look>,
    judge: Judge,
    stops: Stops,
    /// The frame whose hang was told.
    told: Option<u64>,
    /// Since when the system lets the program work.
    awake: Instant,
}

impl Watches {
    fn goes_on(mut self, is_over: &AtomicBool) {
        let mut memory_at = Instant::now();
        let mut looked = Instant::now();
        while !is_over.load(Ordering::Relaxed) {
            if looked.elapsed() > STOPPED {
                self.awake = Instant::now();
            }
            looked = Instant::now();
            self.looks();
            self.judges();
            self.stands();
            self.waits();
            if memory_at.elapsed() > Duration::from_millis(100) {
                memory_at = Instant::now();
                let now = memory();
                let mut known = open(&self.known);
                known.memory = known.memory.max(now);
            }
            std::thread::sleep(LOOKS);
        }
    }

    /// Notes what the two threads have now.
    fn looks(&mut self) {
        for (thread, of) in self.threads.iter_mut().zip([Of::Main, Of::Render]) {
            let number = self.clock.thread(of);
            if thread.as_ref().map(|(number, _)| *number) != number {
                *thread = number.map(|number| (number, Thread::of(number)));
            }
        }
        let of = [0, 1].map(|of| {
            let thread = self.threads[of].as_ref();
            thread.map_or(Counters::default(), |(_, thread)| thread.counters())
        });
        let at = self.clock.milliseconds();
        self.looks.push_back(Look { at, of });
        if self.looks.len() > KEPT {
            self.looks.pop_front();
        }
    }

    /// What a frame got: from the last look before it to the first one after it.
    fn during(&self, frame: &Frame) -> [Counters; 2] {
        let ends = frame.begins + frame.took;
        let first = self.looks.partition_point(|look| look.at <= frame.begins);
        let last = self.looks.partition_point(|look| look.at < ends);
        let first = self.looks.get(first.saturating_sub(1));
        let last = self.looks.get(last).or(self.looks.back());
        let (Some(first), Some(last)) = (first, last) else {
            return Default::default();
        };
        [0, 1].map(|of| last.of[of].since(&first.of[of]))
    }

    /// Looks at the frames that are whole.
    fn judges(&mut self) {
        let frames = self.clock.takes();
        if frames.is_empty() {
            return;
        }
        if std::mem::take(&mut open(&self.known).is_new) {
            self.judge.forgets();
        }
        let mut late = Vec::new();
        for frame in &frames {
            let counters = self.during(frame);
            late.extend(self.judge.looks(*frame, counters));
        }
        for stutter in &late {
            (self.late)(stutter);
        }
        let mut known = open(&self.known);
        known.frames.extend(frames);
        known.stutters.extend(late);
        let over = known.frames.len().saturating_sub(FRAMES);
        known.frames.drain(..over);
        let over = known.stutters.len().saturating_sub(STUTTERS);
        known.stutters.drain(..over);
    }

    /// Looks at all threads while a frame stands still.
    fn stands(&mut self) {
        let says = || {
            let known = open(&self.known);
            (
                known.place.clone(),
                known.asks.as_ref().map_or_else(Vec::new, |asks| asks()),
            )
        };
        if let Some(stop) = self.stops.looks(&self.clock, says) {
            let mut known = open(&self.known);
            if known.stops.len() < STOPS {
                known.stops.push(stop);
            }
        }
    }

    /// Sees whether the main world is in the same part of a frame for too long.
    fn waits(&mut self) {
        let (part, since) = self.clock.is_in(Of::Main);
        let since = since.min(self.awake.elapsed());
        let frame = self.clock.number();
        let known = open(&self.known);
        if since < known.patience.unwrap_or(PATIENCE) || self.told == Some(frame) {
            return;
        }
        let place = known.place.clone();
        drop(known);
        self.told = Some(frame);
        let threads = [Of::Main, Of::Render].into_iter().zip(&self.threads);
        let threads = threads.filter_map(|(of, thread)| {
            let (_, thread) = thread.as_ref()?;
            let world = match of {
                Of::Main => "main",
                Of::Render => "render",
            };
            let (is_in, _) = self.clock.is_in(of);
            Some(format!(
                "The {world} world is at \"{}\" and {}",
                is_in.says(),
                thread.does()
            ))
        });
        let everybody = everybody().into_iter();
        let everybody = everybody.map(|(does, names)| format!("{does}: {}", names.join(", ")));
        let threads: Vec<_> = threads.chain(everybody).collect();
        let hang = Hang {
            place,
            frame,
            since,
            threads: if threads.is_empty() {
                vec![format!("The main world is at \"{}\"", part.says())]
            } else {
                threads
            },
        };
        (self.hangs)(&hang);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use super::super::clock::Part;
    use super::super::stutter::Cause;
    use super::*;

    /// A frame of the clock, whose ticks do this.
    fn frame(clock: &Clock, ticks: impl FnOnce()) {
        clock.begins();
        clock.goes_on(Part::Ticks);
        ticks();
        clock.goes_on(Part::Late);
        std::thread::sleep(Duration::from_millis(1));
        clock.goes_on(Part::Extract);
        clock.hands_over();
        clock.picture_begins();
        clock.picture_ends();
    }

    #[test]
    fn a_tick_that_is_long_once_is_found() {
        let clock = Arc::new(Clock::new());
        let watch = Watch::new(Arc::clone(&clock), |_| (), |_| ());
        for _ in 0..80 {
            frame(&clock, || ());
        }
        let slow = Duration::from_millis(60);
        frame(&clock, || {
            let begins = Instant::now();
            while begins.elapsed() < slow {
                std::hint::spin_loop();
            }
        });
        for _ in 0..10 {
            frame(&clock, || ());
        }
        std::thread::sleep(Duration::from_millis(20));
        let stutters = watch.stutters();
        // Another program can make others late, and even this one.
        let found = stutters.iter().find(|stutter| stutter.frame.number == 81);
        let found = found.expect("the long tick is a stutter");
        assert!(
            matches!(found.cause, Cause::Ticks | Cause::Taken),
            "{found}"
        );
        assert!(found.above >= 40.0, "{found}");
        assert!(watch.takes().len() >= 80);
    }

    #[test]
    fn a_frame_that_stands_still_says_what_every_thread_did() {
        let clock = Arc::new(Clock::new());
        let watch = Watch::new(Arc::clone(&clock), |_| (), |_| ());
        watch.is_at("a walk to the south", PATIENCE);
        watch.asks(|| vec!["The world is in order".to_owned()]);
        for _ in 0..5 {
            frame(&clock, || ());
        }
        frame(&clock, || std::thread::sleep(Duration::from_millis(400)));
        for _ in 0..5 {
            frame(&clock, || ());
        }
        std::thread::sleep(Duration::from_millis(20));
        let stops = watch.stops();
        // Another program can make a frame long, too.
        let stop = stops.iter().find(|stop| stop.frame == 6);
        let stop = stop.expect("the long frame is one");
        assert_eq!(stop.place, "a walk to the south");
        assert!((2..=10).contains(&stop.looks.len()), "{stop}");
        assert!(stop.looks[0].after >= 100.0, "{stop}");
        assert_eq!(stop.looks[0].parts[0], "ticks of the game");
        assert_eq!(stop.looks[0].also, ["The world is in order"]);
        #[cfg(target_os = "linux")]
        assert!(stop.to_string().contains("frame watch"), "{stop}");
        assert!(stop.to_string().contains("the machine from"), "{stop}");
        assert_eq!(watch.stops(), []);
    }

    #[test]
    fn a_frame_that_does_not_end_is_told_once_with_its_place() {
        let clock = Arc::new(Clock::new());
        let (sends, hears) = channel();
        let tells = move |hang: &Hang| sends.send(hang.clone()).unwrap();
        let watch = Watch::new(Arc::clone(&clock), |_| (), tells);
        watch.is_at("a walk to the north", Duration::from_millis(150));
        for _ in 0..5 {
            frame(&clock, || ());
        }
        let begins = Instant::now();
        let mut hang = None;
        frame(&clock, || {
            hang = hears.recv_timeout(Duration::from_secs(4)).ok();
        });
        assert!(begins.elapsed() < Duration::from_secs(4));
        let hang = hang.expect("the hang is told while it goes on");
        assert_eq!(
            (hang.place.as_str(), hang.frame),
            ("a walk to the north", 6)
        );
        let text = hang.to_string();
        assert!(text.contains("\"ticks of the game\""), "{text}");
        for _ in 0..5 {
            frame(&clock, || ());
        }
        assert!(hears.try_recv().is_err());
    }
}
