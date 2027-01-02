// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a game that starts from generated plugins.

use std::sync::{Arc, Mutex};

use nvdata_resolve::{FormId, LocalId};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_core::{
    Access, Change, CommandEnvelope, CommandSource, EventLog, EventSeq, FormKinds, FormProblem,
    FormTable, Gate, Origin, Refusal, Schedule, SimLoop, SimSystem, SimWorld, Start, Stores,
    SystemId, Tick, TickClock,
};
use nvsim_save::SessionKeys;
use nvsim_testkit::{CellSpec, Plugin, Plugins, inner_cells, schema, worldspace};
pub use nvsim_testkit::{cell, id, land_texture, object, placed};

use crate::stores::disabled::enable_reference;
use crate::stores::positions::{move_reference, place_reference, turn_reference};
use crate::stores::spaces::send_reference;
use crate::{Around, Attend, Body, Discover, Space, Stand, WorldCommand, WorldEvent};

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

    pub fn of(plugins: Plugins) -> Self {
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

/// The record of a reference of this type to `base` that stands like this in the plugin.
pub fn standing(kind: [u8; 4], form_id: u32, base: u32, at: impl Into<Stand>) -> RecordSpec {
    let Stand { xyz, turn } = at.into();
    let place = [xyz, turn.unwrap_or_default()];
    let place = place.map(|three| three.map(f32::to_le_bytes).concat());
    RecordSpec::new(&kind, form_id)
        .sub(b"NAME", &base.to_le_bytes())
        .sub(b"DATA", &place.concat())
}

/// The record of a reference that is switched off when the game starts.
pub fn switched_off(record: RecordSpec) -> RecordSpec {
    let flags = 0x800;
    RecordSpec { flags, ..record }
}

/// The record of a reference that is so many times as large as its model.
pub fn sized(record: RecordSpec, times: f32) -> RecordSpec {
    record.sub(b"XSCL", &times.to_le_bytes())
}

/// The record of a reference that has this one as its enable parent.
pub fn with_parent(record: RecordSpec, parent: u32, is_opposite: bool) -> RecordSpec {
    let [a, b, c, d] = parent.to_le_bytes();
    record.sub(b"XESP", &[a, b, c, d, is_opposite.into(), 0, 0, 0])
}

/// The record of a door that leads to this one, where one comes out like this.
pub fn leading(record: RecordSpec, to: u32, out: impl Into<Stand>) -> RecordSpec {
    let Stand { xyz, turn } = out.into();
    let place = [xyz, turn.unwrap_or_default()].concat();
    let place = place.into_iter().map(f32::to_le_bytes);
    let place: Vec<_> = place.flatten().collect();
    record.sub(b"XTEL", &[&to.to_le_bytes()[..], &place, &[0; 4]].concat())
}

/// The record of a map mark: a reference whose record has the subrecord that makes it one.
pub fn marked(record: RecordSpec) -> RecordSpec {
    record.sub(b"XMRK", &[])
}

/// A map mark with this name.
pub fn named(record: RecordSpec, name: &str) -> RecordSpec {
    let mut bytes = name.as_bytes().to_vec();
    bytes.push(0);
    record.sub(b"FULL", &bytes)
}

/// A map mark of this kind, as the number that decides its picture.
pub fn of_kind(record: RecordSpec, kind: u8) -> RecordSpec {
    record.sub(b"TNAM", &[kind, 0])
}

/// A map mark whose place has this radius.
pub fn with_radius(record: RecordSpec, radius: f32) -> RecordSpec {
    record.sub(b"XRDS", &radius.to_le_bytes())
}

/// A map mark with these flags: bit 0 visible, bit 1 can travel to, bit 2 hidden for show all.
pub fn with_flags(record: RecordSpec, flags: u8) -> RecordSpec {
    record.sub(b"FNAM", &[flags])
}

/// The players of a test, by hand.
#[derive(Clone, Default)]
pub struct Hands(pub Arc<Mutex<Vec<Body>>>);

impl Around<WorldEvent> for Hands {
    fn access(&self, access: Access) -> Access {
        access
    }

    fn players(&self, _: &Change<'_, WorldEvent>) -> Vec<Body> {
        self.0.lock().unwrap().clone()
    }
}

/// Lets everything in.
pub struct Open;

impl Gate<WorldCommand> for Open {
    fn check(&self, _: &CommandEnvelope<WorldCommand>) -> Result<(), Refusal> {
        Ok(())
    }
}

/// The loop that makes the ticks of a game with these players.
pub fn looped(game: &Game, players: Hands) -> SimLoop<WorldCommand, WorldEvent> {
    let stores = game.stores();
    let attend: Box<dyn SimSystem<WorldEvent>> =
        Box::new(Attend::new(players.clone(), stores.forms()));
    let discover: Box<dyn SimSystem<WorldEvent>> = Box::new(Discover::new(players, stores.forms()));
    let schedule = Schedule::new([attend, discover]).unwrap();
    let apply = |command: &WorldCommand, change: &mut Change<'_, WorldEvent>| command.apply(change);
    let world = SimWorld::new(stores, schedule, apply, Open, 4).unwrap();
    SimLoop::new(world, TickClock::default(), Vec::new())
}

/// Lets the loop apply this command in its next tick.
pub fn send(sim: &mut SimLoop<WorldCommand, WorldEvent>, seq: u64, command: WorldCommand) {
    let envelope = CommandEnvelope {
        source: CommandSource::Lab,
        seq,
        tick: sim.next_tick(),
        command,
    };
    sim.queue(envelope).unwrap();
}

/// A log without an event.
pub fn log() -> EventLog<WorldEvent> {
    EventLog::new(4, EventSeq(0))
}

/// Lets a system of a test change the world in tick 1.
pub fn by_a_rule<T>(
    stores: &mut Stores,
    rule: impl FnOnce(&mut Change<'_, WorldEvent>) -> Result<T, Refusal>,
) -> T {
    let origin = Origin::System(SystemId("a rule"));
    let mut events = log();
    rule(&mut Change::new(stores, &mut events, Tick(1), origin)).unwrap()
}

/// Moves a reference that is there.
pub fn move_to(stores: &mut Stores, reference: FormId, to: impl Into<Stand>) {
    by_a_rule(stores, |change| move_reference(change, reference, to));
}

/// Turns a reference that is there.
pub fn turn_to(stores: &mut Stores, reference: FormId, radians: [f32; 3]) {
    by_a_rule(stores, |change| turn_reference(change, reference, radians));
}

/// Switches a reference that is there.
pub fn enable(stores: &mut Stores, reference: FormId, on: bool) {
    by_a_rule(stores, |change| enable_reference(change, reference, on));
}

/// Puts a reference that is there into this space.
pub fn send_to(stores: &mut Stores, reference: FormId, space: Space, to: impl Into<Stand>) {
    by_a_rule(stores, |change| {
        send_reference(change, reference, space, to)
    });
}

/// Places a reference to an object that is there in a space that is there, and returns its id.
pub fn place(stores: &mut Stores, base: FormId, space: Space, at: impl Into<Stand>) -> FormId {
    by_a_rule(stores, |change| place_reference(change, base, space, at))
}

/// The id of the reference that was made in play with this number.
pub fn made(number: u32) -> FormId {
    FormId::run_time(LocalId::new(number).unwrap())
}
