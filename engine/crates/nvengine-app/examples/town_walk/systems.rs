// SPDX-License-Identifier: GPL-3.0-only

//! How long each system takes in a frame, those of the engine and those of Bevy.
//!
//! Bevy says when a system begins and when it ends only when the program is built with the feature `systems`. This listens to it.
//! Systems run beside each other, so their times together are more than the frame. A system's share of the frame is what it
//! alone took, and its part of what several took at once: all shares and what lies between the systems are the whole frame.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::fmt::{self, Write as _};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Instant;

use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};

/// So many of the greatest are in the table, and none with less than this part of a millisecond.
const LISTED: usize = 60;
const LEAST: f64 = 0.02;
/// The start of the name of what is no system: the program is between two of them.
const BETWEEN: &str = "schedule ";

/// A time in which one thread did one thing.
#[derive(Debug, Clone, Copy)]
struct Piece {
    what: usize,
    begins: Instant,
    ends: Instant,
}

/// Hears when a system begins and ends.
#[derive(Debug, Default)]
struct Clock {
    is_on: AtomicBool,
    /// The names of what can begin, and the place of each in the list.
    names: Mutex<(Vec<String>, HashMap<String, usize>)>,
    pieces: Mutex<Vec<Piece>>,
}

static CLOCK: OnceLock<&'static Clock> = OnceLock::new();

thread_local! {
    /// What this thread is in, the innermost last, and since when it does that.
    static INSIDE: RefCell<Vec<(usize, Instant)>> = const { RefCell::new(Vec::new()) };
}

fn open<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The name in what Bevy says about a system or a schedule.
#[derive(Default)]
struct Name(String);

impl Visit for Name {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "name" {
            value.clone_into(&mut self.0);
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if field.name() == "name" {
            self.0 = format!("{value:?}");
        }
    }
}

impl Clock {
    fn piece(&self, (what, begins): (usize, Instant), ends: Instant) {
        if self.is_on.load(Ordering::Relaxed) {
            open(&self.pieces).push(Piece { what, begins, ends });
        }
    }
}

fn number(id: &Id) -> usize {
    usize::try_from(id.into_u64()).unwrap_or(usize::MAX) - 1
}

/// Bevy says it as spans of `tracing`: one for each system, one for what it asked for afterwards, and one for each schedule.
impl Subscriber for &'static Clock {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        let name = metadata.name();
        metadata.is_span()
            && *metadata.level() <= Level::INFO
            && (name.starts_with("system")
                || name.starts_with("schedule")
                || name == "multithreaded executor")
    }

    fn new_span(&self, span: &Attributes<'_>) -> Id {
        let mut name = Name::default();
        span.record(&mut name);
        let name = match span.metadata().name() {
            "system" => name.0,
            "system_commands" => format!("{} (its commands)", name.0),
            _ => format!("{BETWEEN}{}", name.0),
        };
        let (names, places) = &mut *open(&self.names);
        let place = *places.entry(name).or_insert_with_key(|name| {
            names.push(name.clone());
            names.len() - 1
        });
        Id::from_u64(place as u64 + 1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, _: &Event<'_>) {}

    fn enter(&self, id: &Id) {
        let now = Instant::now();
        INSIDE.with_borrow_mut(|inside| {
            if let Some(outer) = inside.last() {
                self.piece(*outer, now);
            }
            inside.push((number(id), now));
        });
    }

    fn exit(&self, _: &Id) {
        let now = Instant::now();
        INSIDE.with_borrow_mut(|inside| {
            if let Some(done) = inside.pop() {
                self.piece(done, now);
            }
            if let Some(outer) = inside.last_mut() {
                outer.1 = now;
            }
        });
    }
}

/// Begins to listen. That has to be before the program makes its systems.
pub fn listen() -> Result<(), String> {
    if cfg!(not(feature = "systems")) {
        return Err(
            "the systems are only timed when this is built with `--features systems`".to_owned(),
        );
    }
    let clock: &'static Clock = Box::leak(Box::default());
    tracing::subscriber::set_global_default(clock).map_err(|error| error.to_string())?;
    CLOCK
        .set(clock)
        .map_err(|_| "it listens already".to_owned())
}

/// The times of a system in one frame, in milliseconds.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Took {
    alone: f64,
    share: f64,
}

