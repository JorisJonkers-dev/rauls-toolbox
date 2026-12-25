// SPDX-License-Identifier: GPL-3.0-only

//! A machine that follows the host.

use std::collections::BTreeSet;
use std::fmt;
use std::num::NonZeroU32;
use std::time::Duration;

use nvsim_core::{Answer, Answered, CommandSource, PeerId, ShardId, ShardMap, ShardSnapshot, Tick};
use nvsim_game::{Command, Simulation};
use nvsim_net::{
    Batch, Channel, Commands, Incoming, LinkId, Message, Numbered, RepairRequest, Rules, Transport,
    Wanted, WhyOver, limits,
};
use nvsim_save::SaveFile;

use crate::compare::{Compare, Finding, name_of};

use crate::event::{NotSent, Outcome, SessionEvent};
use crate::host::send;
use crate::journal::{BatchJournal, Closed, written};
use crate::mend::{Come, Mend};
use crate::numbers::Numbers;
use crate::pace::Pace;
use crate::shards::shards;

/// A machine that follows the host.
///
/// It makes a tick when the batch of the host is there and its time has come. Without the batch it waits. When more
/// batches wait than the host keeps ahead it is behind, and makes several ticks in one call until it is not.
pub struct Peer {
    simulation: Simulation,
    numbers: Numbers,
    host: LinkId,
    rules: Rules,
    /// The number of the player at this machine.
    me: PeerId,
    pace: Pace,
    /// When something was heard of the host last.
    heard: Option<Duration>,
    /// The batches whose tick is not made, and those that are needed again after a repair of the whole state.
    journal: BatchJournal,
    shards: ShardMap,
    compare: Compare,
    mend: Mend,
    /// The number of the last command.
    seq: u64,
    /// The commands that have no answer yet.
    unanswered: BTreeSet<u64>,
    /// The commands that were not sent yet.
    unsent: Vec<Numbered>,
    /// The last tick that the host was told.
    reported: Tick,
    /// Since when a tick is due that cannot be made.
    waits: Option<Duration>,
    over: Option<WhyOver>,
    events: Vec<SessionEvent>,
}

impl fmt::Debug for Peer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Peer")
            .field("me", &self.me)
            .field("tick", &self.tick())
            .field("over", &self.over)
            .finish_non_exhaustive()
    }
}

impl Peer {
    /// A player whose machine starts from the same state as the host, before the first tick of the session.
    ///
    /// It stands in for joining, which takes it out (#405): it checks nothing, so only a test may use it.
    #[must_use]
    pub fn seated(
        simulation: Simulation,
        host: LinkId,
        me: PeerId,
        rules: Rules,
        numbers: Numbers,
    ) -> Self {
        let tick = simulation.sim().world().tick();
        Self {
            pace: pace(&rules),
            shards: shards(),
            compare: Compare::new(rules.hash_every, &numbers, tick),
            mend: Mend::default(),
            reported: tick,
            simulation,
            numbers,
            host,
            rules,
            me,
            heard: None,
            journal: BatchJournal::default(),
            seq: 0,
            unanswered: BTreeSet::new(),
            unsent: Vec::new(),
            waits: None,
            over: None,
            events: Vec::new(),
        }
    }

    /// The simulation, to read it.
    #[must_use]
    pub const fn simulation(&self) -> &Simulation {
        &self.simulation
    }

    #[cfg(test)]
    pub(crate) const fn host(&self) -> LinkId {
        self.host
    }

    /// How long a tick is due that cannot be made, because the batch of the host is not there. The program shows the last
    /// state meanwhile and says so after a moment.
    #[must_use]
    pub fn waits(&self, now: Duration) -> Option<Duration> {
        self.waits.map(|since| now.saturating_sub(since))
    }

    /// The last tick that was made.
    fn tick(&self) -> Tick {
        self.simulation.sim().world().tick()
    }

