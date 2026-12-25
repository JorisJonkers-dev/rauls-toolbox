// SPDX-License-Identifier: GPL-3.0-only

//! Whether two machines have the same state, shard by shard.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use nvbase_digest::Sha256;
use nvsim_core::{ShardHashes, ShardId, ShardMap, Stores, Tick};
use nvsim_net::{Hashes, Message, ShardName, limits};

use crate::numbers::Numbers;

/// The name of a shard for another machine.
pub fn name_of(shard: ShardId) -> ShardName {
    ShardName {
        store: shard.store.0.to_owned(),
        place: shard.place,
    }
}

/// The shard that another machine named, when there is such a store here.
pub fn shard_of(name: &ShardName, stores: &Stores) -> Option<ShardId> {
    let mut known = stores.ids().chain([ShardId::FORMS.store]);
    let store = known.find(|store| store.0 == name.store)?;
    let place = name.place;
    Some(ShardId { store, place })
}

/// Whether every machine hashes its state after this tick.
pub fn is_compared(tick: Tick, every: NonZeroU32) -> bool {
    tick.0.is_multiple_of(every.get().into())
}

/// The hashes of the host as messages. More shards than the protocol has room for give none, so nobody compares.
pub fn messages(tick: Tick, hashes: &ShardHashes) -> Vec<Message> {
    let shards: Vec<_> = hashes
        .iter()
        .map(|(id, hash)| (name_of(id), *hash))
        .collect();
    let chunks = shards.chunks(limits::SHARDS_PER_MESSAGE);
    let parts = u16::try_from(chunks.len()).unwrap_or(u16::MAX);
    if parts > limits::HASH_PARTS {
        return Vec::new();
    }
    let part = |(part, shards): (u16, &[_])| {
        Message::Hashes(Hashes {
            tick,
            part,
            parts,
            shards: shards.to_vec(),
        })
    };
    (0..parts).zip(chunks).map(part).collect()
}

/// What a comparison says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// Both have the same state.
    Same,
    /// Something differs for the first time. It can be a matter of rounding that goes away by itself.
    Differs,
    /// These shards have to be repaired.
    Repair(BTreeSet<ShardId>),
    /// Too much differs, or something that cannot be taken alone.
    RepairAll,
}

/// A comparison of one tick.
#[derive(Debug, PartialEq, Eq)]
pub struct Compared {
    pub tick: Tick,
    /// The digest of the hashes of this machine.
    pub state: Sha256,
    pub finding: Finding,
}

/// The hashes of the host for one tick, as far as they are here.
#[derive(Debug)]
struct Parts {
    count: u16,
    here: BTreeMap<u16, Vec<(ShardId, Sha256)>>,
}

/// Compares the state of this machine with the host's, each tick once and in the order of the ticks.
///
/// The two hash the same ticks and not at the same time, so the last hashes of both are kept until the others are there.
#[derive(Debug)]
pub struct Compare {
    every: NonZeroU32,
    kept: usize,
    at_once: usize,
    in_a_row: u32,
    ours: BTreeMap<Tick, ShardHashes>,
    theirs: BTreeMap<Tick, Parts>,
    /// Up to the end of this tick nothing is compared any more.
    done: Tick,
    /// What differed in the last comparison.
    suspects: BTreeSet<ShardId>,
    /// How many comparisons in a row found a difference.
    differed: u32,
}

impl Compare {
    pub fn new(every: NonZeroU32, numbers: &Numbers, done: Tick) -> Self {
        Self {
            every,
            kept: numbers.hashes_kept.max(1),
            at_once: numbers.shards_at_once.min(limits::SHARDS_PER_REQUEST),
            in_a_row: numbers.differences_in_a_row,
            ours: BTreeMap::new(),
            theirs: BTreeMap::new(),
            done,
            suspects: BTreeSet::new(),
            differed: 0,
        }
    }

    /// Notes the state after a tick of this machine.
    pub fn made(&mut self, tick: Tick, shards: &ShardMap, stores: &Stores) {
        if tick > self.done && is_compared(tick, self.every) {
            self.ours.insert(tick, shards.hashes(stores));
            keep_newest(&mut self.ours, self.kept);
        }
    }