/// What every system took in each of some frames.
#[derive(Debug, Default)]
pub struct Systems {
    /// How long each frame was.
    frames: Vec<f64>,
    /// The time in which no system ran.
    between: Vec<f64>,
    /// By the number of its name, the frames in which it ran.
    all: BTreeMap<usize, Vec<Took>>,
}

impl Systems {
    /// Begins a frame. Nothing when nobody listens.
    pub fn begins() -> Option<Instant> {
        let clock = CLOCK.get()?;
        open(&clock.pieces).clear();
        clock.is_on.store(true, Ordering::Relaxed);
        Some(Instant::now())
    }

    /// Ends a frame that began then.
    pub fn ends(&mut self, began: Instant) {
        let ended = Instant::now();
        let Some(clock) = CLOCK.get() else { return };
        clock.is_on.store(false, Ordering::Relaxed);
        let pieces = std::mem::take(&mut *open(&clock.pieces));
        let names = &open(&clock.names).0;
        let is_system = |piece: &Piece| !names[piece.what].starts_with(BETWEEN);
        let pieces: Vec<_> = pieces.into_iter().filter(is_system).collect();
        self.frame(&pieces, began, ended);
    }

    fn frame(&mut self, pieces: &[Piece], began: Instant, ended: Instant) {
        let took = shares(pieces);
        let whole = (ended - began).as_secs_f64() * 1000.0;
        let in_systems: f64 = took.values().map(|took| took.share).sum();
        self.frames.push(whole);
        self.between.push(whole - in_systems);
        for (what, took) in took {
            self.all.entry(what).or_default().push(took);
        }
    }

    /// The table, the greatest share first.
    pub fn table(mut self) -> String {
        let names = CLOCK.get().map(|clock| open(&clock.names).0.clone());
        self.table_of(&names.unwrap_or_default())
    }

    fn table_of(&mut self, names: &[String]) -> String {
        let count = self.frames.len();
        let mut rows: Vec<_> = std::mem::take(&mut self.all)
            .into_iter()
            .map(|(what, mut took)| {
                // In the other frames it did not run.
                took.resize(count.max(took.len()), Took::default());
                let shares = middle(took.iter().map(|took| took.share).collect());
                let alone = middle(took.iter().map(|took| took.alone).collect());
                (names.get(what).map_or("?", String::as_str), shares, alone)
            })
            .collect();
        rows.sort_by(|one, other| other.1[1].total_cmp(&one.1[1]));
        let rest: f64 = rows.iter().skip(LISTED).map(|row| row.1[1]).sum();
        let mut text = String::from(
            "| System | Its share of the frame, ms | A tenth is under, over | What it took, ms |\n| --- | --- | --- | --- |\n",
        );
        let mut row = |name: &str, [low, share, high]: [f64; 3], alone: f64| {
            let _ = writeln!(
                text,
                "| {name} | {share:.2} | {low:.2}, {high:.2} | {alone:.2} |"
            );
        };
        let frames = middle(std::mem::take(&mut self.frames));
        row("**a frame**", frames, frames[1]);
        let between = middle(std::mem::take(&mut self.between));
        row("between the systems", between, between[1]);
        for (name, share, alone) in rows.iter().take(LISTED).filter(|row| row.1[1] >= LEAST) {
            row(&short(name), *share, alone[1]);
        }
        let _ = writeln!(
            text,
            "\n{} systems ran. Those under the first {LISTED} took {rest:.2} ms.",
            rows.len()
        );
        text
    }
}

