// SPDX-License-Identifier: GPL-3.0-only

//! Names the systems that were slow in a stutter.
//!
//! Bevy says when a system begins and ends only in a program with the feature `systems`, and without it nothing is named here.
//! Listening makes every frame a little longer. So such a run is for finding what was late, and its times are compared with none.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::fmt::{Debug, Write as _};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use nvengine_app::frames::{Clock, Frame, own_time};
use tracing::Metadata;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id};

/// So long a system takes by itself, without those that ran in it, before anybody remembers it.
const LONG: Duration = Duration::from_millis(2);
/// So many of them are remembered.
const KEPT: usize = 10_000;
/// So many of them are named for a stutter, the longest first.
const NAMED: usize = 4;
/// After so long a thread looks again how much of the processor it had. A system that took less than twice as long has no number
/// for that, because what came before it is in the number too.
const LOOKS: Duration = Duration::from_millis(10);

/// The number of everything that runs systems and is none. It takes time from the system in which it runs, and has no name here.
/// Those of the systems come after it.
const RUNS: u64 = 1;

/// A system that was slow once.
#[derive(Debug, Clone, Copy)]
struct Long {
    what: usize,
    ended: Instant,
    /// How long it took by itself, and of that how long its thread had the processor at most.
    took: Duration,
    ran: Option<Duration>,
}

/// The numbers of what goes on in a thread now, the outer one first. The thread writes it, and whoever watches it reads it.
type Open = Mutex<Vec<u64>>;

/// The names of the systems, and what was slow.
#[derive(Debug, Default)]
pub struct Slow {
    /// The threads that ran a system, each with its name.
    threads: Mutex<Vec<(String, Weak<Open>)>>,
    names: Mutex<(Vec<String>, HashMap<String, usize>)>,
    all: Mutex<VecDeque<Long>>,
}

thread_local! {
    /// When each system began in which this thread is, and how long others took in it.
    static INSIDE: RefCell<Vec<(Instant, Duration)>> = const { RefCell::new(Vec::new()) };
    static OPEN: RefCell<Option<Arc<Open>>> = const { RefCell::new(None) };
    /// When this thread last looked how long it had the processor, and how long that was.
    static LOOKED: Cell<Option<(Instant, Duration)>> = const { Cell::new(None) };
}

fn open<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

fn milliseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

/// The name of a system in what Bevy says about it.
#[derive(Default)]
struct Name(String);

impl Visit for Name {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "name" {
            let text = format!("{value:?}");
            text.trim_matches('"').clone_into(&mut self.0);
        }
    }
}

/// How long this thread had the processor since it looked last, if that is known and it is time to look.
fn ran(now: Instant) -> Option<Duration> {
    let before = LOOKED.get();
    if before.is_some_and(|(at, _)| now - at < LOOKS) {
        return None;
    }
    let time = own_time()?;
    LOOKED.set(Some((now, time)));
    before.map(|(_, before)| time.saturating_sub(before))
}

impl Slow {
    /// Whether this is about a system, or about what runs some of them.
    pub fn hears(metadata: &Metadata<'_>) -> bool {
        let name = metadata.name();
        metadata.is_span()
            && (matches!(
                name,
                "system" | "system_commands" | "multithreaded executor"
            ) || name.starts_with("schedule"))
    }

    /// The number of a system. It has another one for what it asked for, which is done after it.
    pub fn knows(&self, span: &Attributes<'_>) -> Id {
        let commands = match span.metadata().name() {
            "system" => "",
            "system_commands" => " (its commands)",
            _ => return Id::from_u64(RUNS),
        };
        let mut name = Name::default();
        span.record(&mut name);
        let name = name.0 + commands;
        let (names, places) = &mut *open(&self.names);
        let place = *places.entry(name).or_insert_with_key(|name| {
            names.push(name.clone());
            names.len() - 1
        });
        Id::from_u64(place as u64 + RUNS + 1)
    }

    pub fn begins(&self, id: &Id) {
        INSIDE.with_borrow_mut(|inside| inside.push((Instant::now(), Duration::ZERO)));
        OPEN.with_borrow_mut(|here| {
            let here = here.get_or_insert_with(|| {
                let here = Arc::<Open>::default();
                let thread = std::thread::current();
                let name = thread.name().unwrap_or("a thread").to_owned();
                open(&self.threads).push((name, Arc::downgrade(&here)));
                here
            });
            open(here).push(id.into_u64());
        });
    }

    /// The systems in which each thread is now, the outer one first.
    pub fn now(&self) -> Vec<String> {
        let mut threads = open(&self.threads);
        threads.retain(|(_, inside)| inside.strong_count() > 0);
        let names = &open(&self.names).0;
        let name = |id: &u64| {
            let what = usize::try_from(id.checked_sub(RUNS + 1)?).ok()?;
            names.get(what).map(String::as_str)
        };
        let all = threads.iter().filter_map(|(thread, inside)| {
            let inside = inside.upgrade()?;
            let systems: Vec<_> = open(&inside).iter().filter_map(name).collect();
            (!systems.is_empty()).then(|| format!("{thread} is in {}", systems.join(", in it ")))
        });
        all.collect()
    }

