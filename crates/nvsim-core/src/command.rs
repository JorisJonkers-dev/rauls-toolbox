// SPDX-License-Identifier: GPL-3.0-only

//! Requests from outside the simulation to change it.

use std::collections::BTreeMap;
use std::fmt;

use nvdata_resolve::FormId;

use crate::hash::{HashState, StateHash};
use crate::ids::{ModId, PeerId, Tick};
use crate::permission::Permission;

/// Who asks for a change.
///
/// In a session the host turns [`CommandSource::Input`] of each machine into the [`CommandSource::Peer`] it belongs to,
/// so the batches of all machines are equal.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CommandSource {
    /// The player at this machine.
    Input,
    /// Another player, or this one in a session.
    Peer(PeerId),
    /// A code mod.
    CodeMod(ModId),
    /// A plugin DLL, through its host.
    DllHost(ModId),
    /// The console.
    Console,
    /// The lab, for a test.
    Lab,
    /// The editor.
    Editor,
}

impl CommandSource {
    /// The place in a batch: players, then mods in their order, then the rest. A mod that is not in `mods` comes after
    /// those that are.
    fn rank(&self, mods: &[ModId]) -> (u8, usize) {
        let place = |id: &ModId| {
            mods.iter()
                .position(|other| other == id)
                .unwrap_or(mods.len())
        };
        match self {
            Self::Input => (0, 0),
            Self::Peer(_) => (1, 0),
            Self::CodeMod(id) | Self::DllHost(id) => (2, place(id)),
            Self::Console => (3, 0),
            Self::Lab => (4, 0),
            Self::Editor => (5, 0),
        }
    }
}

/// The same place among the sources on every machine, then the mod or the player.
impl HashState for CommandSource {
    fn hash_state(&self, hash: &mut StateHash) {
        match self {
            Self::Input => hash.put(&0_u8),
            Self::Peer(peer) => {
                hash.put(&1_u8);
                hash.put(&peer.0);
            }
            Self::CodeMod(id) => {
                hash.put(&2_u8);
                hash.put(id.as_str());
            }
            Self::DllHost(id) => {
                hash.put(&3_u8);
                hash.put(id.as_str());
            }
            Self::Console => hash.put(&4_u8),
            Self::Lab => hash.put(&5_u8),
            Self::Editor => hash.put(&6_u8),
        }
    }
}

/// A command on its way into the simulation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandEnvelope<C> {
    /// Who asks.
    pub source: CommandSource,
    /// The number of the command among those of its source. It only rises.
    pub seq: u64,
    /// The tick at whose start the command applies.
    pub tick: Tick,
    /// What is asked.
    pub command: C,
}

/// Why the [`Inbox`] did not take a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotTaken {
    /// This number, or a higher one of the same source, was taken before.
    Repeated,
    /// Its tick was already made.
    Late,
}

impl fmt::Display for NotTaken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Repeated => "the command was sent before",
            Self::Late => "the tick of the command is over",
        })
    }
}

impl std::error::Error for NotTaken {}

/// Commands that wait for their tick.
#[derive(Debug, Clone)]
pub struct Inbox<C> {
    /// The next tick to be made.
    next: Tick,
    waiting: BTreeMap<Tick, Vec<CommandEnvelope<C>>>,
    /// The highest number that was taken from each source.
    highest: BTreeMap<CommandSource, u64>,
}

impl<C> Inbox<C> {
    /// An empty inbox for a simulation whose next tick is `next`.
    #[must_use]
    pub const fn new(next: Tick) -> Self {
        Self {
            next,
            waiting: BTreeMap::new(),
            highest: BTreeMap::new(),
        }
    }

    /// The inbox of a save: `next` is what [`Inbox::next_tick`] gave, `highest` what [`Inbox::highest`] gave, and
    /// `waiting` what [`Inbox::waiting`] gave. It goes on like the one that was saved.
    #[must_use]
    pub fn restore(
        next: Tick,
        highest: impl IntoIterator<Item = (CommandSource, u64)>,
        waiting: impl IntoIterator<Item = CommandEnvelope<C>>,
    ) -> Self {
        let mut inbox = Self::new(next);
        inbox.highest.extend(highest);
        for envelope in waiting {
            inbox
                .waiting
                .entry(envelope.tick)
                .or_default()
                .push(envelope);
        }
        inbox
    }

