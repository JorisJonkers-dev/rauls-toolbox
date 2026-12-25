// SPDX-License-Identifier: GPL-3.0-only

//! What stages have started and nobody has done yet.

use std::collections::VecDeque;

use nvdata_resolve::FormId;
use nvsim_core::{Change, HashState, Start, StateHash, Store, StoreKey};

/// A stage whose entries are being taken one after the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Due {
    /// The quest.
    pub quest: FormId,
    /// Its stage.
    pub stage: i16,
    /// The place of the entry that is next.
    pub entry: u32,
    /// The player whose action led to it.
    pub acting: Option<FormId>,
    /// How many stages led to this one, each set by the script of the one before.
    pub depth: u32,
}

impl HashState for Due {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.quest);
        hash.put(&self.stage);
        hash.put(&self.entry);
        hash.put(&self.acting);
        hash.put(&self.depth);
    }
}

/// The stages that wait, in the order in which they were reached.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Waiting {
    /// The stages.
    pub stages: VecDeque<Due>,
    /// The depth of the stage whose script runs right now. It is 0 at the end of every tick.
    pub(crate) running: u32,
}

impl HashState for Waiting {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.len(self.stages.len());
        for due in &self.stages {
            hash.put(due);
        }
    }
}

/// What waits. It belongs to no quest alone, so the store has at most one value, under [`HOME`].
pub const WAITING: StoreKey<Waiting> = StoreKey::new("quests.waiting");

/// The id under which the one value stands. No form has it.
pub const HOME: FormId = FormId::MAX;

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(WAITING, []);
}

/// What waits, when something does.
pub(crate) fn waiting(store: &Store<Waiting>) -> Option<&Waiting> {
    store.get(HOME)
}

/// Changes what waits. Nothing is kept when nothing waits.
pub(crate) fn with_waiting<E, T>(
    change: &mut Change<'_, E>,
    does: impl FnOnce(&mut Waiting) -> T,
) -> T {
    let mut store = change.write(WAITING);
    let mut waiting = store.remove(HOME).unwrap_or_default();
    let answer = does(&mut waiting);
    if waiting != Waiting::default() {
        store.insert(HOME, waiting);
    }
    answer
}
