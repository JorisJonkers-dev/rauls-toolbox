// SPDX-License-Identifier: GPL-3.0-only

//! The commands that wait for a batch, and which of them the next one has.
//!
//! A machine sends a wish to move for each of its ticks, and a link can deliver several at once. A batch has one wish of
//! a player, so that the host does in one tick what the player did in one. The numbers of the commands of a player rise
//! from batch to batch, so whatever they sent after a wish that waits, waits too.
//!
//! How many wishes wait is what the link needs, and nobody has to say it beforehand: a batch without a wish of a player
//! leaves one more to do later. What was not needed for some time is skipped. Everything counts batches and no time, so
//! the same messages always give the same batches. The rule and its numbers are in the README.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use nvsim_actors::ActorCommand;
use nvsim_actors::commands::steer;
use nvsim_core::{PeerId, Tick};
use nvsim_game::Command;
use nvsim_net::limits;

/// How many bytes a command takes in a batch beside its own: the player, the number and the length.
const AROUND_A_COMMAND: usize = 2 + 8 + 4;

/// How many bytes the commands of a batch can have, so that the rest of it fits as well: its head and every dropped
/// command.
const BATCH_BYTES: usize = limits::MESSAGE_BYTES - 64 - limits::DROPPED_PER_BATCH * (2 + 8);

/// How many stretches of batches a [`Line`] remembers. One wish can be skipped after each of them.
const STRETCHES: usize = 5;

/// From which time on within one stretch wishes that come too late are kept, also while the body moves.
const OFTEN: u32 = 3;

/// A command that waits for a batch.
#[derive(Debug, PartialEq)]
pub struct Open {
    pub peer: PeerId,
    pub seq: u64,
    /// The last tick that the machine of the player had made when it sent this.
    pub made: Tick,
    pub command: Command,
    pub bytes: Vec<u8>,
}

impl Open {
    /// What the player wants, when it is a wish to move.
    pub const fn wish(&self) -> Option<&steer::Command> {
        match &self.command {
            Command::Actors(ActorCommand::Steer(wish)) => Some(wish),
            _ => None,
        }
    }
}

/// How many commands can wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Most {
    /// Commands of one player that are no wishes.
    pub commands: usize,
    /// Wishes of one player, that of the next batch counted.
    pub wishes: usize,
    /// For how many batches a wish that waits can be too many before it is skipped.
    pub unneeded: u32,
}

/// A command that is in no batch, so that somebody tells its player.
pub type Dropped = (PeerId, u64);

/// Everything that waits, of all players.
#[derive(Debug, Default)]
pub struct Waiting {
    /// In the order in which it came.
    open: VecDeque<Open>,
    /// Of everybody who has wished something since they came, or since the world went on.
    lines: BTreeMap<PeerId, Line>,
    /// Whether the world rests, as in a conversation.
    rests: bool,
    /// The tick after the last one in which it did. A wish from before that is not done.
    counts_from: Tick,
}

/// The wishes of one player as the last batches saw them.
#[derive(Debug, Default)]
struct Line {
    /// Whether the body moves with the wish that was done last.
    moves: bool,
    /// How many batches had no wish since then. The simulation let the last one go on in their ticks.
    missed: usize,
    /// How often that has happened in the present stretch.
    times: u32,
    /// How many batches the present stretch has, and the fewest wishes that were left after one of them.
    batches: u32,
    fewest: Option<usize>,
    /// The same of the stretches before it.
    before: [usize; STRETCHES],
    /// Whether one wish has waited for nothing.
    one_too_many: bool,
}

impl Waiting {
    /// Takes in a command that no player sent as one of theirs, so none is too many.
    pub fn push(&mut self, command: Open) {
        self.open.push_back(command);
    }

