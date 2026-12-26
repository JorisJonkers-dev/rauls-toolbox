// SPDX-License-Identifier: GPL-3.0-only

//! A machine that follows the host.

use std::collections::BTreeSet;
use std::fmt;
use std::num::NonZeroU32;
use std::time::Duration;

use nvsim_core::{Answer, Answered, CommandSource, PeerId, ShardId, ShardMap, ShardSnapshot, Tick};
use nvsim_game::{Command, Simulation};
use nvsim_net::{
    Arrived, Batch, Channel, Commands, Incoming, LinkId, Message, Numbered, Refusal, RepairRequest,
    Rules, Transport, Wanted, WhyOver, limits,
};
use nvsim_save::SaveFile;

use crate::compare::{Compare, Compared, Finding, is_compared, name_of};
use crate::confirmed::Confirmed;
use crate::event::{NotSent, Outcome, SessionEvent};
use crate::host::send;
use crate::journal::{BatchJournal, Closed, written};
use crate::mend::{Come, Mend};
use crate::numbers::Numbers;
use crate::pace::{Awake, Pace};
use crate::shards::shards;

/// A machine that follows the host.
///
/// It makes a tick when the batch of the host is there and its time has come. Without the batch it waits. When more
/// batches wait than the host keeps ahead it is behind, and makes several ticks in one call until it is not.
///
/// It begins as a newcomer that has no state of the host. When a copy of that is here it catches up and compares, and
/// plays as soon as the host says that it has the same.
pub struct Peer {
    simulation: Simulation,
    numbers: Numbers,
    host: LinkId,
    rules: Rules,
    /// The number of the player at this machine. The host has not said it at first.
    me: Option<PeerId>,
    /// How far this machine is with joining. Nothing when it plays.
    arrival: Option<Arrival>,
    pace: Pace,
    awake: Awake,
    /// When something was heard of the host last.
    heard: Option<Duration>,
    /// The batches whose tick is not made, and those after the last checkpoint.
    journal: BatchJournal,
    confirmed: Confirmed,
    shards: ShardMap,
    compare: Compare,
    mend: Mend,
    /// The number of the last command.
    seq: u64,
    /// The commands that have no answer yet.
    unanswered: BTreeSet<u64>,
    /// The commands that were not sent yet.
    unsent: Vec<Numbered>,
    /// The last tick that the host was told, and when.
    reported: Tick,
    spoke: Duration,
    /// Since when a tick is due that cannot be made.
    waits: Option<Duration>,
    over: bool,
    events: Vec<SessionEvent>,
}

/// How far a newcomer is.
#[derive(Debug, Default)]
struct Arrival {
    /// The last comparison that says something about that copy.
    compared: Option<Arrived>,
    /// What the host was told. It has not answered.
    told: Option<Arrived>,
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
    /// A newcomer whose player agreed to these rules, before anything of the host is here.
    pub(crate) fn new(
        simulation: Simulation,
        host: LinkId,
        rules: Rules,
        numbers: Numbers,
    ) -> Self {
        let mut mend = Mend::default();
        mend.ask(Tick(0), None);
        Self {
            // It never makes more ticks for the time that passed than for catching up.
            pace: Pace::new(rules.tick_rate, NonZeroU32::MAX),
            awake: Awake::default(),
            shards: shards(),
            compare: Compare::new(rules.hash_every, &numbers, Tick(0)),
            mend,
            reported: Tick(0),
            spoke: Duration::ZERO,
            simulation,
            numbers,
            host,
            rules,
            me: None,
            arrival: Some(Arrival::default()),
            heard: None,
            journal: BatchJournal::default(),
            confirmed: Confirmed::default(),
            seq: 0,
            unanswered: BTreeSet::new(),
            unsent: Vec::new(),
            waits: None,
            over: false,
            events: Vec::new(),
        }
    }

    /// The simulation, to read it.
    #[must_use]
    pub const fn simulation(&self) -> &Simulation {
        &self.simulation
    }

    /// The number of the player at this machine, when the host has given one.
    #[must_use]
    pub const fn me(&self) -> Option<PeerId> {
        self.me
    }

    /// How many batches are kept.
    #[cfg(test)]
    pub(crate) fn batches(&self) -> usize {
        self.journal.len()
    }

    #[cfg(test)]
    pub(crate) const fn host(&self) -> LinkId {
        self.host
    }

