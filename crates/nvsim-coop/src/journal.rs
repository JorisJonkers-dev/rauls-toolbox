// SPDX-License-Identifier: GPL-3.0-only

//! The batches of a session, as every machine keeps them.

use std::collections::{VecDeque, vec_deque};

use nvsim_core::{
    Answered, CommandEnvelope, CommandSource, NotTaken, PeerId, SaveCommand as _, Tick,
};
use nvsim_game::{Command, Simulation};
use nvsim_net::{Batch, Message, Ordered};
use nvsim_save::{
    SaveError, SaveFile, SaveHeader, SaveSection, Section, SectionId, SectionReader, SectionWriter,
    SessionKeys,
};

/// A command alone, as bytes. They are those of a command that waits in a save, with the names of the plugins in it.
struct Alone;

impl SaveSection for Alone {
    type State = Command;
    const ID: SectionId = SectionId::new("command");
    const VERSION: u32 = 1;
    const CAN_START_EMPTY: bool = false;

    fn write(
        command: &Command,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        command.write(keys, out)
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Command, SaveError> {
        // Machines of one session run one program, so the version is always the present one.
        Command::read(CORE, input, keys)
    }
}

/// The version of the section in which commands wait.
const CORE: u32 = <nvsim_core::CoreSection<Command> as SaveSection>::VERSION;

fn empty() -> SaveFile {
    SaveFile::new(SaveHeader {
        plan_digest: [0; nvbase_digest::LEN].into(),
        plugins: Vec::new(),
        tick: 0,
    })
}

/// The bytes of a command for another machine.
pub fn written(command: &Command, keys: SessionKeys<'_>) -> Result<Vec<u8>, SaveError> {
    let mut file = empty();
    file.put::<Alone>(command, &keys)?;
    let section = file.section(&Alone::ID);
    Ok(section.map_or_else(Vec::new, |section| section.body().to_vec()))
}

/// The command that another machine wrote.
pub fn read(bytes: Vec<u8>, keys: SessionKeys<'_>) -> Result<Command, SaveError> {
    let mut file = empty();
    file.insert(Section::new(Alone::ID, Alone::VERSION, bytes));
    let command = file.get::<Alone>(&keys)?;
    Ok(command.expect("the section was put in above"))
}

/// The commands of one tick, closed by the host. Nothing is added to it any more.
#[derive(Debug, Clone, PartialEq)]
pub struct Closed {
    pub tick: Tick,
    /// How many ticks before its tick the host closes a batch now.
    pub delay: u16,
    /// Whose command it is, its number and the command.
    pub commands: Vec<(PeerId, u64, Command)>,
    /// Commands that are in no batch, because their player sent too many.
    pub dropped: Vec<(PeerId, u64)>,
}

impl Closed {
    pub fn read(batch: Batch, keys: SessionKeys<'_>) -> Result<Self, SaveError> {
        let commands = batch.commands.into_iter().map(|ordered| {
            let Ordered { peer, seq, command } = ordered;
            Ok((peer, seq, read(command, keys)?))
        });
        Ok(Self {
            tick: batch.tick,
            delay: batch.delay,
            commands: commands.collect::<Result<_, _>>()?,
            dropped: batch.dropped,
        })
    }

    /// The same as a message, for a machine that was not there when it was closed.
    pub fn to_message(&self, keys: SessionKeys<'_>) -> Result<Message, SaveError> {
        let commands = self.commands.iter().map(|(peer, seq, command)| {
            Ok(Ordered {
                peer: *peer,
                seq: *seq,
                command: written(command, keys)?,
            })
        });
        Ok(Message::Batch(Batch {
            tick: self.tick,
            delay: self.delay,
            commands: commands.collect::<Result<_, _>>()?,
            dropped: self.dropped.clone(),
        }))
    }

