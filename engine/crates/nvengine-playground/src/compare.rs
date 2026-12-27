// SPDX-License-Identifier: GPL-3.0-only

//! Two runs side by side: the first tick in which they differ, and in what.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::Playground;
use crate::moment::{Moment, times};

/// How two runs compare. As text it says so to an author.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    /// How many ticks both runs have.
    pub ticks: u64,
    /// The first tick in which they differ. Nothing when they do not.
    pub first: Option<Difference>,
    /// What came in one of them exactly one tick after the other, the earliest first. Only [`compare_twins`] looks
    /// for it.
    pub late: Vec<Late>,
}

/// A tick in which two runs differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// The tick.
    pub tick: u64,
    /// Everything that differs then.
    pub what: Vec<Differs>,
}

/// One thing that differs between two runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Differs {
    /// What it is.
    pub what: String,
    /// How it is in the first run. Nothing when it is not there.
    pub first: Option<String>,
    /// How it is in the second.
    pub second: Option<String>,
}

/// Something that is the same in both runs, one tick apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Late {
    /// The tick in which the first of the two had it.
    pub tick: u64,
    /// What it is.
    pub what: String,
}

/// Plays the same in two worlds and compares all of their state and every event after every tick.
///
/// Two worlds that start alike and have the same mod stay the same. When they do not, the mod takes something from outside
/// of the game, such as the time or a number that it kept in a `static`.
#[must_use]
pub fn compare(
    first: Playground,
    second: Playground,
    play: impl Fn(&mut Playground),
) -> Comparison {
    let (first, second) = (record(first, &play), record(second, &play));
    let differs = |at: usize| {
        let (one, other): (&Moment, &Moment) = (&first[at], &second[at]);
        let mut what = differing(&one.after, &other.after, String::clone);
        what.extend(differing(&one.events, &other.events, |count| times(*count)));
        what.extend(differing(&one.own, &other.own, String::clone));
        // Something that has no words here differs all the same.
        if what.is_empty() && one.hash != other.hash {
            let stores = one
                .stores
                .iter()
                .filter(|(id, digest)| other.stores.get(id) != Some(digest));
            what.extend(stores.map(|(id, digest)| Differs {
                what: format!("the state `{id}`"),
                first: Some(digest.to_string()),
                second: other.stores.get(id).map(ToString::to_string),
            }));
        }
        what
    };
    let ticks = first.len().min(second.len());
    let found = (0..ticks).find_map(|at| {
        let what = differs(at);
        let tick = first[at].tick;
        (!what.is_empty()).then_some(Difference { tick, what })
    });
    finish(&first, &second, found, Vec::new())
}

/// Plays the same in two worlds and compares what a player can see of them after every tick: for a mod that takes the
/// place of the scripts of a plugin.
///
/// A script sees its own change at once and a mod writes for the next tick, so what comes exactly one tick later in one of
/// the two is no difference, and is listed as late. What the scripts and the mod keep to themselves is not looked at.
#[must_use]
pub fn compare_twins(
    scripts: Playground,
    a_mod: Playground,
    play: impl Fn(&mut Playground),
) -> Comparison {
    twins(&record(scripts, &play), &record(a_mod, &play))
}

fn twins(first: &[Moment], second: &[Moment]) -> Comparison {
    let (mut late, mut last, mut often) = (Vec::new(), BTreeMap::new(), BTreeMap::new());
    let found = (0..first.len().min(second.len())).find_map(|at| {
        let tick = first[at].tick;
        let mut what = events(first, second, at, &mut often, &mut late);
        for differs in differing(&first[at].after, &second[at].after, String::clone) {
            let name = &differs.what;
            let was = last.get(name) == Some(&(tick - 1));
            if is_late(first, second, at, name, was) || is_late(second, first, at, name, was) {
                last.insert(name.clone(), tick);
                // What is late in one tick after the other is late once.
                if !was {
                    let what = differs.what;
                    late.push(Late { tick, what });
                }
            } else {
                what.push(differs);
            }
        }
        (!what.is_empty()).then_some(Difference { tick, what })
    });
    finish(first, second, found, late)
}

/// Whether what differs now is only one tick late in the run `behind`. `was` says that it was so in the tick before.
fn is_late(ahead: &[Moment], behind: &[Moment], at: usize, what: &str, was: bool) -> bool {
    let now = behind[at].after.get(what);
    // It has what was there before this tick. When the test itself sets it again before every tick, it has what the other
    // one had after the tick before.
    let waits = now == ahead[at].before.get(what) || was && now == ahead[at - 1].after.get(what);
    // And it gets in the next one what the other has now. Behind the last tick nobody knows, so there it has to be late
    // already.
    waits
        && behind.get(at + 1).map_or(was, |next| {
            next.after.get(what) == ahead[at].after.get(what)
        })
}

