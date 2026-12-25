// SPDX-License-Identifier: GPL-3.0-only

//! The repair of a peer: what it asked for, and what came.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use nvsim_core::{RepairReport, ShardId, Tick};
use nvsim_net::{Copied, Piece, limits};

use crate::copy::Arriving;

/// A repair that was made, for the run log. Its text is one line.
///
/// Repairs are for what slips through. A session with many of them has a fault that somebody should find.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repair {
    /// How many there were in this session, this one included.
    pub number: u64,
    /// After which tick the state was put right.
    pub tick: Tick,
    /// What was put right.
    pub what: Repaired,
}

/// What a repair put right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Repaired {
    /// The whole state.
    Whole,
    /// Some shards.
    Shards {
        /// Each shard, and how often it was repaired in this session.
        shards: BTreeMap<ShardId, u32>,
        /// How many values were wrong or missing.
        written: usize,
        /// How many values had to go.
        removed: usize,
    },
}

impl fmt::Display for Repair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "repair {} after tick {}: ", self.number, self.tick)?;
        match &self.what {
            Repaired::Whole => f.write_str("the whole state"),
            Repaired::Shards {
                shards,
                written,
                removed,
            } => {
                write!(f, "{written} values written and {removed} removed in ")?;
                for (at, (shard, times)) in shards.iter().enumerate() {
                    let comma = if at == 0 { "" } else { ", " };
                    write!(f, "{comma}{shard}")?;
                    if *times > 1 {
                        write!(f, " (repaired {times} times)")?;
                    }
                }
                Ok(())
            }
        }
    }
}

/// A copy that is whole.
#[derive(Debug)]
pub enum Come {
    /// The whole state at the end of this tick, as a save.
    Whole(Tick, Vec<u8>),
    /// These shards, as a snapshot.
    Shards(BTreeSet<ShardId>, Vec<u8>),
}

/// The repairs of one machine.
#[derive(Debug, Default)]
pub struct Mend {
    asked: Option<Asked>,
    /// The number of the last copy that was used, or that nobody waits for any more.
    last_copy: u32,
    number: u64,
    times: BTreeMap<ShardId, u32>,
}

#[derive(Debug)]
struct Asked {
    after: Tick,
    /// The shards, or nothing for the whole state.
    shards: Option<BTreeSet<ShardId>>,
    arriving: Option<Arriving>,
}

impl Mend {
    /// Whether something was asked for that has not come.
    pub const fn waits(&self) -> bool {
        self.asked.is_some()
    }

    /// Notes that these shards were asked for, or the whole state, as they are after this tick or a later one.
    pub fn ask(&mut self, after: Tick, shards: Option<BTreeSet<ShardId>>) {
        self.asked = Some(Asked {
            after,
            shards,
            arriving: None,
        });
    }

    /// The shards to ask for. When one of them was repaired again and again, everything that is in the same place comes
    /// with it, because what makes it wrong is likely to be near. More than one request can name give nothing.
    pub fn widened(
        &self,
        wanted: BTreeSet<ShardId>,
        again: u32,
        near: impl Iterator<Item = ShardId>,
    ) -> Option<BTreeSet<ShardId>> {
        let often = |shard: &&ShardId| self.times.get(shard).is_some_and(|times| *times >= again);
        let places: BTreeSet<_> = wanted
            .iter()
            .filter(often)
            .map(|shard| shard.place)
            .collect();
        let mut wanted = wanted;
        wanted.extend(near.filter(|shard| places.contains(&shard.place)));
        Some(wanted).filter(|wanted| wanted.len() <= limits::SHARDS_PER_REQUEST)
    }

    /// Takes a piece. One that nobody asked for gives nothing.
    pub fn take(&mut self, piece: Piece) -> Option<()> {
        if piece.copy <= self.last_copy {
            return Some(());
        }
        let asked = self.asked.as_mut()?;
        let whole = piece.of == Copied::Whole;
        if piece.tick < asked.after || whole != asked.shards.is_none() {
            return None;
        }
        Arriving::take(&mut asked.arriving, piece)
    }

    /// The tick at whose end this machine has to wait for shards. While it waits for the whole state it can go on.
    pub fn stops_at(&self) -> Option<Tick> {
        let asked = self.asked.as_ref()?;
        asked.shards.as_ref()?;
        let known = asked.arriving.as_ref().map(Arriving::tick);
        Some(known.unwrap_or(asked.after))
    }

    /// The batches after this tick are needed again, when the whole state comes.
    pub fn needs_after(&self) -> Option<Tick> {
        let asked = self.asked.as_ref().filter(|asked| asked.shards.is_none())?;
        let known = asked.arriving.as_ref().map(Arriving::tick);
        Some(known.unwrap_or(asked.after))
    }

