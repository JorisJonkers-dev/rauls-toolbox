// SPDX-License-Identifier: GPL-3.0-only

//! The one way to change state inside a tick.

use nvdata_resolve::FormId;

use crate::event::{EventLog, EventSeq, Origin};
use crate::form::Forms;
use crate::ids::Tick;
use crate::schedule::Access;
use crate::store::{Store, StoreKey, StoreMut};
use crate::stores::Stores;

/// The state and the event log, in the hands of one writer for one tick.
///
/// It exists so that every change and every event carries the same [`Origin`] without the code that writes having to
/// pass it along: a command, a system and a script each get their own `Change`, and the functions of a domain take
/// one as their first argument. So a command and a script write through the same functions.
pub struct Change<'a, E> {
    stores: &'a mut Stores,
    events: &'a mut EventLog<E>,
    tick: Tick,
    origin: Origin,
    /// What a system stated, when a system writes.
    stated: Option<&'a Access>,
    wrote: Wrote<'a>,
}

/// Whether anything was written or said: noted here, or with the writer that a script got its own from.
enum Wrote<'a> {
    Here(bool),
    There(&'a mut bool),
}

impl Wrote<'_> {
    const fn flag(&mut self) -> &mut bool {
        match self {
            Self::Here(flag) => flag,
            Self::There(flag) => flag,
        }
    }
}

impl<'a, E> Change<'a, E> {
    /// A writer that may touch every store. The event log starts `tick`, if it did not yet.
    ///
    /// A world makes its own; this is for the tests of a domain, which own their stores.
    pub fn new(
        stores: &'a mut Stores,
        events: &'a mut EventLog<E>,
        tick: Tick,
        origin: Origin,
    ) -> Self {
        events.begin(tick);
        Self {
            stores,
            events,
            tick,
            origin,
            stated: None,
            wrote: Wrote::Here(false),
        }
    }

    /// Whether anything was written or said through this writer, or through one that a script got from it.
    pub(crate) const fn wrote(&mut self) -> bool {
        *self.wrote.flag()
    }

    /// The same for a system, which may touch only what it stated.
    pub(crate) fn of_system(mut self, stated: &'a Access) -> Self {
        self.stated = Some(stated);
        self
    }

    /// The tick that is being made.
    #[must_use]
    pub const fn tick(&self) -> Tick {
        self.tick
    }

    /// Who is writing.
    #[must_use]
    pub const fn origin(&self) -> &Origin {
        &self.origin
    }

