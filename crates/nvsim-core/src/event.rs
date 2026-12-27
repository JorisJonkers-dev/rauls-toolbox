// SPDX-License-Identifier: GPL-3.0-only

//! What happened, for everyone who wants to know.

use std::collections::VecDeque;
use std::fmt;

use nvdata_resolve::FormId;

use crate::command::CommandSource;
use crate::ids::{SystemId, Tick};

/// The number of an event. It rises by one with each event and never repeats within a session, so it is also a position
/// in the log.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventSeq(pub u64);

/// Who changed something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// A command.
    Command {
        /// Who sent it.
        source: CommandSource,
        /// Its number among those of the source.
        seq: u64,
    },
    /// The script of this form.
    Script(FormId),
    /// A part of the simulation.
    System(SystemId),
}

/// One event with where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventRecord<E> {
    /// The tick in which it happened.
    pub tick: Tick,
    /// Its number.
    pub seq: EventSeq,
    /// The event that led to it, when there is one.
    pub cause: Option<EventSeq>,
    /// Who changed something.
    pub origin: Origin,
    /// What happened.
    pub event: E,
}

/// A position from which the log cannot go on: the reader fell so far behind that events it did not read are gone, or
/// the position comes from another session. The reader has to start again from the present state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Expired {
    /// The oldest event that is still there.
    pub oldest: EventSeq,
}

impl fmt::Display for Expired {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the position is not in the log, whose oldest event has number {}",
            self.oldest.0
        )
    }
}

impl std::error::Error for Expired {}

/// The events of the last ticks, of all domains, in the order in which they happened.
#[derive(Debug, Clone)]
pub struct EventLog<E> {
    records: VecDeque<EventRecord<E>>,
    /// The number of the next event.
    next: EventSeq,
    now: Tick,
    /// How many ticks before the present one are kept.
    keep: u64,
}

impl<E> EventLog<E> {
    /// An empty log that keeps the events of the present tick and of `keep` ticks before it. `next` is the number of the
    /// first event: 0 in a new session. After a load the number goes on, so that no position of before the load is
    /// taken for one after it.
    #[must_use]
    pub const fn new(keep: u64, next: EventSeq) -> Self {
        Self {
            records: VecDeque::new(),
            next,
            now: Tick(0),
            keep,
        }
    }

    /// Starts a tick, and forgets the events that are too old.
    pub fn begin(&mut self, tick: Tick) {
        self.now = tick;
        while self
            .records
            .front()
            .is_some_and(|record| record.tick.0.saturating_add(self.keep) < tick.0)
        {
            self.records.pop_front();
        }
    }

    /// Adds an event of the present tick and returns its number, which can be the cause of others.
    pub fn push(&mut self, origin: Origin, cause: Option<EventSeq>, event: E) -> EventSeq {
        let seq = self.next;
        self.next = EventSeq(seq.0 + 1);
        self.records.push_back(EventRecord {
            tick: self.now,
            seq,
            cause,
            origin,
            event,
        });
        seq
    }

    /// Takes over the events of the present tick from a log of which this one is a copy.
    pub(crate) fn push_again(&mut self, events: &[EventRecord<E>])
    where
        E: Clone,
    {
        self.records.extend(events.iter().cloned());
        if let Some(last) = events.last() {
            self.next = EventSeq(last.seq.0 + 1);
        }
    }

    /// The events of the present tick.
    pub(crate) fn of_the_tick(&self) -> impl Iterator<Item = &EventRecord<E>> {
        let from = self
            .records
            .partition_point(|record| record.tick < self.now);
        self.records.range(from..)
    }

    /// The position after the last event. A new reader starts here, and one that read everything goes on from here.
    #[must_use]
    pub const fn end(&self) -> EventSeq {
        self.next
    }

    fn oldest(&self) -> EventSeq {
        self.records.front().map_or(self.next, |record| record.seq)
    }