    /// Nobody waits for a copy any more.
    pub fn forget(&mut self) {
        self.asked = None;
    }

    /// The copy, when all of it is there and this machine has made its tick.
    pub fn ready(&mut self, made: Tick) -> Option<Come> {
        let arriving = self.asked.as_ref()?.arriving.as_ref()?;
        if !arriving.is_whole() || made < arriving.tick() {
            return None;
        }
        let asked = self.asked.take()?;
        let arrived = asked.arriving?;
        let tick = arrived.tick();
        self.last_copy = arrived.copy();
        let bytes = arrived.into_bytes();
        Some(match asked.shards {
            Some(shards) => Come::Shards(shards, bytes),
            None => Come::Whole(tick, bytes),
        })
    }

    /// Counts a repair of the whole state.
    pub fn mended_all(&mut self, tick: Tick) -> Repair {
        self.number += 1;
        Repair {
            number: self.number,
            tick,
            what: Repaired::Whole,
        }
    }

    /// Counts a repair of these shards.
    pub fn mended(
        &mut self,
        tick: Tick,
        shards: BTreeSet<ShardId>,
        report: RepairReport,
    ) -> Repair {
        self.number += 1;
        let count = |shard| {
            let times = self.times.entry(shard).or_insert(0);
            *times += 1;
            (shard, *times)
        };
        Repair {
            number: self.number,
            tick,
            what: Repaired::Shards {
                shards: shards.into_iter().map(count).collect(),
                written: report.written,
                removed: report.removed,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvsim_core::{Place, StoreId};

    fn shard(store: &'static str, x: i32) -> ShardId {
        let (store, place) = (StoreId(store), Place::Cell { x, y: 0 });
        ShardId { store, place }
    }

    #[test]
    fn a_shard_that_was_repaired_often_brings_all_that_is_in_its_place() {
        let mut mend = Mend::default();
        let near = || [shard("a", 1), shard("b", 1), shard("b", 2)].into_iter();
        let wanted = || BTreeSet::from([shard("a", 1)]);
        for _ in 0..2 {
            assert_eq!(mend.widened(wanted(), 2, near()), Some(wanted()));
            mend.mended(Tick(1), wanted(), RepairReport::default());
        }
        let both = [shard("a", 1), shard("b", 1)].into();
        assert_eq!(mend.widened(wanted(), 2, near()), Some(both));
        let many = (0..100).map(|x| shard("a", x)).collect();
        assert_eq!(mend.widened(many, 2, near()), None);
    }

    #[test]
    fn a_machine_takes_only_what_it_asked_for() {
        let piece = |copy, of, tick| Piece {
            copy,
            of,
            tick: Tick(tick),
            index: 0,
            count: 1,
            bytes: vec![copy.to_le_bytes()[0]],
        };
        let mut mend = Mend::default();
        assert_eq!(mend.take(piece(1, Copied::Shards, 9)), None);
        let shards = BTreeSet::from([shard("a", 1)]);
        mend.ask(Tick(8), Some(shards.clone()));
        assert_eq!((mend.stops_at(), mend.needs_after()), (Some(Tick(8)), None));
        assert_eq!(mend.take(piece(1, Copied::Whole, 9)), None);
        assert_eq!(mend.take(piece(1, Copied::Shards, 7)), None);
        mend.take(piece(1, Copied::Shards, 9)).unwrap();
        // The host was past the tick already, so this machine goes there first.
        assert_eq!(mend.stops_at(), Some(Tick(9)));
        assert!(mend.ready(Tick(8)).is_none());
        let come = mend.ready(Tick(9));
        assert!(matches!(come, Some(Come::Shards(of, bytes)) if of == shards && bytes == [1]));
        assert!(!mend.waits());

        mend.ask(Tick(20), None);
        assert_eq!(
            (mend.stops_at(), mend.needs_after()),
            (None, Some(Tick(20)))
        );
        // The end of the copy before this one is late.
        mend.take(piece(1, Copied::Shards, 9)).unwrap();
        mend.take(piece(2, Copied::Whole, 21)).unwrap();
        let come = mend.ready(Tick(30));
        assert!(matches!(come, Some(Come::Whole(Tick(21), bytes)) if bytes == [2]));

        // Nobody knows the tick of the copy before its first piece is here.
        mend.ask(Tick(40), None);
        mend.take(piece(3, Copied::Whole, 45)).unwrap();
        assert_eq!(mend.needs_after(), Some(Tick(45)));
        mend.forget();
        assert_eq!((mend.waits(), mend.needs_after()), (false, None));
    }
}
