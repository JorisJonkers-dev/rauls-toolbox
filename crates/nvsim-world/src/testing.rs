// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a game that starts from generated plugins.

use std::sync::Arc;

use nvdata_resolve::{FormId, LocalId};
use nvsim_core::{
    Change, EventLog, EventSeq, FormKinds, FormProblem, FormTable, Origin, Start, Stores, SystemId,
    Tick,
};
use nvsim_save::SessionKeys;
use nvsim_testkit::{Plugin, Plugins, schema};
pub use nvsim_testkit::{id, object, placed};

use crate::WorldEvent;
use crate::stores::positions::{move_reference, place_reference};

/// The forms of generated plugins.
pub struct Game {
    plugins: Plugins,
    pub table: Arc<FormTable>,
    pub problems: Vec<FormProblem>,
}

impl Game {
    pub fn new(plugins: &[Plugin<'_>]) -> Self {
        let plugins = Plugins::new(plugins);
        let mut kinds = FormKinds::new();
        crate::forms::register(&mut kinds);
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
        Self {
            table: Arc::new(table),
            plugins,
            problems,
        }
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

/// A log without an event.
pub fn log() -> EventLog<WorldEvent> {
    EventLog::new(4, EventSeq(0))
}

/// Moves a reference that is there.
pub fn move_to(stores: &mut Stores, reference: FormId, xyz: [f32; 3]) {
    let origin = Origin::System(SystemId("a rule"));
    let mut events = log();
    let mut change = Change::new(stores, &mut events, Tick(1), origin);
    move_reference(&mut change, reference, xyz).unwrap();
}

/// Places a reference to an object that is there, and returns its id.
pub fn place(stores: &mut Stores, base: FormId, xyz: [f32; 3]) -> FormId {
    let origin = Origin::System(SystemId("a script"));
    let mut events = log();
    let mut change = Change::new(stores, &mut events, Tick(1), origin);
    place_reference(&mut change, base, xyz).unwrap()
}

/// The id of the reference that was made in play with this number.
pub fn made(number: u32) -> FormId {
    FormId::run_time(LocalId::new(number).unwrap())
}