    /// Makes the tick of this batch and gives the answers to its commands. The inbox of the simulation puts them in one
    /// order, which is the same on every machine.
    ///
    /// The tick is not made when a command has a number that was there before. No host sends such a batch.
    pub fn make(&self, simulation: &mut Simulation) -> Result<Vec<Answered>, NotTaken> {
        let sim = simulation.sim_mut();
        debug_assert_eq!(sim.next_tick(), self.tick, "a batch is of one tick");
        for (peer, seq, command) in &self.commands {
            sim.queue(CommandEnvelope {
                source: CommandSource::Peer(*peer),
                seq: *seq,
                tick: self.tick,
                command: command.clone(),
            })?;
        }
        let mut answers = Vec::new();
        sim.run(1, |stepped| answers = stepped.report.answers);
        Ok(answers)
    }
}

/// Batches of consecutive ticks.
#[derive(Debug, Default)]
pub struct BatchJournal {
    batches: VecDeque<Closed>,
}

/// A batch that is not the one after the last.
#[derive(Debug, PartialEq, Eq)]
pub struct Gap;

impl BatchJournal {
    /// Adds the batch of the next tick.
    pub fn push(&mut self, batch: Closed) -> Result<(), Gap> {
        if self.last().is_some_and(|last| batch.tick != last.next()) {
            return Err(Gap);
        }
        self.batches.push_back(batch);
        Ok(())
    }

    /// The tick of the last batch.
    pub fn last(&self) -> Option<Tick> {
        self.batches.back().map(|batch| batch.tick)
    }

    /// How many batches are kept.
    pub fn len(&self) -> usize {
        self.batches.len()
    }

    /// The batches after `tick`.
    pub fn after(&self, tick: Tick) -> vec_deque::Iter<'_, Closed> {
        let from = self.batches.partition_point(|batch| batch.tick <= tick);
        self.batches.range(from..)
    }

    /// Forgets the batches up to the end of `tick`.
    pub fn drop_through(&mut self, tick: Tick) {
        let old = self.batches.partition_point(|batch| batch.tick <= tick);
        self.batches.drain(..old);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{id, moved, order};
    use nvsim_world::commands::place;
    use nvsim_world::{Space, WorldCommand};

    fn closed(tick: u64) -> Closed {
        Closed {
            tick: Tick(tick),
            delay: 1,
            commands: Vec::new(),
            dropped: Vec::new(),
        }
    }

    #[test]
    fn a_journal_has_no_gap_and_forgets_what_is_old() {
        let mut journal = BatchJournal::default();
        assert_eq!(journal.last(), None);
        for tick in 7..=10 {
            journal.push(closed(tick)).unwrap();
        }
        for tick in [6, 10, 12] {
            assert_eq!(journal.push(closed(tick)), Err(Gap));
        }
        let ticks = |journal: &BatchJournal, after| {
            let after = journal.after(Tick(after));
            after.map(|batch| batch.tick.0).collect::<Vec<_>>()
        };
        assert_eq!(ticks(&journal, 8), [9, 10]);
        journal.drop_through(Tick(8));
        assert_eq!(ticks(&journal, 0), [9, 10]);
        journal.drop_through(Tick(20));
        assert_eq!(journal.last(), None);
        journal.push(closed(3)).unwrap();
    }

    #[test]
    fn a_command_is_the_same_on_a_machine_with_another_load_order() {
        let (here, there) = (order(&["A.esm", "B.esp"]), order(&["B.esp", "A.esm"]));
        let (here, there) = (SessionKeys::new(&here), SessionKeys::new(&there));
        let bytes = written(&moved(id(0, 0x10), [1.0, f32::INFINITY, -0.5]), here).unwrap();
        let command = read(bytes.clone(), there).unwrap();
        assert_eq!(command, moved(id(1, 0x10), [1.0, f32::INFINITY, -0.5]));
        let mut batch = closed(5);
        batch.commands.push((PeerId(2), 9, command));
        batch.dropped.push((PeerId(1), 3));
        let Ok(Message::Batch(message)) = batch.to_message(there) else {
            panic!("a batch is a message");
        };
        assert_eq!(message.commands[0].command, bytes);
        assert_eq!(Closed::read(message, there), Ok(batch));
        let places = |base, world| -> Command {
            let (space, at) = (Space::World(world), [0.0; 3]);
            WorldCommand::from(place::Command { base, space, at }).into()
        };
        let object = written(&places(id(1, 7), id(0, 9)), here).unwrap();
        assert_eq!(read(object, there).unwrap(), places(id(0, 7), id(1, 9)));
        for end in 0..bytes.len() {
            assert!(read(bytes[..end].to_vec(), there).is_err());
        }
    }
}