    /// Notes hashes of the host. Those that no host of this program sends give nothing.
    pub fn heard(&mut self, hashes: &Hashes, stores: &Stores) -> Option<()> {
        if !is_compared(hashes.tick, self.every) {
            return None;
        }
        // They can be late, or come twice.
        if hashes.tick <= self.done {
            return Some(());
        }
        let shards = hashes.shards.iter();
        let shards = shards.map(|(name, hash)| Some((shard_of(name, stores)?, *hash)));
        let shards: Vec<_> = shards.collect::<Option<_>>()?;
        let parts = self.theirs.entry(hashes.tick).or_insert_with(|| Parts {
            count: hashes.parts,
            here: BTreeMap::new(),
        });
        if parts.count != hashes.parts {
            return None;
        }
        parts.here.insert(hashes.part, shards);
        keep_newest(&mut self.theirs, self.kept);
        Some(())
    }

    /// Compares the next tick of which both hashes are here.
    pub fn next(&mut self, shards: &ShardMap) -> Option<Compared> {
        let mut both = self.ours.keys().copied();
        let tick = both.find(|tick| {
            let theirs = self.theirs.get(tick);
            theirs.is_some_and(|parts| parts.here.len() == usize::from(parts.count))
        })?;
        let ours = self.ours.remove(&tick)?;
        let theirs = self.theirs.remove(&tick)?.here.into_values().flatten();
        self.forget(tick);
        let differs = ours.differing(&theirs.collect());
        Some(Compared {
            tick,
            state: ours.digest(),
            finding: self.judge(differs, shards),
        })
    }

    fn judge(&mut self, differs: BTreeSet<ShardId>, shards: &ShardMap) -> Finding {
        let before = std::mem::replace(&mut self.suspects, differs.clone());
        if differs.is_empty() {
            self.differed = 0;
            return Finding::Same;
        }
        self.differed += 1;
        let many = differs.len() > self.at_once;
        // A difference that wanders from shard to shard never is in the same one twice.
        let wanted = if self.differed >= self.in_a_row {
            differs
        } else {
            differs.intersection(&before).copied().collect()
        };
        if wanted.is_empty() {
            Finding::Differs
        } else if many || !wanted.iter().all(|shard| shards.can_take(*shard)) {
            Finding::RepairAll
        } else {
            Finding::Repair(wanted)
        }
    }

    /// Compares nothing up to the end of this tick.
    fn forget(&mut self, tick: Tick) {
        self.done = self.done.max(tick);
        self.ours.retain(|at, _| *at > tick);
        self.theirs.retain(|at, _| *at > tick);
    }

    /// Starts again after a repair at the end of this tick. What this machine had after it is not its state any more.
    pub fn repaired(&mut self, tick: Tick) {
        self.ours.clear();
        self.suspects.clear();
        self.differed = 0;
        self.forget(tick);
    }
}

