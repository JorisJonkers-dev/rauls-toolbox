// SPDX-License-Identifier: GPL-3.0-only

//! What a mod is told after a tick.

use std::collections::{BTreeMap, VecDeque};

use nvdata_resolve::{FormId, LoadOrder};
use nvsim_core::{Answer, Answered, CommandSource, EventRecord, ProjectionDelta, Tick};
use nvsim_script::Value;

use crate::border::cross_all;
use crate::manifest::{Interest, Scope};
use crate::offer::Offered;

/// A kind of event: its place among those that the [`Offer`](crate::Offer) lists. The number counts
/// for one session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventKind(pub u32);

/// A kind of row: its place among the projections that the [`Offer`](crate::Offer) lists. The
/// number counts for one session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RowKind(pub u32);

/// An event of the game in the words that mods have for it. Whoever runs the host makes it from the
/// event of the simulation, inside the same [`EventRecord`].
#[derive(Debug, Clone, PartialEq)]
pub struct Happened {
    /// Its kind.
    pub kind: EventKind,
    /// The form that it is about.
    pub about: Option<FormId>,
    /// What there is to say about it.
    pub values: Vec<Value>,
}

/// A row that changed.
#[derive(Debug, Clone, PartialEq)]
pub struct RowChange {
    /// Its kind.
    pub kind: RowKind,
    /// The form that it is about.
    pub form: FormId,
    /// What became of it.
    pub change: Changed,
}

/// What became of a row.
#[derive(Debug, Clone, PartialEq)]
pub enum Changed {
    /// It is new.
    Added(Vec<Value>),
    /// It has these values now.
    Changed(Vec<Value>),
    /// It is gone.
    Removed,
}

/// The ticket of a call that writes. It is the number of the command among those of the mod.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ticket(pub u64);

/// What the simulation has to tell after a tick, for all mods.
#[derive(Debug, Clone, Copy, Default)]
pub struct News<'a> {
    /// The events of the tick in their order.
    pub events: &'a [EventRecord<Happened>],
    /// What changed among the rows of each kind that somebody wants.
    pub changes: &'a [(RowKind, ProjectionDelta<Vec<Value>>)],
    /// What became of the commands of the tick, of every source.
    pub answers: &'a [Answered],
}

/// What one mod is told in one call.
#[derive(Debug, Clone, PartialEq)]
pub struct Delivery {
    /// The tick that was just made.
    pub tick: Tick,
    /// What became of the calls that write, by their ticket.
    pub answers: Vec<(Ticket, Answer)>,
    /// The events that the mod wants to be told about, the oldest first.
    pub events: Vec<EventRecord<Happened>>,
    /// The changes of the rows that the mod wants to be told about, the oldest first. A row that
    /// changed more than once since the mod was told is here once, as it is now. It can be gone
    /// before the mod knew that it was there.
    pub changes: Vec<RowChange>,
    /// Something happened that the mod will never be told. It has to read how things are now.
    pub missing: bool,
    /// Not everything fitted. The rest comes with the next tick.
    pub more: bool,
}

/// How many deliveries of events can wait for a mod. One that falls further behind is not told what
/// it missed, only that it did: old news costs memory, and helps nobody.
const MOST_BEHIND: usize = 4;

/// How many changed rows can wait for a mod. Each row waits only once, so this is more than all
/// rows of the loaded part of a world, and it only stops a mod that never gets to them.
const MOST_ROWS_BEHIND: usize = 64 * 1024;

/// What waits for one mod.
#[derive(Debug, Default)]
pub struct Mailbox {
    /// The events it wants: a kind, and the form when it is about one only.
    events: Vec<(EventKind, Option<FormId>)>,
    rows: Vec<(RowKind, Option<FormId>)>,
    answers: Vec<(Ticket, Answer)>,
    /// The events that wait, the oldest first.
    happened: VecDeque<EventRecord<Happened>>,
    /// The rows that wait, in the order in which they first changed, and what became of each.
    order: VecDeque<(RowKind, FormId)>,
    changed: BTreeMap<(RowKind, FormId), Changed>,
    missing: bool,
    /// Whether the mod was told anything yet.
    told: bool,
}