    /// The last tick that is confirmed: this machine has made it, and had the same state as the host then. Nothing as long
    /// as no state of the host was here.
    ///
    /// When the host is gone, players can have different ones. Whoever goes on with the newest loses the least.
    #[must_use]
    pub fn confirmed(&self) -> Option<Tick> {
        self.confirmed.tick()
    }

    /// The simulation as it was after the last tick that is [confirmed](Peer::confirmed), to go on without the host.
    ///
    /// The batches after that tick are left out, because nobody knows whether another player has them too. What came of
    /// them is lost, also when its command was answered.
    #[must_use]
    pub fn into_confirmed(self) -> Option<Simulation> {
        let Self {
            mut simulation,
            confirmed,
            journal,
            shards,
            ..
        } = self;
        let known = confirmed.tick().is_some();
        let there = confirmed.go_back(&mut simulation, &journal, &shards);
        debug_assert_eq!(known, there.is_some(), "a tick can be made again");
        there.map(|()| simulation)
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
        let awake = self.awake.until(now, self.numbers.longest_pause);
        for incoming in link.poll() {
            if self.over {
                break;
            }
            match incoming {
                Incoming::Message { from, bytes, .. } if from == self.host => {
                    self.heard = Some(awake);
                    if self.hear(&bytes, link).is_none() {
                        self.give_up(WhyOver::Broken, link);
                    }
                }
                Incoming::Gone(from) if from == self.host => self.end(WhyOver::LinkGone),
                _ => {}
            }
        }
        if !self.over {
            self.forget_batches();
            // The first message can come only when the host has heard that the player agrees.
            let first = awake + self.rules.drop_after;
            let heard = *self.heard.get_or_insert(first);
            if awake.saturating_sub(heard) > self.rules.drop_after {
                self.give_up(WhyOver::Silent, link);
            } else if self.journal.len() > self.numbers.batches_kept {
                let not_made = self.journal.after(self.tick()).len();
                let why = if self.arrival.is_some() || self.mend.needs_after().is_some() {
                    WhyOver::TooSlow
                } else if not_made > self.journal.len() / 2 {
                    WhyOver::Behind
                } else {
                    // The ticks were made. What is missing is a comparison, so that they can be forgotten.
                    WhyOver::Unconfirmed
                };
                self.give_up(why, link);
            } else if self.make_ticks(now, link).is_none() {
                self.give_up(WhyOver::Broken, link);
            } else if self.arrival.is_some() {
                self.tell(link);
            } else {
                self.report(awake, link);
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
        if self.over || self.arrival.is_some() {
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
        if !self.over {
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
        self.over = true;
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
    fn hear(&mut self, bytes: &[u8], link: &mut dyn Transport) -> Option<()> {
        match Message::read(bytes).ok()? {
            Message::Admit(peer) if self.me.is_none() => {
                self.me = Some(peer);
                Some(())
            }
            // The last place went to somebody else while the player read the rules.
            Message::Refuse(reasons) if self.me.is_none() => {
                self.refused(reasons, link);
                Some(())
            }
            Message::Arrived(arrived) => self.play(arrived),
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

    fn refused(&mut self, reasons: Vec<Refusal>, link: &mut dyn Transport) {
        link.close(self.host);
        self.over = true;
        self.events.push(SessionEvent::Refused(reasons));
    }

    /// The host says that this machine has the same state after the tick that it was told.
    fn play(&mut self, arrived: Arrived) -> Option<()> {
        let me = self.me?;
        let _ = self
            .arrival
            .take_if(|arrival| arrival.told == Some(arrived))?;
        // It gave this answer in the place of a newer copy.
        self.mend.forget();
        self.reported = arrived.tick;
        self.events.push(SessionEvent::Joined(me));
        Some(())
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
            if self.confirmed.tick().is_none() {
                // There is no state of the host here from which a tick could be made.
                return Some(());
            }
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
        let next = self.simulation.sim().next_tick();
        let batch = self.journal.after(self.tick()).next();
        let batch = batch.filter(|batch| batch.tick == next)?;
        let answers = batch.make(&mut self.simulation).ok()?;
        let me = self.me?;
        let dropped = batch.dropped.iter().filter(|(peer, _)| *peer == me);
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
            if source == CommandSource::Peer(me) && self.unanswered.remove(&seq) {
                self.answer(seq, Outcome::Answer(answer));
            }
        }
        let tick = self.tick();
        let stores = self.simulation.sim().world().stores();
        self.compare.made(tick, &self.shards, stores);
        if is_compared(tick, self.rules.hash_every) {
            let most = u64::try_from(self.numbers.batches_kept / 4).unwrap_or(u64::MAX);
            let every = self.numbers.checkpoint_every.min(most);
            let save = || self.simulation.save().ok();
            self.confirmed.made(tick, every, save);
        }
        self.forget_batches();
        Some(())
    }

    /// Forgets the batches that no tick is made from any more. A copy that is asked for is of a later tick than the
    /// checkpoint, so the batches after that are enough for it too.
    fn forget_batches(&mut self) {
        let checkpoint = self.confirmed.checkpoint();
        if let Some(needed) = checkpoint.or(self.mend.needs_after()) {
            self.journal.drop_through(needed);
        }
    }

    /// Compares with the host, and asks for a repair when something differs again.
    fn compare(&mut self, link: &mut dyn Transport) {
        while !self.mend.waits()
            && let Some(compared) = self.compare.next(&self.shards)
        {
            let Compared {
                tick,
                state,
                finding,
            } = compared;
            self.confirmed.compared(tick, finding == Finding::Same);
            if let Some(arrival) = &mut self.arrival {
                // A newcomer asks for no repair. It says what it has, and when that is wrong, it gets a newer copy.
                let says = finding != Finding::Differs;
                arrival.compared = says.then_some(Arrived { tick, state });
                continue;
            }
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
        // What a newcomer has is worth nothing until a copy is right, so it does not wait for the tick of the copy.
        let made = if self.arrival.is_some() {
            Tick(u64::MAX)
        } else {
            self.tick()
        };
        let repair = match self.mend.ready(made) {
            None => return Some(()),
            Some(Come::Whole(tick, bytes)) => {
                let save = SaveFile::read(&bytes).ok()?;
                // The files of these plugins were compared at the door.
                let order = self.simulation.keys().order();
                let fits = save.header.plugins.iter().eq(order.iter());
                if !fits || save.header.tick != tick.0 {
                    return None;
                }
                self.simulation.join(save.clone()).ok()?;
                if self.tick() != tick {
                    return None;
                }
                self.confirmed.copied(save);
                if let Some(arrival) = &mut self.arrival {
                    *arrival = Arrival::default();
                    None
                } else {
                    Some(self.mend.mended_all(tick))
                }
            }
            Some(Come::Shards(shards, bytes)) => {
                let snapshot = ShardSnapshot::read(&bytes).ok()?;
                let report = self.simulation.repair(&self.shards, &snapshot).ok()?;
                self.confirmed.repaired(self.tick(), snapshot);
                Some(self.mend.mended(self.tick(), shards, report))
            }
        };
        self.compare.repaired(self.tick());
        self.events.extend(repair.map(SessionEvent::Repaired));
        Some(())
    }

    /// Tells the host what a newcomer has, once for each copy and as soon as it has caught up.
    fn tell(&mut self, link: &mut dyn Transport) {
        let mut waiting = self.journal.after(self.simulation.sim().world().tick());
        let (ahead, last) = (waiting.len(), waiting.next_back());
        if last.is_some_and(|last| ahead > usize::from(last.delay)) {
            return;
        }
        let Some(arrival) = &mut self.arrival else {
            return;
        };
        if arrival.told.is_none()
            && let Some(arrived) = arrival.compared
        {
            arrival.told = Some(arrived);
            // The answer is the same message, or a newer copy.
            self.mend.ask(arrived.tick, None);
            let message = Message::Arrived(arrived);
            send(link, self.host, Channel::Ordered, &message);
        }
    }

    /// Sends the new commands at once, and every few ticks how far this machine is. It says that also while it makes no
    /// tick, so that the host does not take it for gone.
    fn report(&mut self, now: Duration, link: &mut dyn Transport) {
        // After a repair of the whole state this machine makes some ticks again.
        let made = self.tick().max(self.reported);
        let unsent = std::mem::take(&mut self.unsent);
        let more = made.0 >= self.reported.0 + self.numbers.report_every;
        let long_ago = now.saturating_sub(self.spoke) >= self.rules.drop_after / 4;
        if unsent.is_empty() && !more && !long_ago {
            return;
        }
        self.reported = made;
        self.spoke = now;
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
