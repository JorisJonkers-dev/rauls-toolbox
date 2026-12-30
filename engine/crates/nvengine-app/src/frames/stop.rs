// SPDX-License-Identifier: GPL-3.0-only

//! What the whole program does while a frame does not come to its end.
//!
//! A frame that stands still for a fifth of a second once in an hour says nothing of its cause afterwards. So the thread that
//! watches the frames looks at every thread of the program while such a frame goes on.

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use super::clock::{Clock, Of};
use super::kernel::threads;
use super::machine::Machine;

/// After so long a frame stands still.
const STANDS: Duration = Duration::from_millis(100);
/// So many looks it gets, and so long after each other.
const LOOKS: usize = 10;
const APART: Duration = Duration::from_millis(10);

/// A frame that stood still, and what the program did meanwhile.
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    /// What the program was doing, as [`Watch::is_at`](super::Watch::is_at) was told.
    pub place: String,
    /// The number of the frame.
    pub frame: u64,
    /// The looks at it, one in ten milliseconds, the first after a tenth of a second.
    pub looks: Vec<StopLook>,
}

/// What every thread did at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct StopLook {
    /// How long the frame took until then, in milliseconds.
    pub after: f64,
    /// The parts of the frame in which the main world and the render world were.
    pub parts: [&'static str; 2],
    /// What the threads did, each with the names of those that did it. Threads of one name are one, with their number.
    pub threads: Vec<(String, Vec<String>)>,
    /// What the program itself knows of the moment, by [`Watch::asks`](super::Watch::asks).
    pub also: Vec<String>,
    /// The numbers of the whole machine.
    pub machine: Machine,
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: the frame {} stood still", self.place, self.frame)?;
        for StopLook {
            after,
            parts: [main, render],
            threads,
            also,
            ..
        } in &self.looks
        {
            write!(
                f,
                "\n  after {after:.0} ms the main world is at \"{main}\" and the render world at \"{render}\""
            )?;
            for (does, names) in threads {
                write!(f, "\n    {does}: {}", names.join(", "))?;
            }
            for what in also {
                write!(f, "\n    {what}")?;
            }
        }
        if let [first, .., last] = &self.looks[..] {
            let machine = last.machine.since(&first.machine);
            write!(
                f,
                "\n  the machine from the first of these looks to the last: {machine}"
            )?;
        }
        Ok(())
    }
}

/// Puts together who does the same. What fewer do comes first, because most threads wait for work.
fn together(threads: impl IntoIterator<Item = (String, String)>) -> Vec<(String, Vec<String>)> {
    let mut all = BTreeMap::<String, BTreeMap<String, u32>>::new();
    for (name, does) in threads {
        *all.entry(does).or_default().entry(name).or_default() += 1;
    }
    let mut all: Vec<_> = all.into_iter().collect();
    all.sort_by_key(|(_, names)| names.values().sum::<u32>());
    let named = |(name, count): (String, u32)| match count {
        1 => name,
        _ => format!("{name} ({count} times)"),
    };
    let all = all.into_iter();
    all.map(|(does, names)| (does, names.into_iter().map(named).collect()))
        .collect()
}

/// Every thread of the program now, those together that do the same.
pub fn everybody() -> Vec<(String, Vec<String>)> {
    together(threads())
}

/// Looks at the frame that goes on, some hundred times in a second.
#[derive(Debug, Default)]
pub struct Stops {
    now: Option<Stop>,
}

impl Stops {
    /// Gives a stop when enough is known of it: when its frame is over, or after the last look. `knows` says where the program is
    /// and what it knows of the moment, and is asked only for a look.
    pub fn looks(
        &mut self,
        clock: &Clock,
        knows: impl FnOnce() -> (String, Vec<String>),
    ) -> Option<Stop> {
        let (frame, took) = clock.goes();
        if let Some(stop) = self.now.take_if(|stop| stop.frame != frame) {
            return (stop.looks.len() < LOOKS).then_some(stop);
        }
        let looks = self.now.as_ref().map_or(0, |stop| stop.looks.len());
        let due = STANDS + APART * u32::try_from(looks).unwrap_or(0);
        if looks == LOOKS || took < due {
            return None;
        }
        let (place, also) = knows();
        let stop = self.now.get_or_insert_with(|| Stop {
            place,
            frame,
            looks: Vec::new(),
        });
        stop.looks.push(StopLook {
            after: took.as_secs_f64() * 1000.0,
            parts: [Of::Main, Of::Render].map(|of| clock.is_in(of).0.says()),
            threads: everybody(),
            also,
            machine: Machine::now(),
        });
        (stop.looks.len() == LOOKS).then(|| stop.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_does_the_same_is_named_together_and_whoever_does_something_else_comes_first() {
        let all = [
            ("pool", "sleeps"),
            ("render", "waits for a driver"),
            ("pool", "sleeps"),
            ("sound", "sleeps"),
        ];
        let all = together(all.map(|(name, does)| (name.to_owned(), does.to_owned())));
        let of = |does: &str, names: &[&str]| {
            let names = names.iter().map(|name| (*name).to_owned());
            (does.to_owned(), names.collect::<Vec<_>>())
        };
        let expected = [
            of("waits for a driver", &["render"]),
            of("sleeps", &["pool (2 times)", "sound"]),
        ];
        assert_eq!(all, expected);
    }
}
