// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a small game that has this domain and no other.

use std::sync::Arc;

use nvbase_digest::Sha256;
use nvsim_core::{
    Answer, Change, CommandEnvelope, CommandSource, CoreSection, DomainSection as _, EventLog,
    EventSeq, FormKinds, FormTable, Grants, Origin, Precision, Refusal, Schedule, SimLoop,
    SimWorld, Start, Stores, Tick, TickClock,
};
use nvsim_save::{SaveFile, SaveHeader, SessionKeys};
use nvsim_testkit::{Plugin, Plugins, schema};

use crate::stores::clock::{begin_on, clock_in};
use crate::stores::rate::take_rate;
use crate::{Clock, FirstDay, TimeCommand, TimeEvent, TimeGlobal, TimeSection};

/// A game that starts from generated plugins.
pub struct Game {
    plugins: Plugins,
    table: Arc<FormTable>,
    first_day: FirstDay,
    pub sim: SimLoop<TimeCommand, TimeEvent>,
    asleep: TimeSection,
    sent: u64,
}

impl Game {
    pub fn new() -> Self {
        Self::of(&[])
    }

    /// A game that begins on this day.
    pub fn beginning(first_day: FirstDay) -> Self {
        Self::with(&[], first_day)
    }

    pub fn of(plugins: &[Plugin<'_>]) -> Self {
        Self::with(plugins, FirstDay::default())
    }

    fn with(plugins: &[Plugin<'_>], first_day: FirstDay) -> Self {
        let plugins = Plugins::new(plugins);
        let mut kinds = FormKinds::new();
        crate::forms::register(&mut kinds);
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
        assert_eq!(problems, []);
        let table = Arc::new(table);
        let apply =
            |command: &TimeCommand, change: &mut Change<'_, TimeEvent>| command.apply(change);
        let gate = Grants::new().with_everything(CommandSource::Lab);
        let systems = Schedule::new(crate::systems()).unwrap();
        let world = SimWorld::new(stores(&table, first_day), systems, apply, gate, 4).unwrap();
        Self {
            plugins,
            table,
            first_day,
            sim: SimLoop::new(world, TickClock::default(), Vec::new()),
            asleep: TimeSection::default(),
            sent: 0,
        }
    }

    pub fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(self.plugins.order())
    }

    /// Queues a command for the next tick.
    pub fn send(&mut self, command: impl Into<TimeCommand>) {
        self.sent += 1;
        let envelope = CommandEnvelope {
            source: CommandSource::Lab,
            seq: self.sent,
            tick: self.sim.next_tick(),
            command: command.into(),
        };
        self.sim.queue(envelope).unwrap();
    }

    /// Makes ticks and returns the answers.
    pub fn run(&mut self, ticks: u32) -> Vec<Answer> {
        let mut answers = Vec::new();
        self.sim.run(ticks, |step| {
            answers.extend(step.report.answers.iter().map(|said| said.answer.clone()));
        });
        answers
    }

    /// Sends a command, makes one tick, and returns why it was refused, if it was.
    pub fn refusal(&mut self, command: impl Into<TimeCommand>) -> Option<String> {
        self.send(command);
        match self.run(1).remove(0) {
            Answer::Refused(refusal) => Some(refusal.to_string()),
            Answer::Applied { .. } => None,
            Answer::Dropped => panic!("nothing is dropped here"),
        }
    }

    /// Writes into a global like a script does. It works on a copy of the state.
    pub fn write(&self, global: TimeGlobal, number: f32) -> Result<(), Refusal> {
        let mut stores = stores(&self.table, self.first_day);
        let mut events = EventLog::<TimeEvent>::new(4, EventSeq(0));
        let script = Origin::Script(crate::stores::clock::HOME);
        let mut change = Change::new(&mut stores, &mut events, Tick(1), script);
        global.set(&mut change, number)?;
        assert_eq!(global.of(&clock_in(&stores)), number);
        Ok(())
    }

    /// The stores with which this game started.
    pub fn first_stores(&self) -> Stores {
        stores(&self.table, self.first_day)
    }

    pub fn clock(&self) -> Clock {
        clock_in(self.sim.world().stores())
    }

    pub fn hash(&self) -> Sha256 {
        self.sim.world().hash(Precision::Exact)
    }

    pub fn save(&self) -> SaveFile {
        let keys = self.keys();
        let mut save = SaveFile::new(SaveHeader {
            plan_digest: [0; 32].into(),
            plugins: self.plugins.order().iter().cloned().collect(),
            tick: self.sim.world().tick().0,
        });
        save.put::<CoreSection<TimeCommand>>(&self.sim.core(), &keys)
            .unwrap();
        let stores = self.sim.world().stores();
        let section = TimeSection::of(stores, &keys, self.asleep.clone()).unwrap();
        save.put::<TimeSection>(&section, &keys).unwrap();
        save
    }

    pub fn load(&mut self, save: &SaveFile) {
        let keys = SessionKeys::new(self.plugins.order());
        let core = save
            .get::<CoreSection<TimeCommand>>(&keys)
            .unwrap()
            .unwrap();
        let section = save.get::<TimeSection>(&keys).unwrap().unwrap();
        let mut stores = stores(&self.table, self.first_day);
        self.asleep = section.restore(&mut stores, &keys);
        take_rate(&mut stores, core.per_second());
        self.sim.load(core, stores);
        self.sent = 1000;
    }
}

fn stores(table: &Arc<FormTable>, first_day: FirstDay) -> Stores {
    let mut start = Start::new(table);
    crate::stores::register(&mut start);
    let mut stores = start.finish().unwrap();
    begin_on(&mut stores, first_day);
    stores
}
