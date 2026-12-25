// SPDX-License-Identifier: GPL-3.0-only

//! What the made-up places of these tests share: the records of quests and conversations, and a game that is played with
//! commands.

// Each file of tests is a program of its own and needs a part of this.
#![allow(dead_code)]

use std::collections::BTreeMap;

use nvbase_digest::Sha256;
use nvdata_testkit::plugin_file::{GroupSpec, RecordSpec};
use nvsim_core::{Answer, CommandEnvelope, CommandSource, Grants, Precision, Tick};
use nvsim_game::{Command, Setup, Simulation};
use nvsim_script::FunctionTable;
use nvsim_testkit::{Plugins, id, schema};
use nvsim_time::stores::clock::clock_in;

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
    /// The game of these plugins, which have no problem. The lab may do everything.
    pub fn start(plugins: &Plugins, functions: FunctionTable) -> Self {
        let grants = Grants::new().with_everything(CommandSource::Lab);
        Self::with_grants(plugins, functions, grants)
    }

    pub fn with_grants(plugins: &Plugins, functions: FunctionTable, grants: Grants) -> Self {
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

    /// The hour of the day.
    pub fn hour(&self) -> f32 {
        clock_in(self.game.sim().world().stores()).now().hour()
    }

    /// The digest of every store by its name.
    pub fn digests(&self) -> BTreeMap<&'static str, Sha256> {
        let stores = self.game.sim().world().stores();
        let of = |store| stores.digest_of(store, Precision::Exact).unwrap();
        let ids = stores.ids();
        ids.map(|store| (store.0, of(store))).collect()
    }
}

/// A form of the first plugin.
pub fn of(local: u32) -> nvdata_resolve::FormId {
    id(0, local)
}