/// The same for what happened in this tick. An event leaves nothing behind that could be compared later, so it is counted
/// from the first tick on: the run that is behind has, one tick later, at least as many as the other has now. `often` is
/// how often each happened in both runs before.
fn events<'a>(
    first: &'a [Moment],
    second: &'a [Moment],
    at: usize,
    often: &mut BTreeMap<&'a String, [u32; 2]>,
    late: &mut Vec<Late>,
) -> Vec<Differs> {
    let tick = first[at].tick;
    let in_tick = |run: &[Moment], at: usize, name: &String| {
        let events = run.get(at).map(|moment| &moment.events);
        events.map(|events| events.get(name).copied().unwrap_or_default())
    };
    let names = first[at].events.keys().chain(second[at].events.keys());
    let mut differs = Vec::new();
    for name in names.collect::<BTreeSet<_>>() {
        let before = often.get(name).copied().unwrap_or_default();
        let happened = [first, second].map(|run| in_tick(run, at, name).unwrap_or_default());
        let now = [before[0] + happened[0], before[1] + happened[1]];
        often.insert(name, now);
        let (ahead, behind) = if now[0] > now[1] { (0, 1) } else { (1, 0) };
        if now[ahead] == now[behind] {
            continue;
        }
        let was = before[ahead] > before[behind];
        let next = in_tick([first, second][behind], at + 1, name);
        if next.map_or(was, |next| now[behind] + next >= now[ahead]) {
            if !was {
                let what = name.clone();
                late.push(Late { tick, what });
            }
        } else {
            let so_far = |count| (count > 0).then(|| format!("{} so far", times(count)));
            differs.push(Differs {
                what: name.clone(),
                first: so_far(now[0]),
                second: so_far(now[1]),
            });
        }
    }
    differs
}

fn finish(
    first: &[Moment],
    second: &[Moment],
    found: Option<Difference>,
    late: Vec<Late>,
) -> Comparison {
    let ticks = first.len().min(second.len());
    let ended = || {
        let longer = if first.len() > ticks { first } else { second };
        let tick = longer.get(ticks)?.tick;
        let ticks = |run: &[Moment]| Some(run.len().to_string());
        let what = vec![Differs {
            what: "how many ticks were made".to_owned(),
            first: ticks(first),
            second: ticks(second),
        }];
        Some(Difference { tick, what })
    };
    Comparison {
        ticks: ticks as u64,
        first: found.or_else(ended),
        late,
    }
}

fn record(mut world: Playground, play: &impl Fn(&mut Playground)) -> Vec<Moment> {
    world.moments = Some(Vec::new());
    play(&mut world);
    world.moments.unwrap_or_default()
}

/// What is not the same in both.
fn differing<T: PartialEq>(
    first: &BTreeMap<String, T>,
    second: &BTreeMap<String, T>,
    words: impl Fn(&T) -> String,
) -> Vec<Differs> {
    let names: BTreeSet<_> = first.keys().chain(second.keys()).collect();
    let differs = names.into_iter().filter_map(|name| {
        let (one, other) = (first.get(name), second.get(name));
        (one != other).then(|| Differs {
            what: name.clone(),
            first: one.map(&words),
            second: other.map(&words),
        })
    });
    differs.collect()
}

impl Comparison {
    /// Whether the two runs do not differ. What is one tick late is no difference.
    #[must_use]
    pub const fn is_same(&self) -> bool {
        self.first.is_none()
    }

    /// Ends the test when the two runs differ.
    ///
    /// # Panics
    ///
    /// Panics with the first tick in which they differ, and everything that differs then.
    #[track_caller]
    pub fn must_be_same(&self) {
        assert!(self.is_same(), "{self}");
    }
}

