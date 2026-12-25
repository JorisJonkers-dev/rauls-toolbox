// SPDX-License-Identifier: GPL-3.0-only

//! What the made-up places of these tests share: the records of quests and conversations, and a game that is played with
//! commands.

// Each file of tests is a program of its own and needs a part of this.
#![allow(dead_code)]

use std::collections::BTreeMap;

use nvbase_digest::Sha256;
use nvdata_land::write::{Heights, encode_vhgt};
use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::{GroupSpec, RecordSpec};
use nvsim_actors::commands::join;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_actors::{ActorCommand, CharacterId};
use nvsim_core::{Answer, CommandEnvelope, CommandSource, Grants, PeerId, Precision, Stores, Tick};
use nvsim_game::{Command, Setup, Simulation};
use nvsim_script::FunctionTable;
use nvsim_testkit::{CellSpec, Plugins, cell, id, schema, worldspace};
use nvsim_time::stores::clock::clock_in;
use nvsim_world::Space;
use nvsim_world::stores::positions::POSITIONS;

/// A topic with its lines, which stand in the group of its children.
pub struct Topic {
    record: RecordSpec,
    lines: Vec<RecordSpec>,
}

impl Topic {
    /// The topic with this name. Its text is made up.
    pub fn new(local: u32, name: &str, lines: impl IntoIterator<Item = RecordSpec>) -> Self {
        let record = RecordSpec::new(b"DIAL", local)
            .sub(b"EDID", format!("{name}\0").as_bytes())
            .sub(b"FULL", format!("{name}?\0").as_bytes())
            .sub(b"DATA", &[0, 0]);
        let lines = lines.into_iter().collect();
        Self { record, lines }
    }
}

/// The group of all topics.
pub fn topics(all: impl IntoIterator<Item = Topic>) -> GroupSpec {
    let mut group = GroupSpec::top(b"DIAL");
    for Topic { record, lines } in all {
        let children = GroupSpec::new(7, record.form_id.to_le_bytes());
        let children = lines.into_iter().fold(children, GroupSpec::record);
        group = group.record(record).group(children);
    }
    group
}

/// The mark of a line that ends the conversation.
pub const GOODBYE: u16 = 1;

/// A line of a quest with its marks, its text, and the conditions under which it is said.
pub fn line(local: u32, quest: u32, marks: u16, conditions: &[Vec<u8>]) -> RecordSpec {
    let [low, high] = marks.to_le_bytes();
    let mut response = [0; 20];
    response[12] = 1;
    let line = RecordSpec::new(b"INFO", local)
        .sub(b"DATA", &[0, 0, low, high])
        .sub(b"QSTI", &quest.to_le_bytes())
        .sub(b"TRDT", &response)
        .sub(b"NAM1", format!("line {local:x}\0").as_bytes());
    let add = |line: RecordSpec, condition: &Vec<u8>| line.sub(b"CTDA", condition);
    conditions.iter().fold(line, add)
}

/// The same line, after which these topics can be chosen.
pub fn choices(line: RecordSpec, topics: &[u32]) -> RecordSpec {
    let add = |line: RecordSpec, topic: &u32| line.sub(b"TCLT", &topic.to_le_bytes());
    topics.iter().fold(line, add)
}

/// Whom a condition asks in a conversation.
#[derive(Clone, Copy)]
pub enum Whom {
    Speaker = 0,
    Player = 2,
}

/// A condition: this function gives at least `least`.
pub fn asks(whom: Whom, function: u32, parameters: [u32; 2], least: f32) -> Vec<u8> {
    let marks = 0x60 | whom as u32;
    let [first, second] = parameters;
    let parts = [marks, least.to_bits(), function, first, second, 0, 0];
    parts.iter().flat_map(|part| part.to_le_bytes()).collect()
}

/// A quest with these stages. Each has one entry, to which a script can be added.
pub fn quest(local: u32, runs: bool) -> RecordSpec {
    RecordSpec::new(b"QUST", local).sub(b"DATA", &[u8::from(runs), 0])
}

/// The quest with one more stage, whose one entry begins here.
pub fn stage(quest: RecordSpec, number: i16) -> RecordSpec {
    let quest = quest.sub(b"INDX", &number.to_le_bytes());
    quest.sub(b"QSDT", &[0])
}

/// The quest with one more objective.
pub fn objective(quest: RecordSpec, number: i32) -> RecordSpec {
    quest.sub(b"QOBJ", &number.to_le_bytes())
}

/// The worldspace of these places.
pub const WORLD: u32 = 0x1000;
/// The cell of the grid at 0, 0 and those east of it, one after the other. Each has a land.
pub const FIELDS: u32 = 0x1100;

/// How high the land is here. It rises to the east and to the north.
pub fn ground([x, y, _]: [f32; 3]) -> f32 {
    x / 16.0 + y / 8.0
}