impl Mailbox {
    /// The mailbox of a mod with these wishes. The names are checked before, and `unmet` gets the
    /// scopes that name a plugin which is not in the load order: nothing will ever come for them.
    pub fn new(
        order: &LoadOrder,
        (events, wanted_events): (&[Offered], &[Interest]),
        (rows, wanted_rows): (&[Offered], &[Interest]),
        unmet: &mut Vec<Scope>,
    ) -> Self {
        let mut wants = |offered: &[Offered], wanted: &[Interest]| {
            let wants = wanted.iter().filter_map(|Interest { kind, scope }| {
                let form = match scope {
                    Scope::All => None,
                    Scope::Form(key) => {
                        let Ok(form) = order.from_key(key) else {
                            unmet.push(scope.clone());
                            return None;
                        };
                        Some(form)
                    }
                };
                let place = offered.iter().position(|offered| offered.name == *kind)?;
                Some((u32::try_from(place).ok()?, form))
            });
            wants.collect::<Vec<_>>()
        };
        let events = wants(events, wanted_events).into_iter();
        let events = events
            .map(|(place, form)| (EventKind(place), form))
            .collect();
        let rows = wants(rows, wanted_rows).into_iter();
        let rows = rows.map(|(place, form)| (RowKind(place), form)).collect();
        Self {
            events,
            rows,
            ..Self::default()
        }
    }

    /// Puts in what of the news is for the mod that sends as `source`. `most` is the size of one
    /// delivery.
    pub fn put(&mut self, source: &CommandSource, news: &News<'_>, most: usize) {
        let own = news
            .answers
            .iter()
            .filter(|answered| answered.source == *source);
        let own = own.map(|answered| (Ticket(answered.seq), answered.answer.clone()));
        self.answers.extend(own);
        // A mod that never gets to its events can still send commands.
        let old = self.answers.len();
        let old = old.saturating_sub(most.saturating_mul(MOST_BEHIND));
        if old > 0 {
            self.answers.drain(..old);
            self.missing = true;
        }
        for record in news.events {
            let Happened { kind, about, .. } = record.event;
            if wants(&self.events, kind, about) {
                self.put_event(record);
            }
        }
        for (kind, delta) in news.changes {
            if self.rows.iter().any(|(wanted, _)| wanted == kind) {
                if delta.full {
                    // The world does not remember what changed since the mod was last told. All rows
                    // are here again, so none has to wait.
                    self.missing |= self.told;
                    self.order.retain(|(waiting, _)| waiting != kind);
                    self.changed.retain(|(waiting, _), _| waiting != kind);
                }
                self.put_changes(*kind, delta);
            }
        }
        if self.happened.len() > most.saturating_mul(MOST_BEHIND) {
            self.happened.clear();
            self.missing = true;
        }
        if self.order.len() > MOST_ROWS_BEHIND {
            self.order.clear();
            self.changed.clear();
            self.missing = true;
        }
    }

    fn put_event(&mut self, record: &EventRecord<Happened>) {
        let Ok(values) = cross_all(record.event.values.iter().cloned()) else {
            self.missing = true;
            return;
        };
        let mut record = record.clone();
        record.event.values = values;
        self.happened.push_back(record);
    }

    fn put_changes(&mut self, kind: RowKind, delta: &ProjectionDelta<Vec<Value>>) {
        let added = delta.added.iter().map(|(form, row)| {
            let row = cross_all(row.iter().cloned());
            (*form, row.map(Changed::Added))
        });
        let changed = delta.changed.iter().map(|(form, row)| {
            let row = cross_all(row.iter().cloned());
            (*form, row.map(Changed::Changed))
        });
        let removed = delta
            .removed
            .iter()
            .map(|form| (*form, Ok(Changed::Removed)));
        for (form, change) in added.chain(changed).chain(removed) {
            if !wants(&self.rows, kind, Some(form)) {
                continue;
            }
            match change {
                Ok(change) => self.put_change((kind, form), change),
                Err(_) => self.missing = true,
            }
        }
    }

    /// A row that changes again while it waits is told once, as it is now.
    fn put_change(&mut self, row: (RowKind, FormId), change: Changed) {
        let before = self.changed.remove(&row);
        if before.is_none() {
            self.order.push_back(row);
        }
        let change = match (before, change) {
            // The mod does not know the row yet.
            (Some(Changed::Added(_)), Changed::Changed(values)) => Changed::Added(values),
            (_, change) => change,
        };
        self.changed.insert(row, change);
    }

    /// Whether there is something to tell the mod.
    pub fn has_some(&self) -> bool {
        let waits = !self.happened.is_empty() || !self.order.is_empty();
        self.missing || waits || !self.answers.is_empty()
    }

