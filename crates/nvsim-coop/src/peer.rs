// SPDX-License-Identifier: GPL-3.0-only

//! A machine that follows the host.

use std::collections::BTreeSet;
use std::fmt;
use std::num::NonZeroU32;
use std::time::Duration;

use nvsim_core::{Answer, Answered, CommandSource, PeerId, Tick};
use nvsim_game::{Command, Simulation};
use nvsim_net::{
    Batch, Channel, Commands, Incoming, LinkId, Message, Numbered, Rules, Transport, WhyOver,
    limits,
};

use crate::event::{NotSent, Outcome, SessionEvent};
use crate::host::send;
use crate::journal::{BatchJournal, Closed, written};
use crate::numbers::Numbers;
use crate::pace::Pace;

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
    /// The batches whose tick is not made.
    journal: BatchJournal,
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
        Self {
            pace: pace(&rules),
            reported: simulation.sim().world().tick(),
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
            } else if self.journal.after(self.tick()).len() > self.numbers.batches_kept {
                self.give_up(WhyOver::Behind, link);
            } else if self.make_ticks(now).is_none() {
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
    fn make_ticks(&mut self, now: Duration) -> Option<()> {
        let mut due = self.pace.due(now);
        for _ in 0..self.numbers.catch_up {
            let waiting = self.journal.after(self.tick());
            let behind = waiting.clone().next_back();
            let behind = behind.is_some_and(|last| waiting.len() > usize::from(last.delay));
            if due == 0 && !behind {
                break;
            }
            if waiting.len() == 0 {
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
        self.journal.drop_through(self.tick());
        Some(())
    }

    /// Sends the new commands at once, and every few ticks how far this machine is.
    fn report(&mut self, link: &mut dyn Transport) {
        let made = self.tick();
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
