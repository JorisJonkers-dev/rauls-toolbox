// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a game that starts from generated plugins.

use std::sync::Arc;

use nvdata_resolve::{FormId, LocalId};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_core::{
    Change, EventLog, EventSeq, FormKinds, FormProblem, FormTable, Origin, Start, Stores, SystemId,
    Tick,
};
use nvsim_save::SessionKeys;
use nvsim_testkit::{CellSpec, Plugin, Plugins, inner_cells, schema, worldspace};
pub use nvsim_testkit::{cell, id, land_texture, object, placed};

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
        Self::of(Plugins::new(plugins))
    }

    fn of(plugins: Plugins) -> Self {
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

/// A game of the worldspace 1 with these cells and what is in each. The cell 2 stands for the whole worldspace, the cell 3
/// is an inner one, and 0x50 is a land texture.
pub fn small_world(cells: Vec<(RecordSpec, Vec<RecordSpec>)>) -> Game {
    let cells = cells.into_iter();
    let cells = cells.map(|(record, held)| CellSpec::new(record, held));
    let mut stand_in = CellSpec::new(RecordSpec::new(b"CELL", 2), Vec::new());
    stand_in.persistent = vec![placed(0x12, 7, [-1.0, 4096.0, 0.0])];
    let world = RecordSpec::new(b"WRLD", 1);
    let inner = CellSpec::new(cell(3, None), vec![placed(0x13, 7, [0.0; 3])]);
    let [texture, set] = land_texture(0x50, "made\\sand.dds");
    let file = PluginFile::new()
        .group(GroupSpec::top(b"LTEX").record(texture))
        .group(GroupSpec::top(b"TXST").record(set))
        .group(inner_cells(vec![inner]))
        .group(worldspace(world, stand_in, cells.collect()));
    Game::of(Plugins::from_files(&[("Base.esm", file)]))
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
