// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a game that starts from generated plugins, with a made-up world of references.

use std::cell::RefCell;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{
    Change, EventLog, EventSeq, Form, FormError, FormKind, FormKinds, FormRecord, FormTable, Forms,
    HashState, Origin, Start, StateHash, Stores, SystemId, Tick,
};
use nvsim_save::SessionKeys;
use nvsim_testkit::{Plugin, Plugins, id, schema};

use crate::capabilities::{
    Inventory, NullWorld, Quests, RecordingInventory, RecordingQuests, World,
};
use crate::{Around, Players, ScriptEvent};

/// A reference, of which the scripts know the object only.
pub struct Place(pub FormId);

impl Form for Place {
    const KIND: FormKind = FormKind::new(*b"REFR");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let base = record.form_id(*b"NAME", &record.need(*b"NAME")?)?;
        Ok(Self(base.expect("the tests name one")))
    }
}

impl HashState for Place {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.0);
    }
}

/// The world of these tests.
#[derive(Debug, Clone)]
pub struct Places;

impl Around for Places {
    type Event = ScriptEvent;

    fn base(forms: Forms<'_>, reference: FormId) -> Option<FormId> {
        forms.get::<Place>(reference).map(|place| place.0)
    }

    fn references(forms: Forms<'_>) -> impl Iterator<Item = FormId> {
        forms.ids_of::<Place>()
    }

    fn made(forms: Forms<'_>) -> impl Iterator<Item = FormId> {
        forms.made_ids_of::<Place>()
    }

    /// Those with an even id are.
    fn is_placed(_: &Change<'_, ScriptEvent>, reference: FormId) -> bool {
        reference.local().get().is_multiple_of(2)
    }

    fn world(_: &RefCell<Change<'_, ScriptEvent>>) -> impl World {
        NullWorld
    }

    /// Two, and nobody acted.
    fn players(_: &Change<'_, ScriptEvent>) -> Players {
        Players::new(None, [0x30, 0x31].map(|local| id(0, local)).to_vec())
    }

    /// The first of them has 4 of the object of the tests.
    fn inventory(_: &RefCell<Change<'_, ScriptEvent>>) -> Option<impl Inventory> {
        Some(RecordingInventory {
            held: [((id(0, 0x30), id(0, 7)), 4)].into(),
            ..RecordingInventory::default()
        })
    }

    /// The object of the tests is a quest at stage 7.
    fn quests(_: &RefCell<Change<'_, ScriptEvent>>) -> Option<impl Quests> {
        let stages = vec![(id(0, 7), 7, None)];
        Some(RecordingQuests {
            stages,
            ..RecordingQuests::default()
        })
    }
}

/// The forms of generated plugins.
pub struct Game {
    plugins: Plugins,
    pub table: Arc<FormTable>,
}

impl Game {
    pub fn new(plugins: &[Plugin<'_>]) -> Self {
        let plugins = Plugins::new(plugins);
        let mut kinds = FormKinds::new();
        crate::forms::register(&mut kinds);
        kinds.add::<Place>();
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
        assert_eq!(problems, []);
        let table = Arc::new(table);
        Self { plugins, table }
    }

    pub fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(self.plugins.order())
    }

    /// The stores of this game when it starts.
    pub fn stores(&self) -> Stores {
        let mut start = Start::new(&self.table);
        crate::stores::register(&mut start);
        start.finish().unwrap()
    }
}

/// Changes something in the first tick, and gives what was said.
pub fn change<T>(
    stores: &mut Stores,
    does: impl FnOnce(&mut Change<'_, ScriptEvent>) -> T,
) -> (T, Vec<ScriptEvent>) {
    let mut events = EventLog::new(4, EventSeq(0));
    let origin = Origin::System(SystemId("a rule"));
    let done = does(&mut Change::new(stores, &mut events, Tick(1), origin));
    let said = events.since(EventSeq(0)).unwrap();
    (done, said.map(|record| record.event.clone()).collect())
}
