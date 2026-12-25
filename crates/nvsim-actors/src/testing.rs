// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a small game that has this domain and the world.

use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_resolve::{FormId, LocalId};
use nvsim_core::{
    Access, Answer, Change, CommandEnvelope, CommandSource, CoreSection, DomainSection, EventSeq,
    FormKinds, FormTable, Grants, Guarded, HashState, PeerId, Permission, Precision, Refusal,
    SaveCommand, Schedule, SimLoop, SimSystem, SimWorld, Start, StateHash, StoreKey, Stores,
    SystemId, Tick, TickClock,
};
use nvsim_save::{
    SaveError, SaveFile, SaveHeader, SaveSection as _, Section, SectionReader, SectionWriter,
    SessionKeys,
};
use nvsim_testkit::{Plugin, Plugins, schema};
pub use nvsim_testkit::{cell, id, object, placed};
use nvsim_world::commands::move_;
use nvsim_world::stores::positions::{POSITIONS, move_reference};
use nvsim_world::{Space, WorldCommand, WorldEvent, WorldSection};

use crate::commands::{join, leave, steer};
use crate::stores::players::{PLAYERS, body_of};
use crate::stores::wishes::{WISHES, bodies, halt};
use crate::{ActorCommand, ActorEvent, ActorsSection, CharacterId, Motion, Walk};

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

        impl SaveCommand for Command {
            fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
                match self { $(Self::$name(command) => {
                    out.text(stringify!($name))?;
                    command.write(keys, out)
                }),* }
            }

            fn read(
                version: u32,
                input: &mut SectionReader<'_>,
                keys: &SessionKeys<'_>,
            ) -> Result<Self, SaveError> {
                match input.text()? {
                    $(stringify!($name) => <$command>::read(version, input, keys).map(Self::$name),)*
                    other => panic!("no domain is called {other}"),
                }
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

impl SaveCommand for Rest {
    fn write(&self, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.bool(self.0);
        Ok(())
    }

    fn read(_: u32, input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Self, SaveError> {
        input.bool().map(Self)
    }
}

impl Guarded for Rest {
    fn permission(&self) -> Permission {
        crate::RUN
    }
}

/// The object that every body of the tests is, a thing that lies in the world, and the room in which a new body is.
pub const FIGURE: u32 = 0x10;
pub const STONE: u32 = 0x20;
pub const ROOM: u32 = 0x30;

/// The player at the host, and two more.
pub const ANN: PeerId = crate::FIRST;
pub const BOB: PeerId = PeerId(1);
pub const CID: PeerId = PeerId(2);

/// The world of the tests.
pub const WORLD: fn() -> Vec<nvdata_testkit::plugin_file::RecordSpec> = || {
    vec![
        object(FIGURE),
        cell(ROOM, None),
        placed(STONE, FIGURE, [1.0; 3]),
    ]
};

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
        space: Space::Inside(id(0, ROOM)),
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

/// Puts a reference somewhere else, as a door or a script would.
pub fn puts(reference: FormId, to: [f32; 3]) -> WorldCommand {
    move_::Command { reference, to }.into()
}

/// A mover of the tests. Full speed is 2 units in a tick, the ground is at 0 everywhere, and a jump lasts some ticks.
struct Mover;

/// What the mover keeps of a body.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Moves {
    way: [f32; 3],
    on_ground: bool,
}

/// How the bodies of the last tick moved.
const MOVES: StoreKey<Moves> = StoreKey::new("test.moves");

impl HashState for Moves {
    fn hash_state(&self, hash: &mut StateHash) {
        for number in &self.way {
            hash.put(number);
        }
        hash.put(&self.on_ground);
    }
}

impl SimSystem<Event> for Mover {
    fn id(&self) -> SystemId {
        SystemId("test.move")
    }

    fn access(&self) -> Access {
        let access = Access::new().reads(WISHES).reads(RESTS);
        access.writes(POSITIONS).writes(MOVES)
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        if rests(change) {
            return;
        }
        let bodies = bodies(change);
        let known = change.read(MOVES).iter().map(|(body, _)| body);
        let gone: Vec<_> = known
            .filter(|body| !bodies.iter().any(|(other, ..)| other == body))
            .collect();
        for body in gone {
            change.write(MOVES).remove(body);
        }
        for (body, position, wish) in bodies {
            let before = change.read(MOVES).get(body).copied();
            let [x, y, z] = position.xyz();
            let up = match before {
                Some(before) if before.on_ground && wish.jump => 4.0,
                Some(before) if !before.on_ground => before.way[2] - 0.25,
                _ => -0.25,
            };
            let [ahead_x, ahead_y] = wish.over_ground().map(|part| part * 2.0);
            let on_ground = z + up <= 0.0;
            let up = if on_ground { -z } else { up };
            move_reference(change, body, [x + ahead_x, y + ahead_y, z + up]).unwrap();
            let moves = Moves {
                way: [ahead_x, ahead_y, up],
                on_ground,
            };
            if before != Some(moves) {
                change.write(MOVES).insert(body, moves);
            }
        }
    }
}

fn rests(change: &Change<'_, Event>) -> bool {
    change.read(RESTS).iter().any(|(_, rests)| *rests)
}

/// What the crate that joins the domains answers for the mover.
fn motion(change: &Change<'_, Event>, body: FormId) -> Motion {
    let moves = change.read(MOVES).get(body);
    let way = moves.map_or([0.0; 3], |moves| moves.way);
    let per_second = if rests(change) { 0.0 } else { 60.0 };
    Motion {
        velocity: way.map(|units| units * per_second),
        on_ground: moves.is_none_or(|moves| moves.on_ground),
    }
}

/// A game that starts from generated plugins. What a player may do in a session is granted to every player, and the
/// rest to the host alone.
pub struct Game {
    plugins: Plugins,
    table: Arc<FormTable>,
    pub sim: SimLoop<Command, Event>,
    /// What sleeps, as sections of a save.
    asleep: SaveFile,
    sent: u64,
}

/// A save of a game. The mover of the tests has no section, so what it keeps goes along beside the file.
pub struct Saved {
    pub file: SaveFile,
    moves: Vec<(FormId, Moves)>,
    rests: Vec<(FormId, bool)>,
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
        crate::forms::register(&mut kinds);
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
        assert_eq!(problems, []);
        let table = Arc::new(table);
        let apply = |command: &Command, change: &mut Change<'_, Event>| command.apply(change);
        let gate = Grants::new()
            .with(CommandSource::Input, crate::WRITE)
            .with_everything(CommandSource::Peer(ANN))
            .with_everything(CommandSource::Lab);
        let mut systems = crate::systems(Access::new().reads(MOVES).reads(RESTS), motion);
        systems.push(Box::new(Mover));
        let schedule = Schedule::new(systems).unwrap();
        let world = SimWorld::new(stores(&table), schedule, apply, gate, 4).unwrap();
        let header = SaveHeader {
            plan_digest: [0; 32].into(),
            plugins: plugins.order().iter().cloned().collect(),
            tick: 0,
        };
        Self {
            plugins,
            table,
            asleep: SaveFile::new(header),
            sim: SimLoop::new(world, TickClock::default(), Vec::new()),
            sent: 0,
        }
    }

    pub fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(self.plugins.order())
    }

    pub fn hash(&self) -> Sha256 {
        self.sim.world().hash(Precision::Exact)
    }

    pub fn save(&self) -> Saved {
        let mut file = self.asleep.clone();
        file.header.tick = self.sim.world().tick().0;
        file.put::<CoreSection<Command>>(&self.sim.core(), &self.keys())
            .unwrap();
        self.put::<WorldSection>(&mut file);
        self.put::<ActorsSection>(&mut file);
        let (moves, rests) = (self.stores().get(MOVES), self.stores().get(RESTS));
        Saved {
            file,
            moves: moves.iter().map(|(body, moves)| (body, *moves)).collect(),
            rests: rests.iter().map(|(id, rests)| (id, *rests)).collect(),
            sent: self.sent,
        }
    }

    fn put<S: DomainSection>(&self, file: &mut SaveFile) {
        let keys = self.keys();
        let asleep = file.get::<S>(&keys).unwrap().unwrap_or_default();
        let section = S::of(self.stores(), &keys, asleep).unwrap();
        file.put::<S>(&section, &keys).unwrap();
    }

    /// Goes on from a save, from its bytes and in the same order as `nvsim-game`.
    pub fn load(&mut self, save: &Saved) {
        let mut file = SaveFile::read(&save.file.to_bytes().unwrap()).unwrap();
        let keys = SessionKeys::new(self.plugins.order());
        let core = file.get::<CoreSection<Command>>(&keys).unwrap().unwrap();
        let mut stores = stores(&self.table);
        let actors = file.get::<ActorsSection>(&keys).unwrap().unwrap();
        actors.check(Tick(file.header.tick)).unwrap();
        restore::<WorldSection>(&mut file, &mut stores, keys);
        restore::<ActorsSection>(&mut file, &mut stores, keys);
        for (body, moves) in &save.moves {
            let mut store = stores.get_mut(MOVES).at(Tick(0), &Start::ORIGIN);
            store.insert(*body, *moves);
        }
        for (id, rests) in &save.rests {
            let mut store = stores.get_mut(RESTS).at(Tick(0), &Start::ORIGIN);
            store.insert(*id, *rests);
        }
        self.sent = save.sent;
        file.header = self.asleep.header.clone();
        self.asleep = file;
        self.sim.load(core, stores);
    }

    /// Reads the section of this domain from its bytes.
    pub fn read(&self, body: Vec<u8>) -> Result<ActorsSection, SaveError> {
        let mut file = self.asleep.clone();
        file.insert(Section::new(
            ActorsSection::ID,
            ActorsSection::VERSION,
            body,
        ));
        file.get::<ActorsSection>(&self.keys()).map(Option::unwrap)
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

fn restore<S: DomainSection>(file: &mut SaveFile, stores: &mut Stores, keys: SessionKeys<'_>) {
    let section = file.get::<S>(&keys).unwrap().unwrap();
    let asleep = section.restore(stores, &keys);
    file.put::<S>(&asleep, &keys).unwrap();
}

fn stores(table: &Arc<FormTable>) -> Stores {
    let mut start = Start::new(table);
    nvsim_world::stores::register(&mut start);
    crate::stores::register(&mut start);
    start.store(RESTS, []);
    start.store(MOVES, []);
    start.finish().unwrap()
}
