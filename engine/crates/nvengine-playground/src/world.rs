// SPDX-License-Identifier: GPL-3.0-only

//! The state of the made-up world, and one tick of it.
//!
//! The playground owns its stores, as the tests of a domain do. A world of `nvsim-core` lets nobody write between two
//! ticks, and a function of the game writes and answers at once. So the tick is made here from the same parts and in
//! the same order: the commands of the mod, then the systems.

use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvengine_codemod::{Caller, EngineRows, change_data, read_data};
use nvsim_core::{
    Answer, Answered, Change, CommandEnvelope, CommandSource, EventLog, EventRecord, EventSeq,
    FormKinds, FormTable, Inbox, Origin, Precision, Refusal, Schedule, SimSystem, Start, StateHash,
    Stores, Tick,
};
use nvsim_moddata::{ModDataCommand, kept};
use nvsim_script::{CallError, FunctionTable, GameMode, Value};
use nvsim_testkit::{Plugins, schema};
use nvsim_world::stores::positions::POSITIONS;

use crate::around::{Room, call};
use crate::event::Event;
use crate::scene::Scene;

/// What a mod asks for. The host has checked its permissions before.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// A function of the game, on this thing when there is one.
    Call {
        name: String,
        on: Option<FormId>,
        args: Vec<Value>,
    },
    /// A change of the data that it keeps.
    Data(ModDataCommand),
}

impl From<ModDataCommand> for Command {
    fn from(command: ModDataCommand) -> Self {
        Self::Data(command)
    }
}

pub struct World {
    stores: Stores,
    events: EventLog<Event>,
    schedule: Schedule<Event>,
    functions: Arc<FunctionTable>,
    inbox: Inbox<Command>,
    /// The last tick that was made.
    tick: Tick,
    /// What the game left out of the plugins, and why.
    left_out: Vec<String>,
}

impl World {
    /// The world of these plugins before its first tick.
    pub fn new(scene: &Scene, plugins: &Plugins) -> Self {
        let mut kinds = FormKinds::new();
        nvsim_world::forms::register(&mut kinds);
        nvsim_items::forms::register(&mut kinds);
        nvsim_light::forms::register(&mut kinds);
        nvsim_script::forms::register(&mut kinds);
        let (order, records) = (plugins.order(), plugins.records());
        let open = |plugin: &_| plugins.open(plugin);
        let table = FormTable::build(&kinds, order, records, schema(), open);
        let (table, problems) = table.expect("every domain has kinds of its own");
        let left_out = problems.iter().map(ToString::to_string).collect();
        let table = Arc::new(table);
        let mut start = Start::new(&table);
        nvsim_world::stores::register(&mut start);
        nvsim_items::stores::register(&mut start);
        nvsim_light::stores::register(&mut start);
        nvsim_script::stores::register(&mut start);
        nvsim_moddata::stores::register(&mut start);
        let stores = start.finish().expect("every store has a name of its own");
        let functions = Arc::new(scene.functions().clone());
        let scripts = scene.runs_scripts().then(|| {
            let scripts = GameMode::<Room>::new(Arc::clone(&functions), stores.forms())?;
            Some(Box::new(scripts) as Box<dyn SimSystem<Event>>)
        });
        let schedule = Schedule::new(scripts.flatten()).expect("one system waits for no other");
        let tick = Tick(0);
        Self {
            stores,
            // A reader that asks after every tick never falls behind.
            events: EventLog::new(1, EventSeq(0)),
            schedule,
            functions,
            inbox: Inbox::new(tick.next()),
            tick,
            left_out,
        }
    }

    pub const fn tick(&self) -> Tick {
        self.tick
    }

    /// What the game left out of the plugins, each with the reason.
    pub fn left_out(&self) -> &[String] {
        &self.left_out
    }

    pub const fn stores(&self) -> &Stores {
        &self.stores
    }

    /// What happened from here on, and where the next one will stand.
    pub fn events_since(&self, from: EventSeq) -> (Vec<EventRecord<Event>>, EventSeq) {
        let events = self.events.since(from).expect("the reader is not behind");
        (events.cloned().collect(), self.events.end())
    }

    /// The functions that a mod and a test can call here.
    pub fn functions(&self) -> &FunctionTable {
        &self.functions
    }

