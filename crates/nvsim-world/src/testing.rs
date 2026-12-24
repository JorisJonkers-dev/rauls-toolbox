// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: generated plugins with made-up references, and the game that starts from them.

use std::io::Cursor;
use std::sync::LazyLock;

use nvdata_records::table::{Limits, TableLoader, scan_plugin};
use nvdata_records::{Game as Layouts, Schema};
use nvdata_resolve::{FormId, LoadOrder, PluginKey};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_core::{
    Change, EventLog, EventSeq, FormKinds, FormProblem, FormTable, Forms, Origin, Start, Stores,
    SystemId, Tick,
};
use nvsim_save::SessionKeys;

use crate::WorldEvent;
use crate::stores::positions::move_reference;

static SCHEMA: LazyLock<Schema> =
    LazyLock::new(|| Schema::builtin(Layouts::FalloutNewVegas).unwrap());

/// A plugin: its name, its masters and its records.
pub type Plugin<'a> = (&'a str, &'a [&'a str], &'a [RecordSpec]);

pub fn id(slot: u32, local: u32) -> FormId {
    FormId::from_parts(slot, local).unwrap()
}

/// The record of a reference to `base` that stands at `xyz`. As in every plugin, the top byte of an id counts in the
/// masters of the file.
pub fn placed(form_id: u32, base: u32, xyz: [f32; 3]) -> RecordSpec {
    let [x, y, z] = xyz;
    let data = [x, y, z, 0.5, 0.25, 0.125].map(f32::to_le_bytes);
    RecordSpec::new(b"REFR", form_id)
        .sub(b"NAME", &base.to_le_bytes())
        .sub(b"DATA", &data.concat())
}

/// The forms of generated plugins.
pub struct Game {
    order: LoadOrder,
    table: FormTable,
    pub problems: Vec<FormProblem>,
}

impl Game {
    pub fn new(plugins: &[Plugin<'_>]) -> Self {
        let order = LoadOrder::from_names(plugins.iter().map(|(name, ..)| name)).unwrap();
        let files: Vec<Vec<u8>> = plugins.iter().map(file).collect();
        let limits = Limits::DEFAULT;
        let mut loader = TableLoader::new(&order, limits);
        for (key, bytes) in order.iter().zip(&files) {
            loader.add(scan_plugin(&order, key, Cursor::new(bytes), &limits).unwrap());
        }
        let mut kinds = FormKinds::new();
        crate::forms::register(&mut kinds);
        let open = |plugin: &PluginKey| {
            let at = order.iter().position(|key| key == plugin).unwrap();
            Ok(Cursor::new(&files[at]))
        };
        let (table, problems) =
            FormTable::build(&kinds, &order, &loader.finish(), &SCHEMA, open).unwrap();
        Self {
            order,
            table,
            problems,
        }
    }

    pub fn forms(&self) -> Forms<'_> {
        Forms::new(&self.table)
    }

    pub fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(&self.order)
    }

    /// The stores of this game when it starts.
    pub fn stores(&self) -> Stores {
        let mut start = Start::new(self.forms());
        crate::stores::register(&mut start);
        start.finish().unwrap()
    }
}

fn file((_, masters, records): &Plugin<'_>) -> Vec<u8> {
    let start = PluginFile::new();
    let file = masters.iter().fold(start, |file, name| file.master(name));
    let records = records.iter().cloned();
    file.group(records.fold(GroupSpec::top(b"CELL"), GroupSpec::record))
        .build()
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