    /// Takes in a command of a player. When too many wait, one is dropped: of the wishes an old one, because the newest says
    /// best what the player wants, and of the others the new one. A wish from a rest is dropped as well.
    pub fn add(&mut self, command: Open, most: Most) -> Option<Dropped> {
        let (peer, seq, is_wish) = (command.peer, command.seq, command.wish().is_some());
        if is_wish && command.made < self.counts_from {
            return Some((peer, seq));
        }
        let of_player = self.open.iter().filter(|open| open.peer == peer);
        let waiting = of_player.filter(|open| open.wish().is_some() == is_wish);
        let waiting = waiting.count();
        if !is_wish && waiting >= most.commands {
            return Some((peer, seq));
        }
        self.open.push_back(command);
        if is_wish {
            self.lines.entry(peer).or_default();
        }
        if !is_wish || waiting < most.wishes {
            return None;
        }
        self.skip(peer).or_else(|| self.skip_where(peer, |_| true))
    }

    /// Skips the oldest wish of this player that is no jump. One tick more or less of a way is hardly seen, and a jump that
    /// does not happen is.
    fn skip(&mut self, peer: PeerId) -> Option<Dropped> {
        self.skip_where(peer, |wish| !wish.jump)
    }

    /// Skips the oldest wish of this player that is so, and never the newest one: that is what the player wants now, and
    /// not every program sends another one soon.
    fn skip_where(&mut self, peer: PeerId, is_so: fn(&steer::Command) -> bool) -> Option<Dropped> {
        let is_wish = |open: &Open| open.peer == peer && open.wish().is_some();
        let newest = self.open.iter().rposition(is_wish)?;
        let is_it = |open: &Open| open.peer == peer && open.wish().is_some_and(is_so);
        let place = self.open.iter().take(newest).position(is_it)?;
        let skipped = self.open.remove(place)?;
        Some((peer, skipped.seq))
    }

    /// The commands of the next batch, and the wishes that are skipped for it. What does not fit waits for the one after it.
    pub fn close(&mut self, most: Most) -> (Vec<Open>, Vec<Dropped>) {
        let mut skipped = Vec::new();
        let mut peers: Vec<_> = self.lines.keys().copied().collect();
        if self.rests {
            // Nobody is late, because nobody moves.
            peers.clear();
        }
        for peer in &peers {
            let is_there = self.wishes_of(*peer) > 0;
            if let Some(line) = self.lines.get_mut(peer).filter(|_| is_there) {
                let late = line.late(most.wishes);
                skipped.extend((0..late).map_while(|_| self.skip(*peer)));
            }
        }
        let (batch, moves) = self.draw();
        for peer in peers {
            let left = self.wishes_of(peer);
            if let Some(line) = self.lines.get_mut(&peer) {
                line.closed(moves.get(&peer).copied(), left, most.unneeded);
            }
        }
        (batch, skipped)
    }

    fn wishes_of(&self, peer: PeerId) -> usize {
        let wishes = self.open.iter().filter(|open| open.wish().is_some());
        wishes.filter(|open| open.peer == peer).count()
    }

    /// Takes the commands of a batch out: everything up to the second wish of each player, as far as it fits, and up to the
    /// first one while the world rests. Says of each player who has a wish in it whether their body moves with it.
    fn draw(&mut self) -> (Vec<Open>, BTreeMap<PeerId, bool>) {
        let (mut batch, mut bytes) = (Vec::new(), 0);
        let mut moves = BTreeMap::new();
        let mut waits = BTreeSet::new();
        let mut left = VecDeque::new();
        let mut open = std::mem::take(&mut self.open).into_iter();
        for command in open.by_ref() {
            let peer = command.peer;
            let is_for_later = self.rests || moves.contains_key(&peer);
            if is_for_later && command.wish().is_some() || waits.contains(&peer) {
                waits.insert(peer);
                left.push_back(command);
                continue;
            }
            bytes += command.bytes.len() + AROUND_A_COMMAND;
            if bytes > BATCH_BYTES || batch.len() == limits::COMMANDS_PER_BATCH {
                left.push_back(command);
                break;
            }
            if let Some(wish) = command.wish() {
                moves.insert(peer, wish.walk.share > 0 || wish.jump);
            }
            batch.push(command);
        }
        left.extend(open);
        self.open = left;
        (batch, moves)
    }

