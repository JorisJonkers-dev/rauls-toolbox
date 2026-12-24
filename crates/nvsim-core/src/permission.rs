// SPDX-License-Identifier: GPL-3.0-only

//! What a source of commands may do.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::command::{CommandEnvelope, CommandSource, Gate, Refusal};

/// How far a permission goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// To look at it.
    Read,
    /// To change it.
    Write,
    /// To put something on the screen.
    Show,
    /// To start it.
    Run,
}

/// A permission: a part of the game and how far it goes there, written `world.write`. None contains another, so
/// `world.write` does not give `world.read`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Permission {
    capability: &'static str,
    level: Level,
}

impl Permission {
    /// The permission of this level for `capability`, which is a word in lower case that the domain chooses once.
    #[must_use]
    pub const fn new(capability: &'static str, level: Level) -> Self {
        Self { capability, level }
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level = match self.level {
            Level::Read => "read",
            Level::Write => "write",
            Level::Show => "show",
            Level::Run => "run",
        };
        write!(f, "{}.{level}", self.capability)
    }
}

/// A command that says which permission it needs.
///
/// Each command says so next to its type. [`Grants`] takes no other command, so one without a permission does not
/// compile.
pub trait Guarded {
    /// The permission without which the command is refused.
    fn permission(&self) -> Permission;
}

/// What each source may do. Without an entry it may do nothing, whoever it is.
///
/// Whoever starts the simulation fills it in: everything for the player and the tools, and for a code mod or a DLL what
/// the player granted. It is a [`Gate`], which decides in the tick. So all machines of a session need the same grants,
/// and these are the ones of the host.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Grants {
    everything: BTreeSet<CommandSource>,
    some: BTreeMap<CommandSource, BTreeSet<Permission>>,
}

impl Grants {
    /// Nothing for anybody.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The source may do everything. In a session a grant for [`CommandSource::Input`] counts for every player.
    #[must_use]
    pub fn with_everything(mut self, source: CommandSource) -> Self {
        self.everything.insert(source);
        self
    }

    /// The source has this permission too.
    #[must_use]
    pub fn with(mut self, source: CommandSource, permission: Permission) -> Self {
        self.some.entry(source).or_default().insert(permission);
        self
    }

    /// Whether the source has this permission.
    #[must_use]
    pub fn allow(&self, source: &CommandSource, permission: Permission) -> bool {
        let given = |source| {
            self.everything.contains(source)
                || self
                    .some
                    .get(source)
                    .is_some_and(|some| some.contains(&permission))
        };
        // The host turns the input of every machine into a peer, so a peer is a player.
        given(source) || matches!(source, CommandSource::Peer(_)) && given(&CommandSource::Input)
    }
}

impl<C: Guarded> Gate<C> for Grants {
    fn check(&self, envelope: &CommandEnvelope<C>) -> Result<(), Refusal> {
        let permission = envelope.command.permission();
        if self.allow(&envelope.source, permission) {
            Ok(())
        } else {
            Err(Refusal::NotAllowed { permission })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Answer;
    use crate::ids::PeerId;
    use crate::testing::{COUNTS, COUNTS_WRITE, Order, form, from, world_behind};

    fn a_mod(id: &str) -> CommandSource {
        CommandSource::CodeMod(id.parse().unwrap())
    }

    #[test]
    fn a_source_without_a_grant_is_refused_with_the_permission() {
        let other = Permission::new("counts", Level::Read);
        let grants = Grants::new()
            .with_everything(CommandSource::Input)
            .with(a_mod("allowed"), COUNTS_WRITE)
            .with(a_mod("reader"), other);
        let mut inbox = crate::Inbox::new(crate::Tick(1));
        let sources = [
            (CommandSource::Input, true),
            (CommandSource::Peer(PeerId(4)), true),
            (a_mod("allowed"), true),
            // One has another permission, and the others have none. The DLL has the name of a mod that may.
            (a_mod("reader"), false),
            (a_mod("unknown"), false),
            (CommandSource::DllHost("allowed".parse().unwrap()), false),
            (CommandSource::Console, false),
            (CommandSource::Lab, false),
            (CommandSource::Editor, false),
        ];
        for (source, _) in &sources {
            let order = from(source.clone(), 1, 1, Order::Add(1, 1));
            inbox.take_in(order).unwrap();
        }
        let mut world = world_behind(1, grants);
        let answers = world.step(inbox.next_batch(&[])).answers;

        assert_eq!(answers.len(), sources.len());
        for (source, allowed) in sources {
            let answered = answers.iter().find(|answered| answered.source == source);
            let answer = &answered.unwrap().answer;
            if allowed {
                assert!(matches!(answer, Answer::Applied { .. }), "{source:?}");
            } else {
                let Answer::Refused(refusal) = answer else {
                    panic!("{source:?} was not refused: {answer:?}")
                };
                let permission = COUNTS_WRITE;
                assert_eq!(*refusal, Refusal::NotAllowed { permission });
                assert_eq!(
                    refusal.to_string(),
                    "the permission `counts.write` is missing"
                );
            }
        }
        assert_eq!(world.stores().get(COUNTS).get(form(1)), Some(&13));
    }

    #[test]
    fn a_permission_is_written_with_its_capability_and_its_level() {
        let levels = [Level::Read, Level::Write, Level::Show, Level::Run];
        let shown = levels.map(|level| Permission::new("world", level).to_string());
        assert_eq!(
            shown,
            ["world.read", "world.write", "world.show", "world.run"]
        );
    }
}