    pub fn ends(&self, id: &Id) {
        let now = Instant::now();
        OPEN.with_borrow(|here| here.as_ref().and_then(|here| open(here).pop()));
        let own = INSIDE.with_borrow_mut(|inside| {
            let (began, others) = inside.pop()?;
            let took = now - began;
            if let Some((_, others)) = inside.last_mut() {
                *others += took;
            }
            Some(took.saturating_sub(others))
        });
        let ran = ran(now);
        let what = id.into_u64().checked_sub(RUNS + 1);
        let what = what.and_then(|what| usize::try_from(what).ok());
        let Some((what, took)) = what.zip(own.filter(|took| *took >= LONG)) else {
            return;
        };
        let ran = ran.filter(|_| took >= LOOKS * 2);
        let mut all = open(&self.all);
        all.push_back(Long {
            what,
            ended: now,
            took,
            ran: ran.map(|ran| ran.min(took)),
        });
        if all.len() > KEPT {
            all.pop_front();
        }
    }

    /// The systems of both worlds that were slow while this frame went on.
    pub fn during(&self, clock: &Clock, frame: &Frame) -> String {
        let (now, at) = (Instant::now(), clock.milliseconds());
        let is_in = |long: &&Long| {
            let ended = at - milliseconds(now - long.ended);
            ended >= frame.begins && ended - milliseconds(long.took) <= frame.begins + frame.took
        };
        let mut all: Vec<Long> = open(&self.all).iter().filter(is_in).copied().collect();
        all.sort_by_key(|long| std::cmp::Reverse(long.took));
        let names = &open(&self.names).0;
        let mut text = String::new();
        for long in all.iter().take(NAMED) {
            let before = if text.is_empty() { "" } else { ", " };
            let name = names.get(long.what).map_or("?", String::as_str);
            // Writing to a text never fails.
            let _ = write!(text, "{before}{name} {:.1}", milliseconds(long.took));
            if let Some(ran) = long.ran {
                let _ = write!(
                    text,
                    " (at most {:.1} with the processor)",
                    milliseconds(ran)
                );
            }
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use tracing::span::Record;
    use tracing::{Event, Subscriber, info_span};

    use super::*;

    struct Hears(std::sync::Arc<Slow>);

    impl Subscriber for Hears {
        fn enabled(&self, metadata: &Metadata<'_>) -> bool {
            Slow::hears(metadata)
        }
        fn new_span(&self, span: &Attributes<'_>) -> Id {
            self.0.knows(span)
        }
        fn record(&self, _: &Id, _: &Record<'_>) {}
        fn record_follows_from(&self, _: &Id, _: &Id) {}
        fn event(&self, _: &Event<'_>) {}
        fn enter(&self, id: &Id) {
            self.0.begins(id);
        }
        fn exit(&self, id: &Id) {
            self.0.ends(id);
        }
    }

    #[test]
    fn what_goes_on_is_named_until_it_ends() {
        let slow = std::sync::Arc::<Slow>::default();
        tracing::subscriber::with_default(Hears(slow.clone()), || {
            assert_eq!(slow.now(), [""; 0]);
            info_span!("system", name = "outer").in_scope(|| {
                info_span!("schedule", name = "all").in_scope(|| {
                    info_span!("system", name = "inner").in_scope(|| {
                        let now = slow.now();
                        assert_eq!(now.len(), 1, "{now:?}");
                        assert!(now[0].ends_with(" is in outer, in it inner"), "{now:?}");
                    });
                });
            });
            assert_eq!(slow.now(), [""; 0]);
        });
    }

    #[test]
    fn a_slow_system_is_named_in_its_frame_and_not_the_one_around_it() {
        let slow = std::sync::Arc::<Slow>::default();
        let clock = Clock::new();
        let sleeps = |time| std::thread::sleep(Duration::from_millis(time));
        let frame = |what: &dyn Fn()| {
            let begins = clock.milliseconds();
            what();
            Frame::new(1, begins, clock.milliseconds() - begins)
        };
        let [first, second] = tracing::subscriber::with_default(Hears(slow.clone()), || {
            let of = |name, time| info_span!("system", name).in_scope(|| sleeps(time));
            let first = frame(&|| of("early", 5));
            sleeps(1);
            let second = frame(&|| {
                info_span!("system", name = "outer").in_scope(|| {
                    info_span!("schedule", name = "all").in_scope(|| {
                        sleeps(60);
                        of("slow", 40);
                    });
                });
                info_span!("system_commands", name = "slow").in_scope(|| sleeps(5));
                info_span!("something else", name = "other").in_scope(|| sleeps(5));
            });
            [first, second]
        });
        assert!(slow.during(&clock, &first).starts_with("early "));
        let text = slow.during(&clock, &second);
        // With the schedule in it the outer one took longest, and the schedule itself took longer than what is slow in it.
        assert!(text.starts_with("slow "), "{text}");
        assert!(text.contains(", slow (its commands) "), "{text}");
        assert!(!text.contains("other") && !text.contains("early"), "{text}");
        // It slept all the time, and only Linux says so.
        if cfg!(target_os = "linux") {
            let ran = text.split_once("(at most ");
            let ran = ran.and_then(|(_, ran)| ran.split_ascii_whitespace().next()?.parse().ok());
            assert!(ran.is_some_and(|ran: f64| ran < 20.0), "{text}");
        }
    }
}