    /// What the mod is told next, with at most `most` events and changes. `None` when there is
    /// nothing to tell.
    pub fn take(&mut self, tick: Tick, most: usize) -> Option<Delivery> {
        if !self.has_some() {
            return None;
        }
        self.told = true;
        self.answers.sort_by_key(|(ticket, _)| *ticket);
        // Half of the room is for events, and more when the rows do not need it.
        let room = most.saturating_sub(self.order.len());
        let events = self.happened.len().min(room.max(most.div_ceil(2)));
        let changes = self.order.len().min(most - events);
        let rows = &mut self.changed;
        let changes = self.order.drain(..changes).filter_map(|(kind, form)| {
            let change = rows.remove(&(kind, form))?;
            Some(RowChange { kind, form, change })
        });
        Some(Delivery {
            tick,
            answers: std::mem::take(&mut self.answers),
            changes: changes.collect(),
            events: self.happened.drain(..events).collect(),
            missing: std::mem::take(&mut self.missing),
            more: !self.happened.is_empty() || !self.order.is_empty(),
        })
    }

    /// Something will never be told to the mod.
    pub fn miss(&mut self) {
        self.missing = true;
    }

    /// Puts in the answer to a ticket whose command the simulation never saw.
    pub fn answer(&mut self, ticket: Ticket, answer: Answer) {
        self.answers.push((ticket, answer));
    }

    /// Takes the answer to this ticket out, because the mod did not send the command.
    pub fn forget_answer(&mut self, ticket: Ticket) {
        self.answers.retain(|(waiting, _)| *waiting != ticket);
    }

    /// Everything before this is over: what waited is dropped, and the mod is told that it was.
    pub fn start_again(&mut self) {
        self.answers.clear();
        self.happened.clear();
        self.order.clear();
        self.changed.clear();
        self.missing = true;
    }
}