    /// See [`Session::poll`](crate::Session::poll).
    pub fn poll(&mut self, now: Duration, link: &mut dyn Transport) -> Vec<SessionEvent> {
        for incoming in link.poll() {
            if self.over.is_some() {
                break;
            }
            match incoming {
                Incoming::Message { from, bytes, .. } if from == self.host => {
                    self.heard = Some(now);
                    if self.hear(&bytes).is_none() {
                        self.give_up(WhyOver::Broken, link);
                    }
                }
                Incoming::Gone(from) if from == self.host => self.end(WhyOver::LinkGone),
                _ => {}
            }
        }
        if self.over.is_none() {
            let heard = *self.heard.get_or_insert(now);
            if now.saturating_sub(heard) > self.rules.drop_after {
                self.give_up(WhyOver::Silent, link);
            } else if self.journal.len() > self.numbers.batches_kept {
                let waits_for_all = self.mend.needs_after().is_some();
                let why = if waits_for_all {
                    WhyOver::TooSlow
                } else {
                    WhyOver::Behind
                };
                self.give_up(why, link);
            } else if self.make_ticks(now, link).is_none() {
                self.give_up(WhyOver::Broken, link);
            } else {
                self.report(link);
            }
        }
        std::mem::take(&mut self.events)
    }

    /// See [`Session::send`](crate::Session::send).
    ///
    /// # Errors
    ///
    /// Returns [`NotSent`].
    pub fn send(&mut self, command: &Command) -> Result<u64, NotSent> {
        if self.over.is_some() {
            return Err(NotSent::NotPlaying);
        }
        let command = written(command, self.simulation.keys()).ok();
        let command = command.filter(|bytes| bytes.len() <= limits::COMMAND_BYTES);
        let command = command.ok_or(NotSent::TooLarge)?;
        self.seq += 1;
        let seq = self.seq;
        self.unanswered.insert(seq);
        self.unsent.push(Numbered { seq, command });
        Ok(seq)
    }

    /// See [`Session::leave`](crate::Session::leave).
    pub fn leave(&mut self, link: &mut dyn Transport) -> Vec<SessionEvent> {
        if self.over.is_none() {
            self.give_up(WhyOver::Left, link);
        }
        std::mem::take(&mut self.events)
    }

    /// Ends the session here and tells the host.
    fn give_up(&mut self, why: WhyOver, link: &mut dyn Transport) {
        let message = Message::Leave(why);
        send(link, self.host, Channel::Ordered, &message);
        link.close(self.host);
        self.end(why);
    }

    fn end(&mut self, why: WhyOver) {
        self.over = Some(why);
        self.waits = None;
        self.unsent.clear();
        for seq in std::mem::take(&mut self.unanswered) {
            self.answer(seq, Outcome::Lost);
        }
        self.events.push(SessionEvent::Over(why));
    }

    fn answer(&mut self, seq: u64, outcome: Outcome) {
        self.events.push(SessionEvent::Answered { seq, outcome });
    }

    /// Reads a message of the host. One that makes no sense gives nothing.
    fn hear(&mut self, bytes: &[u8]) -> Option<()> {
        match Message::read(bytes).ok()? {
            Message::Batch(batch) => self.take_batch(batch),
            Message::Hashes(hashes) => {
                let stores = self.simulation.sim().world().stores();
                self.compare.heard(&hashes, stores)
            }
            Message::Piece(piece) => self.mend.take(piece),
            Message::Leave(why) => {
                self.end(why);
                Some(())
            }
            _ => None,
        }
    }

    fn take_batch(&mut self, batch: Batch) -> Option<()> {
        let batch = Closed::read(batch, self.simulation.keys()).ok()?;
        self.journal.push(batch).ok()
    }

    /// Makes the ticks that are due, and more when this machine is behind.
    fn make_ticks(&mut self, now: Duration, link: &mut dyn Transport) -> Option<()> {
        let mut due = self.pace.due(now);
        for _ in 0..self.numbers.catch_up {
            self.compare(link);
            self.put_right()?;
            let waiting = self.journal.after(self.tick());
            let behind = waiting.clone().next_back();
            let behind = behind.is_some_and(|last| waiting.len() > usize::from(last.delay));
            if due == 0 && !behind {
                break;
            }
            if waiting.len() == 0 || self.mend.stops_at() == Some(self.tick()) {
                self.waits.get_or_insert(now);
                return Some(());
            }
            self.make_tick()?;
            self.waits = None;
            due = due.saturating_sub(1);
        }
        Some(())
    }

