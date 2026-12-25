// SPDX-License-Identifier: GPL-3.0-only

//! How a mod gets the data that it kept, before the first tick of a game.

use nvsim_core::{Answer, Answered, CommandEnvelope};
use nvsim_moddata::commands::open;
use nvsim_moddata::{CameFrom, ModData, ModDataCommand};

use crate::host::CodeModHost;
use crate::loaded::Disabled;

/// Where a mod stands with its data in this game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataState {
    /// It declares none.
    None,
    /// It declares some, and nobody opened it yet. The mod is not called.
    Waits,
    /// The command with this number opens it. It is the first one of the next tick.
    Sent(u64),
    /// The mod has it.
    Open,
}

impl<C: From<ModDataCommand>> CodeModHost<C> {
    /// Gives every mod that declares data its own, from what is kept in the game. This is done
    /// once for a new game and after every load, after [`CodeModHost::go_on_from`] and before
    /// [`CodeModHost::begin`] of the first tick.
    ///
    /// The commands have to be queued before that tick is made. A mod whose data does not fit it is
    /// disabled, with those that need it, and the data stays as it is.
    #[must_use]
    pub fn open_data(&mut self, kept: &ModData) -> Vec<CommandEnvelope<C>> {
        let mut commands = Vec::new();
        for at in 0..self.mods.len() {
            let loaded = &self.mods[at];
            let manifest = &loaded.manifest;
            let Some(schema) = manifest.data.clone().filter(|_| loaded.waits_for_data()) else {
                continue;
            };
            let command = open::Command {
                schema,
                came_from: CameFrom {
                    source: loaded.came_from.clone(),
                    version: manifest.version.to_string(),
                },
                limits: self.limits.data,
                instead: None,
            };
            if let Err(problem) = command.check(&manifest.id, kept) {
                self.disable(at, Disabled::Data(problem.to_string()));
                continue;
            }
            commands.push(self.opening(at, command));
        }
        commands
    }

    /// The envelope for the command that opens the data of this mod.
    fn opening(&mut self, at: usize, command: open::Command) -> CommandEnvelope<C> {
        let tick = self.now.next();
        let loaded = &mut self.mods[at];
        let seq = loaded.next_seq();
        loaded.data = DataState::Sent(seq);
        CommandEnvelope {
            source: loaded.source(),
            seq,
            tick,
            command: ModDataCommand::from(command).into(),
        }
    }
}

impl<C> CodeModHost<C> {
    /// Looks for the answer to the command that opened the data of this mod. The mod did not send
    /// it, so it is not told. When it was refused the mod is disabled.
    pub(crate) fn data_opened(&mut self, at: usize, answers: &[Answered]) {
        let loaded = &mut self.mods[at];
        let DataState::Sent(seq) = loaded.data else {
            return;
        };
        let source = loaded.source();
        let mut answers = answers.iter();
        let answer = answers.find(|answered| answered.seq == seq && answered.source == source);
        let why = match answer.map(|answered| &answered.answer) {
            None => return,
            Some(Answer::Applied { .. }) => {
                loaded.data = DataState::Open;
                return;
            }
            Some(Answer::Refused(refusal)) => refusal.to_string(),
            Some(Answer::Dropped) => "too many commands came before it".to_owned(),
        };
        self.disable(at, Disabled::Data(why));
    }
}
