// SPDX-License-Identifier: GPL-3.0-only

//! What the host has to say about a mod, for the run log and for the player.

use std::collections::BTreeMap;
use std::fmt;

use nvsim_core::{ModId, Tick};

use crate::loaded::Disabled;
use crate::manifest::Scope;
use crate::runtime::Trap;

/// One line about a mod. Whoever runs the host writes it into the run log, with the mod and the
/// tick as fields of their own. Texts of the mod in it are cut and cleaned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// The tick in which it happened.
    pub tick: Tick,
    /// The mod.
    pub id: ModId,
    /// What happened.
    pub what: What,
}

/// What a [`Note`] is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    /// The mod logged this line.
    Said(String),
    /// So many lines about the mod did not fit into the log in this tick.
    NotLogged(u32),
    /// A call into the mod failed.
    Failed {
        /// What was called: the events, a hook or a function by its name.
        call: String,
        /// Why it stopped.
        trap: Trap,
    },
    /// The mod has too little left for another call in this tick. Until the next one it is not told anything, its
    /// hooks are passed over and its functions give empty values.
    Rests,
    /// The mod is disabled for the session. The player has to be told.
    Disabled(Disabled),
    /// Somebody called this function of the mod, which does not run. The caller got an empty value.
    NotRunning(String),
    /// The mod wants to be told about a form of a plugin that is not in the load order. Nothing
    /// will come.
    NoPlugin(Scope),
}

impl fmt::Display for What {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Said(line) => f.write_str(line),
            Self::NotLogged(lines) => write!(f, "{lines} more lines did not fit into the log"),
            Self::Failed { call, trap } => write!(f, "{call}: {trap}"),
            Self::Rests => f.write_str(
                "the mod used up what it may do in one tick, and is not called again before the next",
            ),
            Self::Disabled(why) => write!(f, "the mod is disabled until the next start: {why}"),
            Self::NotRunning(function) => write!(
                f,
                "`{function}` was called and its mod does not run; the caller got an empty value"
            ),
            Self::NoPlugin(scope) => write!(
                f,
                "the mod wants to know about `{scope}`, and that plugin is not in the load order"
            ),
        }
    }
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.id, self.what)
    }
}

/// The notes until somebody takes them, with a limit for each mod and tick.
#[derive(Debug, Default)]
pub struct Notes {
    now: Tick,
    /// The most lines that a mod gets in one tick.
    most: u32,
    waiting: Vec<Note>,
    /// How many lines each mod had in this tick, and wanted since somebody took the last ones.
    lines: BTreeMap<ModId, u32>,
}

impl Notes {
    pub fn new(most: u32) -> Self {
        Self {
            most,
            ..Self::default()
        }
    }

    /// Starts a tick, in which every mod has its lines again.
    pub fn begin(&mut self, tick: Tick) {
        self.settle();
        self.now = tick;
        self.lines.clear();
    }

    /// Adds a note that has to get in.
    pub fn push(&mut self, id: &ModId, what: What) {
        self.waiting.push(Note {
            tick: self.now,
            id: id.clone(),
            what,
        });
    }

    /// Adds a note of which a mod can cause any number. The first ones of a tick get in, and the
    /// others are counted.
    pub fn push_some(&mut self, id: &ModId, what: impl FnOnce() -> What) {
        let lines = self.lines.entry(id.clone()).or_default();
        *lines = lines.saturating_add(1);
        if *lines <= self.most {
            self.push(id, what());
        }
    }

    /// Takes the notes, with one more for each mod that had too many.
    pub fn take(&mut self) -> Vec<Note> {
        self.settle();
        std::mem::take(&mut self.waiting)
    }

    fn settle(&mut self) {
        for (id, lines) in &mut self.lines {
            if *lines > self.most {
                self.waiting.push(Note {
                    tick: self.now,
                    id: id.clone(),
                    what: What::NotLogged(*lines - self.most),
                });
                *lines = self.most;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mod_gets_so_many_lines_in_a_tick_and_the_others_are_counted() {
        let (chatty, quiet): (ModId, ModId) = ("chatty".parse().unwrap(), "quiet".parse().unwrap());
        let mut notes = Notes::new(2);
        let say = |notes: &mut Notes, id: &ModId, times| {
            for time in 0..times {
                notes.push_some(id, || What::Said(format!("line {time}")));
            }
        };
        notes.begin(Tick(7));
        say(&mut notes, &chatty, 5);
        say(&mut notes, &quiet, 1);
        notes.push(&chatty, What::NotRunning("made-up:Late".to_owned()));
        let taken = notes.take();
        assert!(taken.iter().all(|note| note.tick == Tick(7)));
        let words: Vec<String> = taken.iter().map(ToString::to_string).collect();
        assert_eq!(
            words,
            [
                "[chatty] line 0",
                "[chatty] line 1",
                "[quiet] line 0",
                "[chatty] `made-up:Late` was called and its mod does not run; the caller got an \
                 empty value",
                "[chatty] 3 more lines did not fit into the log",
            ]
        );
        assert_eq!(notes.take(), []);
        // The tick goes on, and the mod has no line more. The next one says how many were lost.
        say(&mut notes, &chatty, 1);
        notes.begin(Tick(8));
        say(&mut notes, &chatty, 2);
        let taken = notes.take();
        assert_eq!(
            (taken[0].tick, &taken[0].what),
            (Tick(7), &What::NotLogged(1))
        );
        assert_eq!(taken.len(), 3);
    }
}