    /// Takes a command, once.
    ///
    /// # Errors
    ///
    /// Returns [`NotTaken`] when the command was taken before or comes too late. The sender has to be told.
    pub fn take_in(&mut self, envelope: CommandEnvelope<C>) -> Result<(), NotTaken> {
        if self
            .highest
            .get(&envelope.source)
            .is_some_and(|highest| envelope.seq <= *highest)
        {
            return Err(NotTaken::Repeated);
        }
        if envelope.tick < self.next {
            return Err(NotTaken::Late);
        }
        self.highest.insert(envelope.source.clone(), envelope.seq);
        self.waiting
            .entry(envelope.tick)
            .or_default()
            .push(envelope);
        Ok(())
    }

    /// The commands of the next tick in their order, where `mods` is the order of the mods, which has to be the same
    /// on every machine of a session. From now on a command for that tick is late.
    pub fn next_batch(&mut self, mods: &[ModId]) -> CommandBatch<C> {
        let tick = self.next;
        self.next = tick.next();
        let mut ordered = self.waiting.remove(&tick).unwrap_or_default();
        // The source itself settles what the rank leaves open: two players, or two mods without a place.
        ordered.sort_by(|a, b| {
            (a.source.rank(mods), &a.source, a.seq).cmp(&(b.source.rank(mods), &b.source, b.seq))
        });
        CommandBatch { tick, ordered }
    }

    /// The next tick to be made.
    #[must_use]
    pub const fn next_tick(&self) -> Tick {
        self.next
    }

    /// The commands that wait, by tick. A save holds them.
    pub fn waiting(&self) -> impl Iterator<Item = &CommandEnvelope<C>> {
        self.waiting.values().flatten()
    }

    /// The highest number that was taken from each source. A save holds them, so that a command that was applied before
    /// it is not applied again after it.
    pub fn highest(&self) -> impl Iterator<Item = (&CommandSource, u64)> {
        self.highest.iter().map(|(source, seq)| (source, *seq))
    }
}

/// Why a command was not applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The source lacks this permission.
    NotAllowed {
        /// The permission.
        permission: Permission,
    },
    /// The command cannot be done, such as giving an item to someone who is gone.
    Impossible {
        /// Why, for the sender.
        reason: String,
    },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAllowed { permission } => {
                write!(f, "the permission `{permission}` is missing")
            }
            Self::Impossible { reason } => f.write_str(reason),
        }
    }
}

impl std::error::Error for Refusal {}

/// The one place where it is decided whether a command may enter, whatever the source.
pub trait Gate<C>: Send + Sync {
    /// Decides whether the source may do this.
    ///
    /// # Errors
    ///
    /// Returns the [`Refusal`] that the sender gets.
    fn check(&self, envelope: &CommandEnvelope<C>) -> Result<(), Refusal>;

    /// How many commands of one source are looked at in one tick. Those after that are dropped, and their sender is
    /// told. Without an answer of its own a gate sets no limit.
    fn most_in_a_tick(&self, source: &CommandSource) -> u32 {
        let _ = source;
        u32::MAX
    }
}

/// What became of a command. Every command gets exactly one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// It was applied.
    Applied {
        /// The tick in which it was applied.
        tick: Tick,
        /// The form that it made, when it made one.
        created: Option<FormId>,
    },
    /// It was not, and this is why.
    Refused(Refusal),
    /// Its source sent more in one tick than the gate lets in. It was not looked at.
    Dropped,
}

/// An answer, addressed to the sender.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    /// Who asked.
    pub source: CommandSource,
    /// The number of the command.
    pub seq: u64,
    /// What became of it.
    pub answer: Answer,
}

/// The commands of one tick, in the order in which they apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandBatch<C> {
    tick: Tick,
    ordered: Vec<CommandEnvelope<C>>,
}

impl<C> CommandBatch<C> {
    /// The tick.
    #[must_use]
    pub const fn tick(&self) -> Tick {
        self.tick
    }

    /// The commands in their order.
    #[must_use]
    pub fn commands(&self) -> &[CommandEnvelope<C>] {
        &self.ordered
    }

    /// The commands in their order, to apply them.
    pub(crate) fn into_commands(self) -> Vec<CommandEnvelope<C>> {
        self.ordered
    }
}
