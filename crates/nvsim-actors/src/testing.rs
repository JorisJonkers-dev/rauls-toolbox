// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a small game that has this domain and the world.

use std::sync::Arc;

use nvdata_resolve::{FormId, LocalId};
use nvsim_core::{
    Answer, Change, CommandEnvelope, CommandSource, EventSeq, FormKinds, FormTable, Grants,
    Guarded, PeerId, Permission, Refusal, Schedule, SimLoop, SimWorld, Start, StoreKey, Stores,
    TickClock,
};
use nvsim_testkit::{Plugin, Plugins, schema};
pub use nvsim_testkit::{id, object, placed};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::{WorldCommand, WorldEvent};

use crate::commands::{join, leave, steer};
use crate::stores::players::{PLAYERS, body_of};
use crate::stores::wishes::halt;
use crate::{ActorCommand, ActorEvent, Character, CharacterId, Walk};

macro_rules! joined {
    ($($name:ident($command:ty, $event:ty)),*) => {
        /// A command of one of the domains.
        #[derive(Debug, Clone, PartialEq)]
        pub enum Command { $($name($command)),* }

        /// An event of one of the domains.
        #[derive(Debug, Clone, PartialEq)]
        pub enum Event { $($name($event)),* }

        $(impl From<$command> for Command {
            fn from(command: $command) -> Self { Self::$name(command) }
        }
        impl From<$event> for Event {
            fn from(event: $event) -> Self { Self::$name(event) }
        })*

        impl Command {
            fn apply(&self, change: &mut Change<'_, Event>) -> Result<Option<FormId>, Refusal> {
                match self { $(Self::$name(command) => command.apply(change)),* }
            }
        }

        impl Guarded for Command {
            fn permission(&self) -> Permission {
                match self { $(Self::$name(command) => command.permission()),* }
            }
        }
    };
}

joined!(
    World(WorldCommand, WorldEvent),
    Actors(ActorCommand, ActorEvent),
    Rest(Rest, Never)
);

/// The world comes to rest, or goes on. It stands for whoever does that in a game, such as a conversation.
#[derive(Debug, Clone, PartialEq)]
pub struct Rest(pub bool);

/// No event.
#[derive(Debug, Clone, PartialEq)]
pub enum Never {}

/// Whether the world rests.
const RESTS: StoreKey<bool> = StoreKey::new("test.rests");

impl Rest {
    // Like the commands of the domains, which can be refused.
    #[allow(clippy::unnecessary_wraps)]
    fn apply<E>(&self, change: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> {
        change.write(RESTS).insert(id(0, FIGURE), self.0);
        if self.0 {
            halt(change);
        }
        Ok(None)
    }
}

impl Guarded for Rest {
    fn permission(&self) -> Permission {
        crate::RUN
    }
}

/// The object that every body of the tests is, and a thing that lies in the world.
pub const FIGURE: u32 = 0x10;
pub const STONE: u32 = 0x20;

/// The player at the host, and two more.
pub const ANN: PeerId = crate::FIRST;
pub const BOB: PeerId = PeerId(1);
pub const CID: PeerId = PeerId(2);

/// The world of the tests.
pub const WORLD: fn() -> Vec<nvdata_testkit::plugin_file::RecordSpec> =
    || vec![object(FIGURE), placed(STONE, FIGURE, [1.0; 3])];

/// The reference that was made in play with this number.
pub fn made(number: u32) -> FormId {
    FormId::run_time(LocalId::new(number).unwrap())
}

/// The character with this number comes into the world, at this place when it is new.
pub fn joins(player: PeerId, character: u64, at: [f32; 3]) -> ActorCommand {
    let command = join::Command {
        player,
        character: CharacterId(character),
        base: id(0, FIGURE),
        at,
        around: 100,
    };
    command.into()
}

pub fn leaves(player: PeerId) -> ActorCommand {
    leave::Command { player }.into()
}

/// What a player sends who wants this and looks ahead.
pub const fn wants(walk: Walk, around: u16, jump: bool) -> steer::Command {
    steer::Command {
        walk,
        around,
        up: 0,
        jump,
    }
}

/// A game that starts from generated plugins. What a player may do in a session is granted to every player, and the
/// rest to the host alone.
pub struct Game {
    pub sim: SimLoop<Command, Event>,
    sent: u64,
}

impl Game {
    /// The world of the tests.
    pub fn new() -> Self {
        Self::of(&[("Base.esm", &[], &WORLD())])
    }