/// What of these pieces each took by itself, and its share of the time in which any ran.
fn shares(pieces: &[Piece]) -> BTreeMap<usize, Took> {
    let mut took: BTreeMap<usize, Took> = BTreeMap::new();
    let mut edges = Vec::new();
    for piece in pieces {
        took.entry(piece.what).or_default().alone +=
            (piece.ends - piece.begins).as_secs_f64() * 1000.0;
        edges.extend([
            (piece.begins, true, piece.what),
            (piece.ends, false, piece.what),
        ]);
    }
    edges.sort_unstable();
    let mut running: Vec<usize> = Vec::new();
    let mut since = None;
    for (now, begins, what) in edges {
        if let Some(since) = since.replace(now)
            && !running.is_empty()
        {
            #[expect(clippy::cast_precision_loss, reason = "there are not so many threads")]
            let share = (now - since).as_secs_f64() * 1000.0 / running.len() as f64;
            for what in &running {
                took.entry(*what).or_default().share += share;
            }
        }
        if begins {
            running.push(what);
        } else if let Some(at) = running.iter().position(|one| *one == what) {
            running.swap_remove(at);
        }
    }
    took
}

/// The time that a tenth of them does not reach, the one in the middle, and the one that a tenth passes.
fn middle(mut times: Vec<f64>) -> [f64; 3] {
    times.sort_by(f64::total_cmp);
    [10, 50, 90].map(|part| times.get(times.len() * part / 100).copied().unwrap_or(0.0))
}

/// The name without the paths of what stands in its brackets, which can be very long.
fn short(name: &str) -> String {
    let (path, inner) = name
        .split_once('<')
        .map_or((name, None), |(path, inner)| (path, Some(inner)));
    let Some(inner) = inner else {
        return path.to_owned();
    };
    let last = |path: &str| path.rsplit("::").next().unwrap_or(path).to_owned();
    let parts: Vec<_> = inner
        .split(['<', '>', ',', ' ', '(', ')', '&'])
        .filter(|part| !part.is_empty())
        .map(last)
        .collect();
    format!("{path} of {}", parts.join(" "))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn what_runs_beside_another_has_half_of_that_time() {
        let zero = Instant::now();
        let at = |ms| zero + Duration::from_millis(ms);
        let piece = |what, begins, ends| Piece {
            what,
            begins: at(begins),
            ends: at(ends),
        };
        // The second thread does two things, and between 6 and 8 nothing runs.
        let pieces = [piece(0, 0, 4), piece(1, 2, 6), piece(0, 8, 9)];
        let took = shares(&pieces);
        let near = |took: Took, [alone, share]: [f64; 2]| {
            assert!(
                (took.alone - alone).abs() < 1e-6 && (took.share - share).abs() < 1e-6,
                "{took:?}"
            );
        };
        near(took[&0], [5.0, 4.0]);
        near(took[&1], [4.0, 3.0]);

        let mut systems = Systems::default();
        systems.frame(&pieces, at(0), at(10));
        let names = ["a::walks", "a::sees<b::One, c::Two>"].map(str::to_owned);
        let table = systems.table_of(&names);
        assert!(table.contains("| **a frame** | 10.00 |"), "{table}");
        assert!(table.contains("| between the systems | 3.00 |"), "{table}");
        assert!(
            table.contains("| a::walks | 4.00 | 4.00, 4.00 | 5.00 |"),
            "{table}"
        );
        assert!(table.contains("| a::sees of One Two | 3.00 |"), "{table}");
    }

    #[test]
    fn a_system_in_a_system_counts_for_itself() {
        let clock: &'static Clock = Box::leak(Box::default());
        clock.is_on.store(true, Ordering::Relaxed);
        tracing::subscriber::with_default(clock, || {
            let outer = tracing::info_span!("system", name = "outer");
            let inner = tracing::info_span!("system", name = "inner");
            tracing::info_span!("something else").in_scope(|| ());
            outer.in_scope(|| inner.in_scope(|| ()));
        });
        let names = &open(&clock.names).0;
        let pieces = open(&clock.pieces);
        let order: Vec<_> = pieces
            .iter()
            .map(|piece| names[piece.what].as_str())
            .collect();
        assert_eq!(order, ["outer", "inner", "outer"]);
        assert!(pieces.windows(2).all(|two| two[0].ends <= two[1].begins));
    }
}
