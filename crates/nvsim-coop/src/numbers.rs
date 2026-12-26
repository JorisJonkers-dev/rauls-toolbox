// SPDX-License-Identifier: GPL-3.0-only

//! Every number that a session is tuned with.

use std::num::NonZeroU32;
use std::time::Duration;

/// The numbers of a session. All of them are first guesses of this engine that nobody has measured yet, and they stand
/// here together so that a measurement changes one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numbers {
    /// The most ticks between closing a batch and making its tick. The host takes fewer when the slowest link allows it.
    pub max_delay: u16,
    /// How long a machine may stay behind, or say nothing, before the session goes on without it.
    pub drop_after: Duration,
    /// How many players there can be, the one at the host included.
    pub max_peers: u8,
    /// Every machine hashes its state in each tick whose number is a multiple of this.
    pub hash_every: NonZeroU32,
    /// How many ticks with hashes are kept until the hashes of the other side are there.
    pub hashes_kept: usize,
    /// How many shards can be repaired one by one. When more differ, the whole state is copied.
    pub shards_at_once: usize,
    /// After how many comparisons in a row that found a difference everything that differs is repaired, also when it is
    /// never the same shard.
    pub differences_in_a_row: u32,
    /// After how many repairs of one shard everything in the same place is repaired with it.
    pub repairs_of_a_shard: u32,
    /// How many bytes of a copy wait for the link at once.
    pub copy_ahead: usize,
    /// How many commands of one player can wait for a batch, wishes to move not counted. Those over that are dropped.
    pub commands_waiting: usize,
    /// How many wishes to move of one player can wait, that of the next batch counted. With more, the oldest is skipped.
    /// It is never more than `max_delay`. The README says why it is a quarter of a second.
    pub wishes_waiting: usize,
    /// For how many ticks one more wish than needed has to wait until one is skipped. After a fifth of that time the next
    /// one is, so this keeps up with a clock that is 1.6 percent fast.
    pub unneeded_after: u32,
    /// How many dropped commands of one player can wait until a batch names them. Who sends more is out.
    pub dropped_waiting: usize,
    /// How many batches a machine keeps: those whose tick it has not made, and those after its last checkpoint. With more
    /// it gives up.
    pub batches_kept: usize,
    /// After how many ticks a machine makes a save to which it can go back when the host is gone. A quarter of
    /// `batches_kept` is the most that counts.
    pub checkpoint_every: u64,
    /// After how many ticks a machine says how far it is, when no command says it.
    pub report_every: u64,
    /// How many ticks a machine may be away from the host, as far as the host knows, before it counts as behind. That
    /// is more than twice the time of a message.
    pub behind: u64,
    /// The most ticks that a machine makes in one call to catch up.
    pub catch_up: u32,
    /// How much of the time between two calls counts when a machine waits for another one. Of a longer time only this
    /// much does: this machine slept then, and that is not the fault of the others.
    pub longest_pause: Duration,
    /// How long a newcomer can take to read the rules and to agree.
    pub knocking: Duration,
    /// How many newcomers can read the rules at the same time.
    pub links_without_a_player: usize,
    /// How long a newcomer that agreed can take until it plays.
    pub arriving_at_most: Duration,
    /// How many copies of the state a newcomer gets before the host gives up.
    pub copies_at_most: u32,
    /// After how many ticks a copy for a newcomer that is not sent yet is too old, so that a newer one takes its place.
    /// It is less than `batches_kept`, because the newcomer keeps the batches after it.
    pub copy_too_old: u64,
}

impl Default for Numbers {
    fn default() -> Self {
        Self {
            max_delay: 30,
            drop_after: Duration::from_secs(10),
            max_peers: 4,
            hash_every: NonZeroU32::MIN.saturating_add(14),
            hashes_kept: 16,
            shards_at_once: 16,
            differences_in_a_row: 4,
            repairs_of_a_shard: 3,
            copy_ahead: 128 * 1024,
            commands_waiting: 64,
            wishes_waiting: 15,
            unneeded_after: 300,
            dropped_waiting: 4096,
            batches_kept: 7200,
            checkpoint_every: 1800,
            report_every: 10,
            behind: 90,
            catch_up: 8,
            longest_pause: Duration::from_secs(1),
            knocking: Duration::from_mins(3),
            links_without_a_player: 16,
            arriving_at_most: Duration::from_mins(5),
            copies_at_most: 4,
            copy_too_old: 3600,
        }
    }
}
