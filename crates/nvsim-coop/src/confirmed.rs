// SPDX-License-Identifier: GPL-3.0-only

//! The last state of a machine that is known to be the host's, for when the host is gone.

use std::collections::BTreeMap;

use nvsim_core::{ShardMap, ShardSnapshot, Tick};
use nvsim_game::Simulation;
use nvsim_save::SaveFile;

use crate::journal::BatchJournal;

/// What a machine needs to go back to the last tick that is confirmed: it made the tick, and its hashes were those of the
/// host.
///
/// A save of every such tick would be much, so there is one now and then, and everything that came after it is kept: the
/// batches, which are in the journal, and the shards of repairs. Together they give each later tick again.
#[derive(Debug, Default)]
pub struct Confirmed {
    /// A state that is right. It is a copy of the host's or a save of a tick that was compared.
    checkpoint: Option<SaveFile>,
    /// A save that takes the place of the checkpoint when its tick is confirmed.
    candidate: Option<SaveFile>,
    /// The last tick that is confirmed.
    tick: Tick,
    /// What was put into the state after the checkpoint, and after which tick.
    repairs: BTreeMap<Tick, ShardSnapshot>,
}

impl Confirmed {
    /// The tick of the checkpoint. The batches after it are needed.
    pub fn checkpoint(&self) -> Option<Tick> {
        let checkpoint = self.checkpoint.as_ref();
        checkpoint.map(|save| Tick(save.header.tick))
    }

    /// The last tick that is confirmed.
    pub fn tick(&self) -> Option<Tick> {
        self.checkpoint.is_some().then_some(self.tick)
    }

    /// The whole state of the host is here, which nobody has to compare.
    pub fn copied(&mut self, save: SaveFile) {
        *self = Self {
            tick: Tick(save.header.tick),
            checkpoint: Some(save),
            ..Self::default()
        };
    }

    /// A tick was made that will be compared. After so many ticks since the last checkpoint its state is worth a save.
    pub fn made(&mut self, tick: Tick, every: u64, save: impl FnOnce() -> Option<SaveFile>) {
        let last = self.checkpoint();
        let due = last.is_some_and(|last| tick.0 >= last.0 + every);
        if due && self.candidate.is_none() {
            self.candidate = save();
        }
    }

    /// A tick was compared. The ticks before it are not any more.
    pub fn compared(&mut self, tick: Tick, same: bool) {
        if same {
            self.tick = tick;
        }
        let tried = self.candidate.take_if(|save| save.header.tick <= tick.0);
        // That a later tick is right says nothing sure about this one, so another save has to be made then.
        if let Some(save) = tried
            && same
            && save.header.tick == tick.0
        {
            self.checkpoint = Some(save);
            self.repairs.retain(|repaired, _| *repaired > tick);
        }
    }

    /// Shards of the host were put in after this tick. What this machine had before that is not compared any more.
    pub fn repaired(&mut self, tick: Tick, snapshot: ShardSnapshot) {
        self.candidate = None;
        self.repairs.insert(tick, snapshot);
    }

    /// Takes the simulation back to the last tick that is confirmed. Nothing when no state of the host was here.
    pub fn go_back(
        self,
        simulation: &mut Simulation,
        journal: &BatchJournal,
        shards: &ShardMap,
    ) -> Option<()> {
        let from = self.checkpoint()?;
        simulation.join(self.checkpoint?).ok()?;
        let batches = journal.after(from);
        for batch in batches.take_while(|batch| batch.tick <= self.tick) {
            batch.make(simulation).ok()?;
            if let Some(snapshot) = self.repairs.get(&batch.tick) {
                simulation.repair(shards, snapshot).ok()?;
            }
        }
        (simulation.sim().world().tick() == self.tick).then_some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::game;

    fn save(tick: u64) -> SaveFile {
        let mut save = game(Vec::new()).save().unwrap();
        save.header.tick = tick;
        save
    }

    #[test]
    fn a_save_counts_from_the_comparison_of_its_own_tick_on() {
        let mut confirmed = Confirmed::default();
        assert_eq!((confirmed.tick(), confirmed.checkpoint()), (None, None));
        confirmed.made(Tick(500), 0, || panic!("there is no state of the host yet"));
        confirmed.copied(save(100));
        let ticks = |confirmed: &Confirmed| {
            let both = (confirmed.tick(), confirmed.checkpoint());
            (both.0.unwrap().0, both.1.unwrap().0)
        };
        assert_eq!(ticks(&confirmed), (100, 100));
        confirmed.made(Tick(129), 30, || panic!("it is too early"));
        confirmed.made(Tick(130), 30, || Some(save(130)));
        confirmed.made(Tick(145), 30, || panic!("the last one was not compared"));
        confirmed.compared(Tick(115), true);
        assert_eq!(ticks(&confirmed), (115, 100));
        // The hashes of the host for the tick 130 were lost.
        confirmed.compared(Tick(145), true);
        assert_eq!(ticks(&confirmed), (145, 100));
        confirmed.made(Tick(160), 30, || Some(save(160)));
        confirmed.compared(Tick(160), false);
        assert_eq!(ticks(&confirmed), (145, 100));
        confirmed.made(Tick(175), 30, || Some(save(175)));
        confirmed.compared(Tick(175), true);
        assert_eq!(ticks(&confirmed), (175, 175));
    }

    #[test]
    fn a_repair_is_kept_until_a_save_has_it() {
        let shards = crate::shards::shards();
        let host = game(Vec::new());
        let stores = host.sim().world().stores();
        let snapshot = || {
            let shards = shards.take(stores, Tick(0), &[].into(), &host.keys());
            shards.unwrap()
        };
        let mut confirmed = Confirmed::default();
        confirmed.copied(save(100));
        confirmed.made(Tick(130), 30, || Some(save(130)));
        confirmed.repaired(Tick(131), snapshot());
        assert_eq!(confirmed.repairs.len(), 1);
        // The save of the tick 130 is one of a wrong state, so the next tick gets one.
        confirmed.made(Tick(145), 30, || Some(save(145)));
        confirmed.compared(Tick(145), true);
        assert_eq!(confirmed.checkpoint(), Some(Tick(145)));
        assert!(confirmed.repairs.is_empty());
    }
}