fn keep_newest<T>(ticks: &mut BTreeMap<Tick, T>, kept: usize) {
    while ticks.len() > kept {
        ticks.pop_first();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shards::shards;
    use nvsim_core::{Place, StoreId};
    use nvsim_world::stores::positions::POSITIONS;

    const EVERY: NonZeroU32 = NonZeroU32::new(10).unwrap();

    fn stores() -> Stores {
        let mut stores = Stores::new();
        stores.add(POSITIONS).unwrap();
        stores
    }

    fn cell(x: i32) -> ShardId {
        let place = Place::Cell { x, y: 0 };
        ShardId {
            store: POSITIONS.id(),
            place,
        }
    }

    /// The hashes in which these shards differ from the others.
    fn hashes(differs: &[ShardId]) -> ShardHashes {
        let all = (0..12).map(cell).chain([ShardId::FORMS]);
        all.map(|shard| (shard, [u8::from(differs.contains(&shard)); 32].into()))
            .collect()
    }

    fn compare(numbers: &Numbers) -> Compare {
        Compare::new(EVERY, numbers, Tick(0))
    }

    /// What the comparisons of consecutive ticks say.
    fn findings(numbers: &Numbers, differing: &[&[ShardId]]) -> Vec<Finding> {
        let (mut compare, stores, shards) = (compare(numbers), stores(), shards());
        let mut findings = Vec::new();
        for (tick, differs) in (1..).zip(differing) {
            let tick = Tick(tick * 10);
            compare.ours.insert(tick, hashes(&[]));
            for message in messages(tick, &hashes(differs)) {
                let Message::Hashes(hashes) = message else {
                    panic!("{message:?}");
                };
                compare.heard(&hashes, &stores).unwrap();
            }
            let compared = compare.next(&shards).unwrap();
            assert_eq!(compared.tick, tick);
            assert_eq!(compared.state, hashes(&[]).digest());
            findings.push(compared.finding);
        }
        findings
    }

    #[test]
    fn the_second_difference_in_a_shard_asks_for_that_shard() {
        let numbers = Numbers::default();
        let (one, two, three) = (cell(1), cell(2), cell(3));
        let found = findings(&numbers, &[&[one], &[], &[one], &[two, one]]);
        let expected = [
            Finding::Differs,
            Finding::Same,
            Finding::Differs,
            Finding::Repair([one].into()),
        ];
        assert_eq!(found, expected);
        // It is never in the same place, and it does not go away either.
        let wanders = findings(&numbers, &[&[one], &[two], &[one], &[three]]);
        assert_eq!(wanders[2], Finding::Differs);
        assert_eq!(wanders[3], Finding::Repair([three].into()));
    }

    #[test]
    fn too_much_at_once_or_what_cannot_be_taken_alone_asks_for_everything() {
        let numbers = Numbers {
            shards_at_once: 3,
            ..Numbers::default()
        };
        let many: Vec<_> = (0..4).map(cell).collect();
        let last = |differs: &[ShardId]| findings(&numbers, &[differs, differs]).pop().unwrap();
        assert_eq!(last(&many), Finding::RepairAll);
        assert_eq!(
            last(&many[..3]),
            Finding::Repair(many[..3].iter().copied().collect())
        );
        assert_eq!(last(&[cell(0), ShardId::FORMS]), Finding::RepairAll);
    }

    #[test]
    fn hashes_wait_for_each_other_and_for_their_parts() {
        let numbers = Numbers {
            hashes_kept: 2,
            ..Numbers::default()
        };
        let (mut compare, stores, shards) = (compare(&numbers), stores(), shards());
        let part = |tick, part, shards| Hashes {
            tick: Tick(tick),
            part,
            parts: 2,
            shards,
        };
        let forms = shards.hashes(&stores);
        let named = |hashes: &ShardHashes| -> Vec<_> {
            hashes
                .iter()
                .map(|(id, hash)| (name_of(id), *hash))
                .collect()
        };
        compare.heard(&part(20, 1, vec![]), &stores).unwrap();
        for tick in 9..=20 {
            compare.made(Tick(tick), &shards, &stores);
        }
        assert_eq!(compare.next(&shards), None);
        compare.heard(&part(20, 0, named(&forms)), &stores).unwrap();
        let compared = Compared {
            tick: Tick(20),
            state: forms.digest(),
            finding: Finding::Same,
        };
        assert_eq!(compare.next(&shards), Some(compared));
        // The tick 10 is older, so nobody asks for it again. What comes twice is not compared twice.
        assert_eq!(compare.next(&shards), None);
        compare.heard(&part(20, 0, vec![]), &stores).unwrap();
        compare.heard(&part(10, 0, vec![]), &stores).unwrap();
        assert!(compare.theirs.is_empty() && compare.ours.is_empty());
        // Only so many are kept, whatever the host sends.
        for tick in 3..90 {
            compare.heard(&part(tick * 10, 0, vec![]), &stores).unwrap();
            compare.made(Tick(tick * 10), &shards, &stores);
        }
        assert_eq!((compare.theirs.len(), compare.ours.len()), (2, 2));
    }

    #[test]
    fn hashes_that_no_host_sends_are_refused() {
        let (mut compare, stores) = (compare(&Numbers::default()), stores());
        let good = Hashes {
            tick: Tick(10),
            part: 0,
            parts: 2,
            shards: vec![(name_of(cell(1)), [0; 32].into())],
        };
        assert_eq!(compare.heard(&good, &stores), Some(()));
        let unknown = ShardId::whole(StoreId("nobody"));
        let bad = [
            Hashes {
                tick: Tick(11),
                ..good.clone()
            },
            Hashes {
                parts: 3,
                ..good.clone()
            },
            Hashes {
                shards: vec![(name_of(unknown), [0; 32].into())],
                ..good
            },
        ];
        for hashes in bad {
            assert_eq!(compare.heard(&hashes, &stores), None);
        }
    }

    #[test]
    fn many_shards_travel_in_parts() {
        let shard = |x| (cell(x), Sha256::from([7; 32]));
        let count = |shards: i32| {
            let messages = messages(Tick(10), &(0..shards).map(shard).collect());
            for message in &messages {
                message.to_bytes().unwrap();
            }
            messages.len()
        };
        assert_eq!([count(1), count(1024), count(1025)], [1, 1, 2]);
        assert_eq!([count(1024 * 64), count(1024 * 64 + 1)], [64, 0]);
    }
}