    /// The events from the position `from` on. A reader keeps its own position: [`EventLog::end`] after it has read.
    ///
    /// # Errors
    ///
    /// Returns [`Expired`] when events from that position on are already forgotten, or when this log never reached it.
    pub fn since(
        &self,
        from: EventSeq,
    ) -> Result<impl ExactSizeIterator<Item = &EventRecord<E>>, Expired> {
        let oldest = self.oldest();
        let skip = from.0.checked_sub(oldest.0).ok_or(Expired { oldest })?;
        let skip = usize::try_from(skip)
            .ok()
            .filter(|skip| *skip <= self.records.len())
            .ok_or(Expired { oldest })?;
        Ok(self.records.range(skip..))
    }

    /// The event with this number, while it is kept.
    #[must_use]
    pub fn get(&self, seq: EventSeq) -> Option<&EventRecord<E>> {
        let index = usize::try_from(seq.0.checked_sub(self.oldest().0)?).ok()?;
        self.records.get(index)
    }

    /// Follows the causes of an event back to the first one that is still kept. Its origin says who began it, such as
    /// the player whose command led to it. When the record that is returned has a cause itself, that cause is already
    /// forgotten and the start is not known.
    #[must_use]
    pub fn began_with(&self, seq: EventSeq) -> Option<&EventRecord<E>> {
        let mut record = self.get(seq)?;
        // A cause is always older, so this ends.
        while let Some(cause) = record.cause.filter(|cause| *cause < record.seq)
            && let Some(older) = self.get(cause)
        {
            record = older;
        }
        Some(record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::PeerId;

    const SYSTEM: Origin = Origin::System(SystemId("test"));

    fn numbers(log: &EventLog<u32>, from: u64) -> Result<Vec<u32>, Expired> {
        log.since(EventSeq(from))
            .map(|records| records.map(|record| record.event).collect())
    }

    #[test]
    fn every_reader_goes_on_from_its_own_position() {
        let mut log = EventLog::new(10, EventSeq(0));
        log.begin(Tick(1));
        log.push(SYSTEM, None, 10);
        let position = log.end();
        log.push(SYSTEM, None, 11);
        log.push(SYSTEM, None, 12);
        assert_eq!(numbers(&log, 0), Ok(vec![10, 11, 12]));
        assert_eq!(numbers(&log, position.0), Ok(vec![11, 12]));
        assert_eq!(numbers(&log, log.end().0), Ok(vec![]));
        // A position of another session would wait for events that already happened.
        let oldest = EventSeq(0);
        assert_eq!(numbers(&log, log.end().0 + 1), Err(Expired { oldest }));
        assert_eq!(numbers(&log, u64::MAX), Err(Expired { oldest }));
    }

    #[test]
    fn a_reader_that_fell_behind_is_told() {
        let mut log = EventLog::new(2, EventSeq(5));
        for tick in 1..=5 {
            log.begin(Tick(tick));
            log.push(SYSTEM, None, u32::try_from(tick).unwrap());
        }
        assert_eq!(numbers(&log, 7), Ok(vec![3, 4, 5]));
        let expired = Expired {
            oldest: EventSeq(7),
        };
        assert_eq!(numbers(&log, 6), Err(expired));
        // Without events nothing is missing, and an old position is still too old.
        log.begin(Tick(100));
        assert_eq!(numbers(&log, 10), Ok(vec![]));
        assert_eq!(numbers(&log, 9).unwrap_err().oldest, EventSeq(10));
    }

    #[test]
    fn the_causes_lead_back_to_the_command_that_began_it() {
        let mut log = EventLog::new(1, EventSeq(0));
        log.begin(Tick(1));
        let command = Origin::Command {
            source: CommandSource::Peer(PeerId(2)),
            seq: 9,
        };
        let shot = log.push(command.clone(), None, 0);
        log.push(SYSTEM, None, 1);
        let hit = log.push(SYSTEM, Some(shot), 2);
        log.begin(Tick(2));
        let death = log.push(SYSTEM, Some(hit), 3);
        assert_eq!(log.began_with(death).unwrap().origin, command);
        // When the start is forgotten, the oldest known cause is given.
        log.begin(Tick(3));
        let oldest = log.began_with(death).unwrap();
        assert_eq!((oldest.seq, oldest.cause), (death, Some(hit)));
        assert_eq!(log.began_with(shot), None);
    }
}