/// Whether something of this kind about this form is wanted.
fn wants<K: PartialEq + Copy>(
    wanted: &[(K, Option<FormId>)],
    kind: K,
    about: Option<FormId>,
) -> bool {
    let mut wanted = wanted.iter();
    wanted.any(|(wanted, form)| *wanted == kind && (form.is_none() || *form == about))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvsim_core::{EventSeq, Level, Origin, Permission, SystemId};

    const READ: Permission = Permission::new("world", Level::Read);
    const EVENTS: [Offered; 2] = [
        Offered {
            name: "moved",
            permission: READ,
        },
        Offered {
            name: "gone",
            permission: READ,
        },
    ];
    const ROWS: [Offered; 1] = [Offered {
        name: "places",
        permission: READ,
    }];

    fn form(local: u32) -> FormId {
        FormId::from_parts(0, local).unwrap()
    }

    fn interest(kind: &str, scope: &str) -> Interest {
        Interest {
            kind: kind.to_owned(),
            scope: scope.parse().unwrap(),
        }
    }

    fn mailbox(events: &[Interest], rows: &[Interest]) -> (Mailbox, Vec<Scope>) {
        let order = LoadOrder::from_names(["Made Up.esm"]).unwrap();
        let mut unmet = Vec::new();
        let mailbox = Mailbox::new(&order, (&EVENTS, events), (&ROWS, rows), &mut unmet);
        (mailbox, unmet)
    }

    fn event(seq: u64, kind: u32, about: u32, value: f64) -> EventRecord<Happened> {
        EventRecord {
            tick: Tick(1),
            seq: EventSeq(seq),
            cause: None,
            origin: Origin::System(SystemId("a test")),
            event: Happened {
                kind: EventKind(kind),
                about: Some(form(about)),
                values: vec![Value::Float(value)],
            },
        }
    }

    fn delta(full: bool, added: &[u32], changed: &[u32]) -> ProjectionDelta<Vec<Value>> {
        let rows = |forms: &[u32]| {
            let rows = forms
                .iter()
                .map(|local| (form(*local), vec![Value::Int(1)]));
            rows.collect()
        };
        ProjectionDelta {
            tick: Tick(1),
            events: EventSeq(0),
            full,
            added: rows(added),
            changed: rows(changed),
            removed: vec![form(9)],
        }
    }

    const ME: CommandSource = CommandSource::Console;

    fn seqs(delivery: &Delivery) -> Vec<u64> {
        delivery.events.iter().map(|record| record.seq.0).collect()
    }

    #[test]
    fn a_mod_is_told_of_the_kinds_and_the_forms_it_wants_and_of_each_thing_once() {
        let wanted = [
            interest("moved", "Made Up.esm:000005"),
            interest("gone", "all"),
            interest("gone", "Made Up.esm:000005"),
        ];
        let (mut mail, unmet) = mailbox(&wanted, &[interest("places", "Made Up.esm:000007")]);
        assert_eq!(unmet, []);
        let events = [
            event(0, 0, 5, 0.0),
            event(1, 0, 6, 0.0),
            event(2, 1, 5, 0.0),
            event(3, 1, 6, 0.0),
        ];
        let changes = [(RowKind(0), delta(false, &[6, 7], &[8]))];
        let news = News {
            events: &events,
            changes: &changes,
            answers: &[],
        };
        mail.put(&ME, &news, 10);
        let delivery = mail.take(Tick(1), 10).unwrap();
        assert_eq!(seqs(&delivery), [0, 2, 3]);
        let change = Changed::Added(vec![Value::Int(1)]);
        let (kind, form) = (RowKind(0), form(7));
        assert_eq!(delivery.changes, [RowChange { kind, form, change }]);
        assert!(!delivery.missing && !delivery.more);
        assert_eq!(mail.take(Tick(2), 10), None);
    }

    #[test]
    fn a_scope_in_a_plugin_that_is_not_there_is_reported_and_brings_nothing() {
        let (mut mail, unmet) = mailbox(&[interest("moved", "Other.esp:000005")], &[]);
        assert_eq!(unmet, ["Other.esp:000005".parse().unwrap()]);
        let events = [event(0, 0, 5, 0.0)];
        let news = News {
            events: &events,
            ..News::default()
        };
        mail.put(&ME, &news, 10);
        assert_eq!(mail.take(Tick(1), 10), None);
    }

    #[test]
    fn what_does_not_fit_comes_next_with_a_mark_and_in_its_order() {
        let (mut mail, _) = mailbox(&[interest("moved", "all")], &[interest("places", "all")]);
        let events: Vec<_> = (0..3).map(|seq| event(seq, 0, 1, 0.0)).collect();
        let changes = [(RowKind(0), delta(false, &[1], &[2]))];
        let news = News {
            events: &events,
            changes: &changes,
            answers: &[],
        };
        mail.put(&ME, &news, 4);
        let first = mail.take(Tick(1), 4).unwrap();
        assert_eq!(
            (seqs(&first), first.changes.len(), first.more),
            (vec![0, 1], 2, true)
        );
        let next = mail.take(Tick(2), 4).unwrap();
        assert_eq!(
            (seqs(&next), next.changes.len(), next.more),
            (vec![2], 1, false)
        );
        assert_eq!(next.changes[0].change, Changed::Removed);
        assert!(!first.missing && !next.missing);
    }

    #[test]
    fn a_mod_that_falls_too_far_behind_is_told_that_it_missed_something_and_goes_on() {
        let (mut mail, _) = mailbox(&[interest("moved", "all")], &[]);
        let events: Vec<_> = (0..9).map(|seq| event(seq, 0, 1, 0.0)).collect();
        let put = |mail: &mut Mailbox, events: &[_]| {
            let news = News {
                events,
                ..News::default()
            };
            mail.put(&ME, &news, 2);
        };
        // Four deliveries of two can wait, and one more is too much.
        put(&mut mail, &events[..8]);
        assert!(!mail.take(Tick(1), 2).unwrap().missing);
        put(&mut mail, &events[..3]);
        let delivery = mail.take(Tick(2), 2).unwrap();
        assert_eq!((delivery.events.len(), delivery.missing), (0, true));
        put(&mut mail, &events[8..]);
        let delivery = mail.take(Tick(3), 2).unwrap();
        assert_eq!((seqs(&delivery), delivery.missing), (vec![8], false));
    }

    #[test]
    fn nan_from_the_engine_does_not_reach_a_mod_and_is_a_gap() {
        let (mut mail, _) = mailbox(&[interest("moved", "all")], &[interest("places", "all")]);
        let mut delta = delta(false, &[1], &[]);
        delta.added[0].1 = vec![Value::Float(f64::NAN)];
        let changes = [(RowKind(0), delta)];
        let events = [event(0, 0, 1, f64::NAN), event(1, 0, 1, -0.0)];
        let news = News {
            events: &events,
            changes: &changes,
            answers: &[],
        };
        mail.put(&ME, &news, 10);
        let delivery = mail.take(Tick(1), 10).unwrap();
        assert!(delivery.missing);
        assert_eq!((seqs(&delivery), delivery.changes.len()), (vec![1], 1));
        let Value::Float(zero) = delivery.events[0].event.values[0] else {
            panic!("a number")
        };
        assert!(zero.is_sign_positive());
    }

    #[test]
    fn a_full_delta_is_a_gap_unless_it_is_the_first() {
        let (mut mail, _) = mailbox(&[], &[interest("places", "all")]);
        for (tick, missing) in [(1, false), (2, true)] {
            let changes = [(RowKind(0), delta(true, &[1], &[]))];
            let news = News {
                changes: &changes,
                ..News::default()
            };
            mail.put(&ME, &news, 10);
            assert_eq!(mail.take(Tick(tick), 10).unwrap().missing, missing);
        }
    }

    #[test]
    fn an_answer_goes_to_its_sender_only_and_does_not_count_to_the_size() {
        let (mut mail, _) = mailbox(&[interest("moved", "all")], &[]);
        let answer = |source, seq| Answered {
            source,
            seq,
            answer: Answer::Dropped,
        };
        let answers = [answer(CommandSource::Lab, 1), answer(ME, 2), answer(ME, 3)];
        let events = [event(0, 0, 1, 0.0)];
        let news = News {
            events: &events,
            answers: &answers,
            changes: &[],
        };
        mail.put(&ME, &news, 1);
        let delivery = mail.take(Tick(1), 1).unwrap();
        let tickets: Vec<u64> = delivery
            .answers
            .iter()
            .map(|(ticket, _)| ticket.0)
            .collect();
        assert_eq!((tickets, delivery.events.len()), (vec![2, 3], 1));

        mail.put(&ME, &news, 1);
        mail.start_again();
        let delivery = mail.take(Tick(2), 1).unwrap();
        assert!(delivery.missing && delivery.answers.is_empty() && delivery.events.is_empty());
    }
    #[test]
    fn answers_that_nobody_fetches_do_not_pile_up() {
        let (mut mail, _) = mailbox(&[], &[]);
        for seq in 0..20 {
            let answers = [Answered {
                source: ME,
                seq,
                answer: Answer::Dropped,
            }];
            let news = News {
                answers: &answers,
                ..News::default()
            };
            mail.put(&ME, &news, 2);
        }
        let delivery = mail.take(Tick(1), 2).unwrap();
        assert_eq!((delivery.answers.len(), delivery.missing), (8, true));
        assert_eq!(delivery.answers[0].0, Ticket(12));
    }

    #[test]
    fn a_world_of_rows_comes_in_parts_and_each_row_once_as_it_is_now() {
        let (mut mail, _) = mailbox(&[interest("moved", "all")], &[interest("places", "all")]);
        let put = |mail: &mut Mailbox, delta: ProjectionDelta<Vec<Value>>, events: &[_]| {
            let changes = [(RowKind(0), delta)];
            let news = News {
                events,
                changes: &changes,
                answers: &[],
            };
            mail.put(&ME, &news, 4);
        };
        let locals: Vec<u32> = (1..=100).collect();
        let mut all = delta(true, &locals, &[]);
        all.removed.clear();
        put(&mut mail, all, &[]);
        let row = |change: &RowChange| {
            let what = match &change.change {
                Changed::Added(values) => format!("added {values:?}"),
                Changed::Changed(values) => format!("changed {values:?}"),
                Changed::Removed => "gone".to_owned(),
            };
            let local = (1..=100).find(|local| form(*local) == change.form);
            format!("{} {what}", local.unwrap())
        };
        let first = mail.take(Tick(1), 4).unwrap();
        assert_eq!(
            (first.changes.len(), first.missing, first.more),
            (4, false, true)
        );

        // A row that was told, two that wait, and events that take half of the room.
        let mut later = delta(false, &[], &[]);
        later.removed = vec![form(6)];
        let changed = |local| (form(local), vec![Value::Int(7)]);
        later.changed = vec![changed(1), changed(5)];
        let events: Vec<_> = (0..3).map(|seq| event(seq, 0, 1, 0.0)).collect();
        put(&mut mail, later, &events);
        let next = mail.take(Tick(2), 4).unwrap();
        let rows: Vec<String> = next.changes.iter().map(row).collect();
        assert_eq!(
            (next.events.len(), rows),
            (2, vec!["5 added [Int(7)]".to_owned(), "6 gone".to_owned()])
        );
        let mut rest = Vec::new();
        while let Some(delivery) = mail.take(Tick(3), 4) {
            rest.extend(delivery.changes.iter().map(row));
        }
        assert_eq!((rest.len(), &*rest[94]), (95, "1 changed [Int(7)]"));
    }
}