    /// Every form there is. What it gives cannot be held while something is written: ask again after that.
    #[must_use]
    pub fn forms(&self) -> Forms<'_> {
        self.stores.forms()
    }

    /// A store, to read it.
    ///
    /// # Panics
    ///
    /// Panics when a system reads a store that its [`Access`] does not state, and like [`Stores::get`].
    #[must_use]
    pub fn read<T: 'static>(&self, key: StoreKey<T>) -> &Store<T> {
        if let Some(stated) = self.stated {
            assert!(
                stated.may_read(key.id()),
                "{} reads the store `{}` and did not state it",
                self.who(),
                key.id()
            );
        }
        self.stores.get(key)
    }

    /// A store, to write to it. Every change is marked with the tick and with who is writing.
    ///
    /// # Panics
    ///
    /// Panics when a system writes to a store that its [`Access`] does not state, and like [`Stores::get`].
    pub fn write<T: 'static>(&mut self, key: StoreKey<T>) -> StoreMut<'_, T> {
        if let Some(stated) = self.stated {
            assert!(
                stated.may_write(key.id()),
                "{} writes to the store `{}` and did not state it",
                self.who(),
                key.id()
            );
        }
        self.stores
            .get_mut(key)
            .at(self.tick, &self.origin)
            .telling(self.wrote.flag())
    }

    /// Says what happened. The result can be the cause of later events.
    pub fn emit(&mut self, event: E) -> EventSeq {
        *self.wrote.flag() = true;
        self.events.push(self.origin.clone(), None, event)
    }

    /// Says what happened because of an earlier event.
    pub fn emit_because(&mut self, cause: EventSeq, event: E) -> EventSeq {
        *self.wrote.flag() = true;
        self.events.push(self.origin.clone(), Some(cause), event)
    }

    /// What happened so far, in this tick and in the ticks that are still kept.
    #[must_use]
    pub const fn events(&self) -> &EventLog<E> {
        self.events
    }

    /// The same state in the hands of the script of `form`, for as long as that script runs. What it changes carries
    /// [`Origin::Script`].
    ///
    /// # Panics
    ///
    /// Panics when a system asks that did not state that it runs scripts.
    pub fn for_script(&mut self, form: FormId) -> Change<'_, E> {
        if let Some(stated) = self.stated {
            assert!(
                stated.may_run_scripts(),
                "{} runs a script and did not state it",
                self.who()
            );
        }
        Change {
            stores: self.stores,
            events: self.events,
            tick: self.tick,
            origin: Origin::Script(form),
            stated: None,
            wrote: Wrote::There(self.wrote.flag()),
        }
    }

    fn who(&self) -> String {
        match &self.origin {
            Origin::System(id) => format!("the system `{id}`"),
            other => format!("{other:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::CommandSource;
    use crate::form::testing::{Chest, chest, load};
    use crate::ids::SystemId;
    use crate::store::Mark;
    use std::sync::Arc;

    const DOORS: StoreKey<bool> = StoreKey::new("test.doors");
    const LOCKS: StoreKey<u8> = StoreKey::new("test.locks");
    const PLAYER: Origin = Origin::Command {
        source: CommandSource::Input,
        seq: 4,
    };

    fn form(local: u32) -> FormId {
        FormId::from_parts(1, local).unwrap()
    }

    fn state() -> (Stores, EventLog<&'static str>) {
        let mut stores = Stores::new();
        stores.add(DOORS).unwrap();
        stores.add(LOCKS).unwrap();
        (stores, EventLog::new(4, EventSeq(0)))
    }

    /// What a domain offers: one function for commands and scripts alike.
    fn open(change: &mut Change<'_, &'static str>, door: FormId) {
        change.write(DOORS).insert(door, true);
        change.emit("opened");
    }

    #[test]
    fn a_writer_sees_the_forms_of_its_world() {
        let loaded = load(&[("Base.esm", &[], &[chest(0x12, 3)])]);
        let mut stores = Stores::with_forms(Arc::new(loaded.table));
        let mut events = EventLog::new(1, EventSeq(0));
        let mut change: Change<'_, ()> = Change::new(&mut stores, &mut events, Tick(1), PLAYER);
        let of_the_plugin = |change: &Change<'_, ()>| {
            let id = FormId::from_parts(0, 0x12).unwrap();
            change.forms().get::<Chest>(id).map(|chest| chest.count)
        };
        assert_eq!(of_the_plugin(&change), Some(3));
        assert_eq!(of_the_plugin(&change.for_script(form(1))), Some(3));
    }

    #[test]
    fn a_change_and_its_event_carry_who_wrote() {
        let (mut stores, mut events) = state();
        let mut change = Change::new(&mut stores, &mut events, Tick(3), PLAYER);
        assert_eq!((change.tick(), change.origin()), (Tick(3), &PLAYER));
        open(&mut change, form(1));
        let script = Origin::Script(form(9));
        open(&mut change.for_script(form(9)), form(2));
        assert_eq!(change.read(DOORS).len(), 2);

        let mark = |origin: &Origin| Mark {
            tick: Tick(3),
            origin: origin.clone(),
        };
        assert_eq!(stores.get(DOORS).mark(form(1)), Some(&mark(&PLAYER)));
        assert_eq!(stores.get(DOORS).mark(form(2)), Some(&mark(&script)));
        let said: Vec<_> = events
            .since(EventSeq(0))
            .unwrap()
            .map(|record| (record.tick, record.origin.clone(), record.event))
            .collect();
        assert_eq!(
            said,
            [(Tick(3), PLAYER, "opened"), (Tick(3), script, "opened")]
        );
    }

    #[test]
    fn an_event_can_name_the_event_that_led_to_it() {
        let (mut stores, mut events) = state();
        let mut change = Change::new(&mut stores, &mut events, Tick(1), PLAYER);
        let knock = change.emit("knocked");
        let answer = change.emit_because(knock, "answered");
        assert_eq!(change.events().get(knock).unwrap().cause, None);
        assert_eq!(change.events().began_with(answer).unwrap().seq, knock);
    }

    #[test]
    fn a_writer_knows_whether_it_wrote_or_said_anything() {
        let (mut stores, mut events) = state();
        stores
            .get_mut(DOORS)
            .at(Tick(0), &PLAYER)
            .insert(form(1), false);
        let mut change = Change::new(&mut stores, &mut events, Tick(1), PLAYER);
        assert_eq!(change.read(DOORS).get(form(1)), Some(&false));
        assert_eq!(change.write(DOORS).remove(form(5)), None);
        assert!(!change.wrote());
        change.write(DOORS).remove(form(1));
        assert!(change.wrote());

        let mut change = Change::new(&mut stores, &mut events, Tick(1), PLAYER);
        change.emit("knocked");
        assert!(change.wrote());

        let mut change = Change::new(&mut stores, &mut events, Tick(1), PLAYER);
        let knock = change.events().end();
        change.for_script(form(9)).emit_because(knock, "answered");
        assert!(change.wrote());
    }

    fn as_system<'a>(
        stores: &'a mut Stores,
        events: &'a mut EventLog<&'static str>,
        stated: &'a Access,
    ) -> Change<'a, &'static str> {
        let origin = Origin::System(SystemId("latch"));
        Change::new(stores, events, Tick(1), origin).of_system(stated)
    }

    #[test]
    fn a_system_touches_what_it_stated() {
        let (mut stores, mut events) = state();
        let stated = Access::new().reads(LOCKS).writes(DOORS);
        let mut change = as_system(&mut stores, &mut events, &stated);
        assert!(change.read(LOCKS).is_empty());
        assert!(change.read(DOORS).is_empty());
        change.write(DOORS).insert(form(1), false);
    }

    #[test]
    #[should_panic(
        expected = "the system `latch` reads the store `test.locks` and did not state it"
    )]
    fn a_system_cannot_read_what_it_did_not_state() {
        let (mut stores, mut events) = state();
        let stated = Access::new().writes(DOORS);
        let _ = as_system(&mut stores, &mut events, &stated).read(LOCKS);
    }

    #[test]
    #[should_panic(
        expected = "the system `latch` writes to the store `test.locks` and did not state it"
    )]
    fn a_system_cannot_write_what_it_only_reads() {
        let (mut stores, mut events) = state();
        let stated = Access::new().reads(LOCKS);
        let _ = as_system(&mut stores, &mut events, &stated).write(LOCKS);
    }

    #[test]
    #[should_panic(expected = "the system `latch` runs a script and did not state it")]
    fn a_system_cannot_run_a_script_without_stating_it() {
        let (mut stores, mut events) = state();
        let stated = Access::new().writes(DOORS);
        let _ = as_system(&mut stores, &mut events, &stated).for_script(form(1));
    }

    #[test]
    fn a_system_that_runs_scripts_may_touch_everything() {
        let (mut stores, mut events) = state();
        let stated = Access::new().runs_scripts();
        let mut change = as_system(&mut stores, &mut events, &stated);
        change.write(LOCKS).insert(form(1), 3);
        open(&mut change.for_script(form(7)), form(1));
        assert_eq!(change.read(LOCKS).get(form(1)), Some(&3));
    }
}