    /// The host has made this tick, and at its end the world rests or not. In a rest nobody moves, so every wish from
    /// before the end of it is dropped, and everybody begins anew when the world goes on.
    ///
    /// The machine of a player can be some ticks ahead of the host. Nobody knows yet whether the world rests in those, so a
    /// wish from there waits for them.
    pub fn made(&mut self, tick: Tick, rests: bool) -> Vec<Dropped> {
        self.rests = rests;
        let mut dropped = Vec::new();
        if rests {
            self.counts_from = tick.next();
            self.lines.clear();
            self.open.retain(|open| {
                let is_old = open.wish().is_some() && open.made < self.counts_from;
                if is_old {
                    dropped.push((open.peer, open.seq));
                }
                !is_old
            });
            // Whoever is ahead sent these before the others began anew, and is counted from the first of them on.
            for open in self.open.iter().filter(|open| open.wish().is_some()) {
                self.lines.entry(open.peer).or_default();
            }
        }
        dropped
    }

    /// Forgets everything of a player who is gone.
    pub fn forget(&mut self, peer: PeerId) {
        self.open.retain(|open| open.peer != peer);
        self.lines.remove(&peer);
    }
}

impl Line {
    /// The next batch has a wish again. Says how many of those before it come too late.
    ///
    /// A body that moved has gone on without them, so whoever did them now as well would send it too far. A body that stood
    /// went nowhere. It does them later, and then as many wait as the link needs. That costs nothing, so a player who stands
    /// for a moment pays for the run after it. On a link that is late again and again they are kept for a body that moves
    /// too: it goes too far once and not every time.
    fn late(&mut self, most: usize) -> usize {
        self.times += u32::from(self.missed > 0);
        let is_old = self.missed >= most;
        let is_done = self.moves && self.times < OFTEN;
        let late = if is_old || is_done { self.missed } else { 0 };
        late.max(std::mem::take(&mut self.one_too_many).into())
    }