/// The [`WORLD`]: one cell for each of these lists of references, from the west to the east.
pub fn world(fields: impl IntoIterator<Item = Vec<RecordSpec>>) -> GroupSpec {
    let field = |(number, mut held): (u16, Vec<RecordSpec>)| {
        // Points are 128 units apart, and a cell has 32 of them besides its last.
        let point = |at: usize| f32::from(u16::try_from(at).unwrap()) * 128.0;
        let west = f32::from(number) * 4096.0;
        let heights = Heights::from_fn(|x, y| ground([west + point(x), point(y), 0.0]));
        let local = FIELDS + u32::from(number);
        let land = RecordSpec::new(b"LAND", local + 0x100);
        held.insert(0, land.sub(b"VHGT", &encode_vhgt(&heights)));
        CellSpec::new(cell(local, Some([number.into(), 0])), held)
    };
    let stand_in = CellSpec::new(RecordSpec::new(b"CELL", WORLD + 1), Vec::new());
    let world = RecordSpec::new(b"WRLD", WORLD);
    worldspace(world, stand_in, (0..).zip(fields).map(field).collect())
}

/// The players of a game with this many of them. One who is alone sends from the machine itself.
pub fn players(count: u16) -> Vec<CommandSource> {
    match count {
        1 => vec![CommandSource::Input],
        _ => (0..count)
            .map(|it| CommandSource::Peer(PeerId(it)))
            .collect(),
    }
}

/// Lets a player come into the [`WORLD`] with a character of the same number, as the person of this record.
pub fn joins(player: u16, base: u32, at: [f32; 3]) -> ActorCommand {
    let command = join::Command {
        player: PeerId(player),
        character: CharacterId(player.into()),
        base: of(base),
        space: Space::World(of(WORLD)),
        at,
        around: 0,
    };
    command.into()
}

/// Something that holds this many of a thing: a container or a person.
pub fn holder(kind: [u8; 4], local: u32, thing: u32, count: i32) -> RecordSpec {
    let entry = [thing.to_le_bytes(), count.to_le_bytes()].concat();
    RecordSpec::new(&kind, local).sub(b"CNTO", &entry)
}

/// A game that is played with commands.
pub struct Played {
    pub game: Simulation,
    seq: u64,
}

impl Played {
    /// The game of these plugins, which have no problem. The lab may do everything, and every player may steer.
    pub fn start(plugins: &Plugins, functions: FunctionTable) -> Self {
        let players = players(1).into_iter().chain(players(4));
        let grants = Grants::new().with_everything(CommandSource::Lab);
        let grants = players.fold(grants, |grants, player| {
            grants.with(player, nvsim_actors::WRITE)
        });
        let setup = Setup {
            order: plugins.order().clone(),
            records: plugins.records(),
            schema: schema(),
            plan_digest: [0; 32].into(),
            mods: Vec::new(),
            grants,
            systems: Vec::new(),
        };
        let open = |plugin: &_| plugins.open(plugin);
        let (game, problems) = Simulation::start_with(functions, setup, open).unwrap();
        assert_eq!(problems, []);
        Self { game, seq: 0 }
    }

    /// Sends a command for the next tick.
    pub fn send(&mut self, source: CommandSource, command: impl Into<Command>) {
        self.seq += 1;
        let envelope = CommandEnvelope {
            source,
            seq: self.seq,
            tick: self.game.sim().next_tick(),
            command: command.into(),
        };
        self.game.sim_mut().queue(envelope).unwrap();
    }

    /// The lab sends a command, and a tick is made. Nothing is refused in it.
    pub fn lab(&mut self, command: impl Into<Command>) {
        self.send(CommandSource::Lab, command);
        assert_eq!(self.tick(), Vec::<String>::new());
    }

    /// Makes a tick, and says why commands were refused.
    pub fn tick(&mut self) -> Vec<String> {
        let mut refused = Vec::new();
        self.game.sim_mut().run(1, |step| {
            for said in &step.report.answers {
                if let Answer::Refused(refusal) = &said.answer {
                    refused.push(refusal.to_string());
                }
            }
        });
        refused
    }

    pub fn ticks(&mut self, count: u32) {
        for _ in 0..count {
            assert_eq!(self.tick(), Vec::<String>::new());
        }
    }

    pub fn now(&self) -> Tick {
        self.game.sim().world().tick()
    }

    pub fn stores(&self) -> &Stores {
        self.game.sim().world().stores()
    }

    /// The hour of the day.
    pub fn hour(&self) -> f32 {
        clock_in(self.stores()).now().hour()
    }

    /// The body of a player.
    pub fn body(&self, player: u16) -> Option<FormId> {
        body_of(self.stores().get(PLAYERS), PeerId(player))
    }

    /// Where the body of a player is.
    pub fn at(&self, player: u16) -> [f32; 3] {
        let position = self.stores().get(POSITIONS).get(self.body(player).unwrap());
        position.unwrap().xyz()
    }

    /// The game saved, loaded into a new one of the same plugins.
    pub fn loaded(&self, mut other: Self) -> Self {
        other.game.load(self.game.save().unwrap()).unwrap();
        other.seq = self.seq;
        other
    }

    /// The digest of every store by its name.
    pub fn digests(&self) -> BTreeMap<&'static str, Sha256> {
        let stores = self.stores();
        let of = |store| stores.digest_of(store, Precision::Exact).unwrap();
        let ids = stores.ids();
        ids.map(|store| (store.0, of(store))).collect()
    }
}

/// A form of the first plugin.
pub fn of(local: u32) -> FormId {
    id(0, local)
}
