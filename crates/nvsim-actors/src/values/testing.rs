// SPDX-License-Identifier: GPL-3.0-only

//! People for the tests of the values.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{
    Change, EventLog, EventSeq, FormKinds, FormTable, PeerId, Precision, Refusal, Start, Stores,
    Tick,
};
use nvsim_testkit::{Plugin, Plugins, schema};

use crate::commands::{change_value, join};
use crate::stores::rules::hand_in;
use crate::stores::values::{ValueChange, change_value};
use crate::testing::{Game, WORLD, joins};
use crate::{ActorCommand, ActorEvent, ActorValue, NoNumber, People, ValueNames, ValueRules};

/// The form with this local id of the first plugin.
pub fn id(local: u32) -> FormId {
    nvsim_testkit::id(0, local)
}

/// What the record of a made-up person says.
#[derive(Debug, Clone)]
pub struct Figure {
    local: u32,
    pub health: i32,
    pub attributes: [u8; 7],
    pub skills: [u8; 14],
    pub fatigue: u16,
    pub speed: u16,
    pub karma: f32,
    /// Aggression, confidence, energy, responsibility, mood and assistance.
    pub ai: [u8; 6],
    /// The template, and the marks of what comes from it.
    pub template: Option<(u32, u16)>,
}

impl Figure {
    pub fn new(local: u32) -> Self {
        Self {
            local,
            health: 50,
            attributes: [5; 7],
            skills: [20; 14],
            fatigue: 0,
            speed: 100,
            karma: 0.0,
            ai: [0; 6],
            template: None,
        }
    }

    pub fn record(&self) -> RecordSpec {
        let (template, marks) = self.template.unwrap_or_default();
        let acbs = [
            &[0; 4][..],
            &self.fatigue.to_le_bytes(),
            &[0; 8],
            &self.speed.to_le_bytes(),
            &self.karma.to_le_bytes(),
            &[0; 2],
            &marks.to_le_bytes(),
        ];
        let data = [&self.health.to_le_bytes()[..], &self.attributes];
        let skills = [&self.skills[..], &[0; 14]];
        let [
            aggression,
            confidence,
            energy,
            responsibility,
            mood,
            assistance,
        ] = self.ai;
        let mut ai = [0; 20];
        ai[..5].copy_from_slice(&[aggression, confidence, energy, responsibility, mood]);
        ai[14] = assistance;
        let mut record = RecordSpec::new(b"NPC_", self.local)
            .sub(b"ACBS", &acbs.concat())
            .sub(b"AIDT", &ai)
            .sub(b"DATA", &data.concat())
            .sub(b"DNAM", &skills.concat());
        if self.template.is_some() {
            record = record.sub(b"TPLT", &template.to_le_bytes());
        }
        record
    }
}

/// The record of a person whom a plugin puts in the world.
pub fn placed(local: u32, base: u32) -> RecordSpec {
    RecordSpec::new(b"ACHR", local).sub(b"NAME", &base.to_le_bytes())
}

/// The object of a body that is a person, and two people whom a plugin puts in the world. They have a health of 50.
pub const HUMAN: u32 = 0x40;
pub const PLACED: [u32; 2] = [0x41, 0x42];

/// The world of the tests with people in it.
pub fn people() -> Vec<RecordSpec> {
    let mut records = WORLD();
    records.push(Figure::new(HUMAN).record());
    records.extend(PLACED.map(|local| placed(local, HUMAN)));
    records
}

/// A game in that world.
pub fn game() -> Game {
    Game::of(&[("Base.esm", &[], &people())])
}

/// The character with this number comes into the world as a person.
pub fn enters(player: PeerId, character: u64) -> join::Command {
    let ActorCommand::Join(mut joins) = joins(player, character, [0.0; 3]) else {
        unreachable!("it is a Join")
    };
    joins.base = id(HUMAN);
    joins
}

/// This happens to a value of somebody, and nobody caused it.
pub fn changes(person: FormId, value: ActorValue, what: ValueChange) -> ActorCommand {
    let command = change_value::Command {
        person,
        value: value.code(),
        what,
        by: None,
    };
    command.into()
}

/// Some plugins and what play did to them, without a game around it.
pub struct World {
    pub stores: Stores,
    events: EventLog<ActorEvent>,
    tick: Tick,
}

impl World {
    /// The world of one plugin with these records.
    pub fn of(records: &[RecordSpec]) -> Self {
        Self::with(&[("Base.esm", &[], records)])
    }

    pub fn with(plugins: &[Plugin<'_>]) -> Self {
        let (world, problems) = Self::with_problems(plugins);
        assert_eq!(problems, [] as [String; 0]);
        world
    }

    /// The world of these plugins, and what is wrong with their records.
    pub fn with_problems(plugins: &[Plugin<'_>]) -> (Self, Vec<String>) {
        let plugins = Plugins::new(plugins);
        let mut kinds = FormKinds::new();
        nvsim_world::forms::register(&mut kinds);
        crate::forms::register(&mut kinds);
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
        let table = Arc::new(table);
        let mut start = Start::new(&table);
        nvsim_world::stores::register(&mut start);
        crate::stores::register(&mut start);
        let world = Self {
            stores: start.finish().unwrap(),
            events: EventLog::new(0, EventSeq(0)),
            tick: Tick(1),
        };
        (world, problems.iter().map(ToString::to_string).collect())
    }

    /// Hands in the rules that follow from these settings, before the first tick, with the usual names.
    pub fn rules(&mut self, settings: &[(&str, f32)]) {
        let number = |name: &str| {
            let mut settings = settings.iter();
            let same = settings.find(|(setting, _)| *setting == name);
            same.map(|(_, number)| *number)
        };
        hand_in(
            &mut self.stores,
            ValueRules::new(ValueNames::default(), number),
        );
    }

    /// Does this in a tick of its own.
    pub fn tick<T>(&mut self, does: impl FnOnce(&mut Change<'_, ActorEvent>) -> T) -> T {
        self.tick.0 += 1;
        let (stores, events) = (&mut self.stores, &mut self.events);
        does(&mut Change::new(stores, events, self.tick, Start::ORIGIN))
    }

    /// Changes a value of the person with this id.
    pub fn change(
        &mut self,
        local: u32,
        value: ActorValue,
        what: ValueChange,
    ) -> Result<(), String> {
        let done = self.tick(|change| change_value(change, id(local), value, what, None));
        done.map_err(|refusal: Refusal| refusal.to_string())
    }

    /// At which number a value of the person with this id stands.
    pub fn now(&self, local: u32, value: ActorValue) -> Result<f32, NoNumber> {
        People::of(&self.stores).now(id(local), value)
    }

    /// What was said in the last tick.
    pub fn said(&self) -> Vec<ActorEvent> {
        let from = (0..).find_map(|seq| self.events.since(EventSeq(seq)).ok());
        from.unwrap().map(|record| record.event.clone()).collect()
    }

    pub fn digest(&self) -> nvbase_digest::Sha256 {
        self.stores.digest(Precision::Exact)
    }
}