    /// A batch is closed. `moves` is of the wish in it when it has one, and so many are left.
    fn closed(&mut self, moves: Option<bool>, left: usize, unneeded: u32) {
        let left = if let Some(moves) = moves {
            self.moves = moves;
            self.missed = 0;
            left
        } else {
            self.missed = self.missed.saturating_add(1);
            0
        };
        let fewest = self.fewest.map_or(left, |fewest| fewest.min(left));
        self.fewest = Some(fewest);
        self.batches += 1;
        let stretch = unneeded / u32::try_from(STRETCHES).expect("a few");
        if self.batches < stretch {
            return;
        }
        (self.batches, self.times, self.fewest) = (0, 0, None);
        self.before.rotate_right(1);
        self.before[0] = fewest;
        if self.before.iter().all(|fewest| *fewest > 0) {
            // With one less there would have been one less after each of them.
            self.before = self.before.map(|fewest| fewest - 1);
            self.one_too_many = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvsim_actors::{ActorCommand, Walk};

    const ONE: PeerId = PeerId(1);
    const MOST: Most = Most {
        commands: 4,
        wishes: 15,
        unneeded: 300,
    };

    /// Runs with a look that says which wish it is.
    fn runs(seq: u64) -> steer::Command {
        steer::Command {
            walk: Walk {
                direction: 0,
                share: 255,
            },
            around: u16::try_from(seq % 60_000).unwrap(),
            up: 0,
            jump: false,
        }
    }

    fn stands(seq: u64) -> steer::Command {
        steer::Command {
            walk: Walk::STAND,
            ..runs(seq)
        }
    }

    fn jumps(seq: u64) -> steer::Command {
        steer::Command {
            jump: true,
            ..runs(seq)
        }
    }

    fn open(peer: PeerId, seq: u64, command: ActorCommand) -> Open {
        Open {
            peer,
            seq,
            made: Tick(seq),
            command: command.into(),
            bytes: vec![0; 20],
        }
    }

    fn wish(seq: u64, wish: steer::Command) -> Open {
        open(ONE, seq, wish.into())
    }

    /// Something else than a wish.
    fn uses(seq: u64) -> Open {
        let thing = nvdata_resolve::LocalId::new(1).map(nvdata_resolve::FormId::run_time);
        let command = nvsim_actors::commands::use_::Command {
            thing: thing.unwrap(),
        };
        open(ONE, seq, command.into())
    }

    fn numbers(batch: &[Open]) -> Vec<u64> {
        batch.iter().map(|open| open.seq).collect()
    }

    /// What became of the wishes of one player.
    #[derive(Debug, Default)]
    struct Played {
        /// The number of the wish in each batch, or nothing.
        done: Vec<Option<u64>>,
        /// The numbers of the wishes that were skipped, in that order.
        skipped: Vec<u64>,
        /// The most wishes that were left after a batch.
        left: usize,
    }

    impl Played {
        /// Whether from this batch on every one has the wish after that of the one before it.
        fn is_one_in_each(&self, from: usize) -> bool {
            let pairs = self.done[from..].windows(2);
            self.done[from].is_some()
                && pairs.into_iter().all(|two| two[1] == two[0].map(|n| n + 1))
        }
    }

    /// Closes a batch in each of so many ticks. The wish with the number `n` comes before that of the tick `arrives(n)`.
    fn play(ticks: u64, wants: fn(u64) -> steer::Command, arrives: impl Fn(u64) -> u64) -> Played {
        let (mut waiting, mut played, mut next) = (Waiting::default(), Played::default(), 1);
        for tick in 1..=ticks {
            while arrives(next) <= tick {
                let dropped = waiting.add(wish(next, wants(next)), MOST);
                played.skipped.extend(dropped.map(|(_, seq)| seq));
                next += 1;
            }
            let (batch, skipped) = waiting.close(MOST);
            assert!(batch.len() <= 1, "{batch:?}");
            played.done.push(batch.first().map(|open| open.seq));
            played.skipped.extend(skipped.iter().map(|(_, seq)| seq));
            played.left = played.left.max(waiting.wishes_of(ONE));
        }
        // Nothing is lost and nothing is done twice.
        let mut all: Vec<_> = played.done.iter().flatten().copied().collect();
        assert!(all.is_sorted());
        all.extend(&played.skipped);
        all.extend(numbers(waiting.open.make_contiguous()));
        all.sort_unstable();
        assert!(all.into_iter().eq(1..next));
        played
    }

    #[test]
    fn on_a_steady_link_every_wish_is_in_the_batch_after_it() {
        let played = play(2000, runs, |wish| wish + 7);
        let done = played.done.iter().skip(7).copied();
        assert!(done.eq((1..=1993).map(Some)));
        assert_eq!((played.left, played.skipped), (0, vec![]));
    }

    /// Stands for half a second and runs then.
    fn stands_first(seq: u64) -> steer::Command {
        if seq < 30 { stands(seq) } else { runs(seq) }
    }

    #[test]
    fn a_link_that_delivers_in_clumps_loses_nothing() {
        for (every, phase) in [(3, 0), (3, 1), (3, 2), (5, 3), (12, 5)] {
            let clumps = |wish: u64| (wish + 4 + phase).next_multiple_of(every) - phase;
            let played = play(3000, stands_first, clumps);
            assert!(played.skipped.is_empty(), "{every} {phase}: {played:?}");
            let begins = played.done.iter().position(|done| *done == Some(30));
            assert!(played.is_one_in_each(begins.unwrap()), "{every} {phase}");

            // Whoever never stands has it as well, after a few clumps.
            let played = play(3000, self::runs, clumps);
            let begins = usize::try_from(every * 6).unwrap();
            assert!(played.is_one_in_each(begins), "{every} {phase}");
            assert!(played.skipped.len() <= begins, "{:?}", played.skipped);
        }
    }

    #[test]
    fn a_clock_that_is_a_little_fast_makes_nobody_late() {
        // 101 wishes in 100 ticks, for ten minutes.
        let played = play(36_000, stands_first, |wish| wish * 100 / 101 + 3);
        assert!((350..=360).contains(&played.skipped.len()));
        assert!(played.left <= 6, "{}", played.left);
        // They are skipped one by one.
        let apart = played.skipped.windows(2).map(|pair| pair[1] - pair[0]);
        assert!(apart.min() > Some(55));

        // A slow one has a tick without a wish now and then.
        let played = play(36_000, stands_first, |wish| wish * 100 / 99 + 3);
        assert_eq!((played.left, played.skipped), (0, vec![]));
    }

    #[test]
    fn what_a_link_needed_once_goes_again() {
        // The messages of ten ticks come together while the player stands, and then the link is steady.
        let once = |wish| if wish < 10 { 11 } else { wish + 1 };
        let played = play(2000, stands_first, once);
        assert_eq!(played.left, 9);
        assert_eq!(played.skipped.len(), 9);
        // It waits for five seconds, and then for one more in each second.
        let late: Vec<_> = (1..).zip(&played.done).collect();
        let late = |tick: usize| late[tick - 1].0 - 1 - late[tick - 1].1.unwrap();
        assert_eq!([late(299), late(400), late(900)], [9, 7, 0]);
    }

    #[test]
    fn after_a_long_pause_only_the_newest_wish_is_done() {
        for wants in [runs, stands] {
            let pause = |wish| {
                if wish > 100 {
                    220.max(wish + 1)
                } else {
                    wish + 1
                }
            };
            let played = play(400, wants, pause);
            assert_eq!(played.done[101..219], [None; 118]);
            assert_eq!(played.done[219..221], [Some(219), Some(220)]);
            assert_eq!(played.skipped, (101..219).collect::<Vec<_>>());
        }
    }

    #[test]
    fn who_ran_without_a_batch_does_not_run_that_way_again() {
        // The messages of the ticks 100 to 104 are late, once.
        let late = |wish| {
            if (100..105).contains(&wish) {
                105
            } else {
                wish
            }
        };
        let played = play(200, runs, late);
        assert_eq!(played.skipped, [100, 101, 102, 103, 104]);
        assert_eq!(played.done[103..105], [None, Some(105)]);
        // Whoever stood went nowhere, so every wish is done.
        assert_eq!(play(200, stands, late).skipped, [0_u64; 0]);
    }

    #[test]
    fn a_jump_and_the_newest_wish_are_never_skipped_for_being_late() {
        let mut waiting = Waiting::default();
        waiting.add(wish(1, runs(1)), MOST);
        waiting.close(MOST);
        for _ in 0..20 {
            assert_eq!(waiting.close(MOST), (vec![], vec![]));
        }
        for late in [wish(2, runs(2)), wish(3, jumps(3)), wish(4, stands(4))] {
            assert_eq!(waiting.add(late, MOST), None);
        }
        let batches = [waiting.close(MOST), waiting.close(MOST)];
        let batches = batches.map(|(batch, skipped)| (numbers(&batch), skipped));
        assert_eq!(batches, [(vec![3], vec![(ONE, 2)]), (vec![4], vec![])]);
    }

    #[test]
    fn whatever_was_sent_after_a_wish_is_done_after_it() {
        let mut waiting = Waiting::default();
        let sent = [
            uses(1),
            wish(2, runs(2)),
            uses(3),
            wish(4, runs(4)),
            uses(5),
            open(PeerId(2), 1, runs(1).into()),
            wish(6, runs(6)),
        ];
        for command in sent {
            assert_eq!(waiting.add(command, MOST), None);
        }
        let mut batch = || {
            let (batch, skipped) = waiting.close(MOST);
            assert_eq!(skipped, []);
            let whose = batch.iter().map(|open| (open.peer.0, open.seq));
            whose.collect::<Vec<_>>()
        };
        assert_eq!(batch(), [(1, 1), (1, 2), (1, 3), (2, 1)]);
        assert_eq!(batch(), [(1, 4), (1, 5)]);
        assert_eq!(batch(), [(1, 6)]);
        assert_eq!(batch(), []);
    }

    #[test]
    fn nobody_can_let_more_wait_than_the_most() {
        for wants in [runs, jumps] {
            let mut waiting = Waiting::default();
            let mut dropped = Vec::new();
            // A stranger can say numbers that are far away, as long as they rise.
            let far = u64::MAX - 10_000;
            for seq in far..far + 9000 {
                dropped.extend(waiting.add(wish(seq, wants(seq)), MOST));
                assert!(waiting.open.len() <= MOST.wishes);
            }
            assert!(dropped.iter().map(|(_, seq)| *seq).eq(far..far + 8985));
            // The others have their own most, and there the newest is the one too many.
            for seq in far + 9000..far + 9010 {
                let is_too_many = seq >= far + 9004;
                let dropped = waiting.add(uses(seq), MOST);
                assert_eq!(dropped, is_too_many.then_some((ONE, seq)));
            }
            assert_eq!(waiting.lines.len(), 1);
        }
    }

    #[test]
    fn a_wish_from_before_the_end_of_a_rest_is_not_done() {
        let mut waiting = Waiting::default();
        let other = PeerId(2);
        // Each wish here is sent when its machine has made the tick of its number. The rest begins after the tick 2.
        assert_eq!(waiting.made(Tick(1), false), []);
        for seq in 1..=4 {
            waiting.add(wish(seq, runs(seq)), MOST);
        }
        waiting.add(uses(5), MOST);
        waiting.add(open(other, 2, runs(2).into()), MOST);
        assert_eq!(
            waiting.made(Tick(2), true),
            [(ONE, 1), (ONE, 2), (other, 2)]
        );
        assert_eq!(waiting.lines.keys().collect::<Vec<_>>(), [&ONE]);
        // Nobody knows whether the world rests in the ticks 3 and 4, so these wishes wait, and what was sent after them.
        assert_eq!(waiting.close(MOST), (vec![], vec![]));
        assert_eq!(
            waiting.add(
                Open {
                    peer: other,
                    ..uses(3)
                },
                MOST
            ),
            None
        );
        assert_eq!(waiting.add(wish(2, runs(2)), MOST), Some((ONE, 2)));
        assert_eq!(numbers(&waiting.close(MOST).0), [3]);
        assert_eq!(waiting.made(Tick(3), true), [(ONE, 3)]);
        assert_eq!(waiting.close(MOST), (vec![], vec![]));
        // It goes on with the tick 4.
        assert_eq!(waiting.made(Tick(4), false), []);
        assert_eq!(
            waiting.add(open(other, 3, runs(3).into()), MOST),
            Some((other, 3))
        );
        assert_eq!(numbers(&waiting.close(MOST).0), [4, 5]);
        // The body moves with that wish from before the end of the rest. So those that come too late after it are skipped.
        waiting.close(MOST);
        waiting.close(MOST);
        for seq in 6..=8 {
            waiting.add(open(ONE, seq, runs(seq).into()), MOST);
        }
        let (batch, skipped) = waiting.close(MOST);
        assert_eq!(
            (numbers(&batch), skipped),
            (vec![8], vec![(ONE, 6), (ONE, 7)])
        );
    }

    #[test]
    fn who_is_gone_leaves_nothing() {
        let mut waiting = Waiting::default();
        let other = PeerId(2);
        for seq in 1..=3 {
            waiting.add(wish(seq, runs(seq)), MOST);
            waiting.add(open(other, seq, runs(seq).into()), MOST);
        }
        waiting.add(uses(4), MOST);
        waiting.forget(ONE);
        assert!(waiting.open.iter().all(|open| open.peer == other));
        assert_eq!(waiting.lines.len(), 1);
    }

    #[test]
    fn a_batch_that_is_full_leaves_the_rest_in_its_order() {
        let mut waiting = Waiting::default();
        let long = |seq| Open {
            bytes: vec![0; limits::COMMAND_BYTES],
            ..uses(seq)
        };
        let most = Most {
            commands: 1000,
            ..MOST
        };
        for seq in 1..=500 {
            waiting.add(long(seq), most);
        }
        let mut next = 1;
        while next <= 500 {
            let (batch, _) = waiting.close(most);
            let bytes = batch.iter().map(|open| open.bytes.len() + AROUND_A_COMMAND);
            assert!(bytes.sum::<usize>() <= BATCH_BYTES);
            assert_ne!(batch, []);
            for open in batch {
                assert_eq!(open.seq, next);
                next += 1;
            }
        }
    }
}