    fn make_tick(&mut self) -> Option<()> {
        let batch = self.journal.after(self.tick()).next()?;
        let answers = batch.make(&mut self.simulation).ok()?;
        let dropped = batch.dropped.iter().filter(|(peer, _)| *peer == self.me);
        let dropped: Vec<u64> = dropped.map(|(_, seq)| *seq).collect();
        for seq in dropped {
            if self.unanswered.remove(&seq) {
                self.answer(seq, Outcome::Answer(Answer::Dropped));
            }
        }
        for Answered {
            source,
            seq,
            answer,
        } in answers
        {
            if source == CommandSource::Peer(self.me) && self.unanswered.remove(&seq) {
                self.answer(seq, Outcome::Answer(answer));
            }
        }
        let tick = self.tick();
        let stores = self.simulation.sim().world().stores();
        self.compare.made(tick, &self.shards, stores);
        let needed = self.mend.needs_after().unwrap_or(tick);
        self.journal.drop_through(tick.min(needed));
        Some(())
    }

    /// Compares with the host, and asks for a repair when something differs again.
    fn compare(&mut self, link: &mut dyn Transport) {
        while !self.mend.waits()
            && let Some((_, finding)) = self.compare.next(&self.shards)
        {
            match finding {
                Finding::Same | Finding::Differs => {}
                Finding::Repair(shards) => self.ask(Some(shards), link),
                Finding::RepairAll => self.ask(None, link),
            }
        }
    }

    /// Asks for shards or for the whole state. This machine has to stop until shards come, so it asks for them as they
    /// are about when they can be here. It plays on until the whole state comes, and makes the ticks after it again.
    fn ask(&mut self, shards: Option<BTreeSet<ShardId>>, link: &mut dyn Transport) {
        let tick = self.tick();
        let shards = shards.and_then(|shards| {
            let stores = self.simulation.sim().world().stores();
            let hashes = self.shards.hashes(stores);
            let near = hashes.iter().map(|(shard, _)| shard);
            let near = near.filter(|shard| self.shards.can_take(*shard));
            self.mend
                .widened(shards, self.numbers.repairs_of_a_shard, near)
        });
        let ahead = self.pace.ticks(link.stats(self.host).round_trip).max(1);
        let (after, wanted) = match &shards {
            None => (tick, Wanted::Whole),
            Some(shards) => {
                let names = shards.iter().map(|shard| name_of(*shard)).collect();
                (Tick(tick.0 + ahead), Wanted::Shards(names))
            }
        };
        self.mend.ask(after, shards);
        let request = Message::Repair(RepairRequest { after, wanted });
        send(link, self.host, Channel::Ordered, &request);
    }

    /// Puts a copy in the place of the state here when it is there and its tick is made.
    fn put_right(&mut self) -> Option<()> {
        let repair = match self.mend.ready(self.tick()) {
            None => return Some(()),
            Some(Come::Whole(bytes)) => {
                self.simulation.join(SaveFile::read(&bytes).ok()?).ok()?;
                self.mend.mended_all(self.tick())
            }
            Some(Come::Shards(shards, bytes)) => {
                let snapshot = ShardSnapshot::read(&bytes).ok()?;
                let report = self.simulation.repair(&self.shards, &snapshot).ok()?;
                self.mend.mended(self.tick(), shards, report)
            }
        };
        self.compare.repaired(self.tick());
        self.events.push(SessionEvent::Repaired(repair));
        Some(())
    }

    /// Sends the new commands at once, and every few ticks how far this machine is.
    fn report(&mut self, link: &mut dyn Transport) {
        // After a repair of the whole state this machine makes some ticks again.
        let made = self.tick().max(self.reported);
        let unsent = std::mem::take(&mut self.unsent);
        if unsent.is_empty() && made.0 < self.reported.0 + self.numbers.report_every {
            return;
        }
        self.reported = made;
        let mut unsent = unsent.into_iter().peekable();
        loop {
            let some = unsent.by_ref().take(limits::COMMANDS_PER_MESSAGE);
            let commands = some.collect();
            let message = Message::Commands(Commands { made, commands });
            send(link, self.host, Channel::Ordered, &message);
            if unsent.peek().is_none() {
                break;
            }
        }
    }
}

/// The pace of a session. A machine never makes more ticks for the time that passed than for catching up.
fn pace(rules: &Rules) -> Pace {
    Pace::new(rules.tick_rate, NonZeroU32::MAX)
}