    pub fn of(plugins: &[Plugin<'_>]) -> Self {
        let plugins = Plugins::new(plugins);
        let mut kinds = FormKinds::new();
        nvsim_world::forms::register(&mut kinds);
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
        assert_eq!(problems, []);
        let apply = |command: &Command, change: &mut Change<'_, Event>| command.apply(change);
        let gate = Grants::new()
            .with(CommandSource::Input, crate::WRITE)
            .with_everything(CommandSource::Peer(ANN))
            .with_everything(CommandSource::Lab);
        let world = SimWorld::new(
            stores(&Arc::new(table)),
            Schedule::default(),
            apply,
            gate,
            4,
        )
        .unwrap();
        Self {
            sim: SimLoop::new(world, TickClock::default(), Vec::new()),
            sent: 0,
        }
    }

    pub fn stores(&self) -> &Stores {
        self.sim.world().stores()
    }

    /// Queues a command of this source for the next tick.
    pub fn send(&mut self, source: CommandSource, command: impl Into<Command>) {
        self.sent += 1;
        let envelope = CommandEnvelope {
            source,
            seq: self.sent,
            tick: self.sim.next_tick(),
            command: command.into(),
        };
        self.sim.queue(envelope).unwrap();
    }

    /// Makes one tick and returns the answers.
    pub fn tick(&mut self) -> Vec<Answer> {
        let mut answers = Vec::new();
        self.sim.run(1, |step| {
            answers.extend(step.report.answers.iter().map(|said| said.answer.clone()));
        });
        answers
    }

    /// Sends a command of this source, makes one tick, and gives the form that was made, or why the command was refused.
    pub fn does(
        &mut self,
        source: CommandSource,
        command: impl Into<Command>,
    ) -> Result<Option<FormId>, String> {
        self.send(source, command);
        match self.tick().remove(0) {
            Answer::Applied { created, .. } => Ok(created),
            Answer::Refused(refusal) => Err(refusal.to_string()),
            Answer::Dropped => panic!("nothing is dropped here"),
        }
    }

    /// The same for the host.
    pub fn host(&mut self, command: impl Into<Command>) -> Result<Option<FormId>, String> {
        self.does(CommandSource::Peer(ANN), command)
    }

    /// Where a reference stands, when it is in the world.
    pub fn at(&self, reference: FormId) -> Option<[f32; 3]> {
        let position = self.stores().get(POSITIONS).get(reference)?;
        Some(position.xyz())
    }

    /// The body of a player who is in the world.
    pub fn body(&self, player: PeerId) -> Option<FormId> {
        body_of(self.stores().get(PLAYERS), player)
    }

    pub fn character(&self, body: FormId) -> Character {
        *self.stores().get(PLAYERS).get(body).unwrap()
    }

    /// The events of this domain that are still kept.
    pub fn said(&self) -> Vec<ActorEvent> {
        let events = self.sim.world().events();
        let from = (0..).find_map(|seq| events.since(EventSeq(seq)).ok());
        let events = from.unwrap().filter_map(|record| match &record.event {
            Event::World(_) => None,
            Event::Rest(never) => match *never {},
            Event::Actors(event) => Some(event.clone()),
        });
        events.collect()
    }
}

fn stores(table: &Arc<FormTable>) -> Stores {
    let mut start = Start::new(table);
    nvsim_world::stores::register(&mut start);
    crate::stores::register(&mut start);
    start.store(RESTS, []);
    start.finish().unwrap()
}