    /// One digest of the tick and of all state.
    pub fn hash(&self) -> Sha256 {
        let mut hash = StateHash::new(Precision::Exact);
        hash.put(&self.tick);
        hash.put(self.stores.digest(Precision::Exact).as_bytes().as_slice());
        hash.finish()
    }

    /// Does something for the test at once. It belongs to the tick that is made next.
    pub fn change(&mut self) -> Change<'_, Event> {
        let source = CommandSource::Lab;
        self.change_for(Origin::Command { source, seq: 0 })
    }

    fn change_for(&mut self, origin: Origin) -> Change<'_, Event> {
        let tick = self.tick.next();
        Change::new(&mut self.stores, &mut self.events, tick, origin)
    }

    /// Whether this stands in the world.
    pub fn is_placed(&self, form: FormId) -> bool {
        self.stores.get(POSITIONS).get(form).is_some()
    }

    /// Calls a function of the game for the test, on this thing.
    pub fn call(
        &mut self,
        on: Option<FormId>,
        name: &str,
        args: &[Value],
    ) -> Result<Value, CallError> {
        let functions = Arc::clone(&self.functions);
        call(&functions, self.change(), on, name, args)
    }

    /// Keeps what a mod wants for the next tick.
    pub fn send(&mut self, command: CommandEnvelope<Command>) {
        let taken = self.inbox.take_in(command);
        taken.expect("the host counts the commands of a mod");
    }

    /// Does what a command asks, now.
    pub fn apply(&mut self, envelope: CommandEnvelope<Command>) -> Answered {
        let CommandEnvelope {
            source,
            seq,
            command,
            ..
        } = envelope;
        let functions = Arc::clone(&self.functions);
        let (tick, by) = (self.tick.next(), source.clone());
        let mut change = self.change_for(Origin::Command { source: by, seq });
        let done = match &command {
            Command::Data(command) => command.apply(&mut change),
            Command::Call { name, on, args } => call(&functions, change, *on, name, args)
                .map(|_| None)
                .map_err(|error| Refusal::Impossible {
                    reason: error.to_string(),
                }),
        };
        let answer = match done {
            Ok(created) => Answer::Applied { tick, created },
            Err(refusal) => Answer::Refused(refusal),
        };
        Answered {
            source,
            seq,
            answer,
        }
    }

    /// Makes one tick, and answers every command of it.
    pub fn step(&mut self) -> Vec<Answered> {
        let batch = self.inbox.next_batch(&[]);
        let commands = batch.commands().iter().cloned();
        let answers = commands.map(|command| self.apply(command)).collect();
        let tick = self.tick.next();
        self.schedule.run(&mut self.stores, &mut self.events, tick);
        self.tick = tick;
        answers
    }

    /// The thing on which a mod calls a function, and the other arguments.
    ///
    /// A script says `Lamp.SetRadius 200`. A mod cannot say yet on what it calls, so this world takes the last argument
    /// for it, when the row can do without that one and it stands in the world. The radius of an object is not meant
    /// then, because an object stands nowhere.
    fn on_what(
        &self,
        row: &nvdata_script::Function,
        args: &[Value],
    ) -> (Option<FormId>, Vec<Value>) {
        if let Some((Value::Form(Some(form)), others)) = args.split_last()
            && row
                .params
                .get(others.len())
                .is_some_and(|last| last.optional)
            && self.is_placed(*form)
        {
            return (Some(*form), others.to_vec());
        }
        (None, args.to_vec())
    }
}

impl EngineRows<Command> for World {
    fn read(
        &mut self,
        caller: Caller<'_>,
        row: &nvdata_script::Function,
        args: &[Value],
    ) -> Result<Value, CallError> {
        if let Some(read) = read_data(kept(&self.stores), caller, row, args) {
            return read;
        }
        let (on, args) = self.on_what(row, args);
        self.call(on, &row.name, &args)
    }

    fn command(
        &mut self,
        _: Caller<'_>,
        row: &nvdata_script::Function,
        args: &[Value],
    ) -> Result<Command, CallError> {
        if let Some(command) = change_data(row, args) {
            return command.map(Command::Data);
        }
        let (on, args) = self.on_what(row, args);
        let name = row.name.clone();
        Ok(Command::Call { name, on, args })
    }

    fn has_form(&mut self, form: FormId) -> bool {
        self.stores.forms().record_kind(form).is_some()
    }
}