impl fmt::Display for Comparison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.first {
            None => write!(f, "the two runs are the same for {} ticks", self.ticks)?,
            Some(Difference { tick, what }) => {
                write!(f, "tick {tick} is the first in which the two runs differ:")?;
                for Differs {
                    what,
                    first,
                    second,
                } in what
                {
                    let words = |value: &Option<String>| match value {
                        Some(value) => value.clone(),
                        None => "nothing".to_owned(),
                    };
                    let (first, second) = (words(first), words(second));
                    write!(
                        f,
                        "\n  {what}: {first} in the first run, {second} in the second"
                    )?;
                }
            }
        }
        for Late { tick, what } in &self.late {
            write!(f, "\n  one tick late from tick {tick}: {what}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use nvbase_digest::Sha256;

    /// One tick: a light before and after it, and how often a message was shown.
    type Seen = (&'static str, &'static str, u32);

    fn run(seen: &[Seen]) -> Vec<Moment> {
        let facts = |light: &str| BTreeMap::from([("the light".to_owned(), light.to_owned())]);
        let moments = seen.iter().zip(1..);
        let moments = moments.map(|((before, after, messages), tick)| Moment {
            tick,
            hash: Sha256::of(b""),
            stores: BTreeMap::new(),
            before: facts(before),
            after: facts(after),
            events: (*messages > 0)
                .then(|| ("the message".to_owned(), *messages))
                .into_iter()
                .collect(),
            own: BTreeMap::new(),
        });
        moments.collect()
    }

    /// A light that nobody but the script or the mod changes.
    fn lights(lights: &[&'static str]) -> Vec<Moment> {
        let before = std::iter::once(&"0").chain(lights);
        let seen: Vec<_> = before.zip(lights).map(|(b, a)| (*b, *a, 0)).collect();
        run(&seen)
    }

    fn messages(times: &[u32]) -> Vec<Moment> {
        let seen: Vec<_> = times.iter().map(|times| ("0", "0", *times)).collect();
        run(&seen)
    }

    /// The first tick with a difference, and the ticks from which on something is late. Whoever comes first is the same.
    fn found(one: &[Moment], other: &[Moment]) -> (Option<u64>, Vec<u64>) {
        let short = |comparison: Comparison| {
            let late = comparison.late.iter().map(|late| late.tick).collect();
            (comparison.first.map(|first| first.tick), late)
        };
        let both = [twins(one, other), twins(other, one)].map(short);
        assert_eq!(both[0], both[1]);
        both[0].clone()
    }

    #[test]
    fn a_light_that_follows_one_tick_later_is_late_and_one_that_stops_following_differs_there() {
        let ahead = lights(&["1", "2", "3", "3", "3"]);
        assert_eq!(found(&ahead, &ahead), (None, vec![]));
        let late = lights(&["0", "1", "2", "3", "3"]);
        assert_eq!(found(&ahead, &late), (None, vec![1]));
        let stops = lights(&["0", "1", "1", "1", "1"]);
        assert_eq!(found(&ahead, &stops), (Some(2), vec![1]));
        let two_late = lights(&["0", "0", "1", "2", "3"]);
        assert_eq!(found(&ahead, &two_late), (Some(1), vec![]));
        // Nobody knows what would have come after the last tick.
        assert_eq!(found(&ahead[..1], &late[..1]), (Some(1), vec![]));
        assert_eq!(found(&ahead[..2], &late[..2]), (None, vec![1]));
    }

    #[test]
    fn a_light_that_the_test_sets_before_every_tick_can_be_late_too() {
        let ahead = run(&[("0", "1", 0), ("0", "0", 0), ("0", "0", 0)]);
        let late = run(&[("0", "0", 0), ("0", "1", 0), ("0", "0", 0)]);
        assert_eq!(found(&ahead, &late), (None, vec![1]));
    }

    #[test]
    fn every_message_comes_in_both_runs_and_at_most_one_tick_later() {
        let ahead = messages(&[1, 1, 0, 0]);
        assert_eq!(found(&ahead, &messages(&[0, 1, 1, 0])), (None, vec![1]));
        assert_eq!(found(&ahead, &messages(&[1, 0, 1, 0])), (None, vec![2]));
        assert_eq!(found(&ahead, &messages(&[0, 2, 0, 0])), (None, vec![1]));
        assert_eq!(found(&ahead, &messages(&[0, 1, 0, 0])), (Some(2), vec![1]));
        assert_eq!(found(&ahead, &messages(&[0, 0, 1, 1])), (Some(1), vec![]));
        let more = messages(&[0, 1, 1, 1]);
        assert_eq!(found(&ahead, &more), (Some(4), vec![1]));
        assert_eq!(found(&ahead[..1], &messages(&[0])), (Some(1), vec![]));
        assert_eq!(found(&ahead[..2], &messages(&[0, 1])), (None, vec![1]));
    }
}
