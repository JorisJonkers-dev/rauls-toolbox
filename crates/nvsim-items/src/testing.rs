// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a small game that has this domain and the ones that it needs.

use std::io;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_resolve::{FormId, LocalId};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_core::{
    Access, Answer, Change, CommandEnvelope, CommandSource, CoreSection, DomainSection, EventSeq,
    FormKinds, FormProblem, FormTable, Grants, Guarded, PeerId, Permission, Precision, Refusal,
    SaveCommand, Schedule, SimLoop, SimSystem, SimWorld, Start, Stores, Tick, TickClock,
};
use nvsim_save::{
    SaveError, SaveFile, SaveHeader, SaveSection as _, Section, SectionReader, SectionWriter,
    SessionKeys,
};
use nvsim_testkit::{CellSpec, Plugin, Plugins, cell, inner_cells, schema};
pub use nvsim_testkit::{id, object, placed};
use nvsim_time::stores::rules::{TimeRules, hand_in};
use nvsim_time::{TimeCommand, TimeEvent, TimeSection};
use nvsim_world::forms::reference::ReferenceForm;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::{Space, WorldCommand, WorldEvent, WorldSection};

use crate::stores::held::HELD;
use crate::stores::lying::LYING;
use crate::{Contents, ItemCommand, ItemEvent, ItemsSection, Thing};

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
    Time(TimeCommand, TimeEvent),
    Items(ItemCommand, ItemEvent)
);

/// The base forms of the tests: a chest, two kinds of thing, somebody, a faction, and the person of each player.
pub const CHEST: u32 = 0x10;
pub const CUP: u32 = 0x11;
pub const COIN: u32 = 0x12;
pub const SMITH: u32 = 0x13;
pub const GUILD: u32 = 0x14;
/// Two chests and two people in the world, and a cup that lies there.
pub const BOX: u32 = 0x20;
pub const CRATE: u32 = 0x21;
pub const ANN: u32 = 0x22;
pub const BOB: u32 = 0x23;
pub const LAID: u32 = 0x24;
/// Two cells.
pub const CELL: u32 = 0x30;
pub const OTHER_CELL: u32 = 0x31;
/// The room in which everything of the first plugin is that is in the world.
const ROOM: u32 = 0x32;
/// A condition.
pub const WORN: f32 = 0.5;

pub fn room() -> Space {
    Space::Inside(of(ROOM))
}

/// A plugin that has its references in the [`room`].
fn in_the_room((_, masters, records): &Plugin<'_>) -> PluginFile {
    let is_placed = |record: &RecordSpec| [*b"REFR", *b"ACHR"].contains(&record.sig);
    let records = records.iter().cloned();
    let (placed, others): (Vec<_>, Vec<_>) = records.partition(is_placed);
    let start = PluginFile::new();
    let file = masters.iter().fold(start, |file, name| file.master(name));
    let others = others.into_iter();
    let others = others.fold(GroupSpec::top(b"MISC"), GroupSpec::record);
    let room = CellSpec::new(cell(ROOM, None), placed);
    file.group(others).group(inner_cells(vec![room]))
}

/// A record without a subrecord.
pub fn bare(kind: [u8; 4], local: u32) -> RecordSpec {
    RecordSpec::new(&kind, local)
}

/// The record of a person in the world.
pub fn person(local: u32, base: u32) -> RecordSpec {
    bare(*b"ACHR", local).sub(b"NAME", &base.to_le_bytes())
}

/// The world of the tests.
pub fn records() -> Vec<RecordSpec> {
    vec![
        bare(*b"CONT", CHEST),
        bare(*b"MISC", CUP),
        bare(*b"CMNY", COIN),
        bare(*b"NPC_", SMITH),
        bare(*b"FACT", GUILD),
        placed(BOX, CHEST, [1.0; 3]),
        placed(CRATE, CHEST, [2.0; 3]),
        person(ANN, SMITH),
        person(BOB, SMITH),
        placed(LAID, CUP, [3.0; 3]),
    ]
}

/// An entry of a container or of a person.
pub fn entry(base: u32, count: i32) -> Vec<u8> {
    [base.to_le_bytes(), count.to_le_bytes()].concat()
}

/// What says more about the entry before it: the owner, the four bytes of the rank, and the condition.
pub fn more(owner: u32, rank: i32, condition: f32) -> Vec<u8> {
    [
        owner.to_le_bytes(),
        rank.to_le_bytes(),
        condition.to_le_bytes(),
    ]
    .concat()
}

/// A levelled list with its chance of nothing, its marks, and its entries: a level, a form and a count each.
pub fn list(local: u32, nothing: u8, marks: u8, entries: &[(u16, u32, u16)]) -> RecordSpec {
    let list = bare(*b"LVLI", local);
    let list = list.sub(b"LVLD", &[nothing]).sub(b"LVLF", &[marks]);
    entries.iter().fold(list, |list, (level, form, count)| {
        let level = u32::from(*level).to_le_bytes();
        let count = u32::from(*count).to_le_bytes();
        list.sub(b"LVLO", &[level, form.to_le_bytes(), count].concat())
    })
}

/// The form of the first plugin with this number.
pub fn of(local: u32) -> FormId {
    id(0, local)
}

/// The reference that was made in play with this number.
pub fn made(number: u32) -> FormId {
    FormId::run_time(LocalId::new(number).unwrap())
}

/// A game that starts from generated plugins.
pub struct Game {
    plugins: Plugins,
    table: Arc<FormTable>,
    pub problems: Vec<FormProblem>,
    pub sim: SimLoop<Command, Event>,
    /// What sleeps, as sections of a save.
    asleep: SaveFile,
    sent: u64,
}

impl Game {
    /// The world of the tests.
    pub fn new() -> Self {
        Self::of(&[("Base.esm", &[], &records())])
    }

    pub fn of(plugins: &[Plugin<'_>]) -> Self {
        let files = plugins.iter().map(|plugin| (plugin.0, in_the_room(plugin)));
        let plugins = Plugins::from_files(&files.collect::<Vec<_>>());
        let mut kinds = FormKinds::new();
        nvsim_world::forms::register(&mut kinds);
        nvsim_time::forms::register(&mut kinds);
        crate::forms::register(&mut kinds);
        let open = |plugin: &_| -> io::Result<_> { plugins.open(plugin) };
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
        let table = Arc::new(table);
        let apply = |command: &Command, change: &mut Change<'_, Event>| command.apply(change);
        let gate = [1, 2]
            .into_iter()
            .fold(Grants::new(), |gate, peer| {
                gate.with(CommandSource::Peer(PeerId(peer)), crate::WRITE)
            })
            .with_everything(CommandSource::Lab);
        let schedule = Schedule::new(systems()).unwrap();
        let world = SimWorld::new(stores(&table), schedule, apply, gate, 4).unwrap();
        let header = SaveHeader {
            plan_digest: [0; 32].into(),
            plugins: plugins.order().iter().cloned().collect(),
            tick: 0,
        };
        Self {
            plugins,
            table,
            problems,
            sim: SimLoop::new(world, TickClock::default(), Vec::new()),
            asleep: SaveFile::new(header),
            sent: 0,
        }
    }

    pub fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(self.plugins.order())
    }

    /// The stores of this game before its first tick, for a test that owns them.
    pub fn fresh(&self) -> Stores {
        stores(&self.table)
    }

    pub fn stores(&self) -> &Stores {
        self.sim.world().stores()
    }

    /// Queues a command of this source for the next tick.
    pub fn send_as(&mut self, source: CommandSource, command: impl Into<Command>) {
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

    /// Sends a command, makes one tick, and gives the form that was made, or why the command was refused.
    pub fn does(&mut self, command: impl Into<ItemCommand>) -> Result<Option<FormId>, String> {
        self.send_as(CommandSource::Lab, command.into());
        match self.tick().remove(0) {
            Answer::Applied { created, .. } => Ok(created),
            Answer::Refused(refusal) => Err(refusal.to_string()),
            Answer::Dropped => panic!("nothing is dropped here"),
        }
    }

    /// The stacks of a holder that somebody has looked into.
    pub fn holds(&self, holder: FormId) -> Option<Vec<(Thing, u32)>> {
        let contents: &Contents = self.stores().get(HELD).get(holder)?;
        Some(
            contents
                .stacks()
                .map(|(thing, count)| (*thing, count))
                .collect(),
        )
    }

    /// The events of this domain that are still kept, without those that say that a holder was looked into.
    pub fn said(&self) -> Vec<ItemEvent> {
        let events = self.sim.world().events();
        let from = (0..).find_map(|seq| events.since(EventSeq(seq)).ok());
        let events = from.unwrap().filter_map(|record| match &record.event {
            Event::World(_) | Event::Time(_) | Event::Items(ItemEvent::Filled(_)) => None,
            Event::Items(event) => Some(event.clone()),
        });
        events.collect()
    }

    /// How many things of a base form there are that somebody holds or that lie in the world. It counts from outside,
    /// with nothing of the functions that move them.
    pub fn counted(&self, base: FormId) -> u64 {
        let stores = self.stores();
        let held = stores
            .get(HELD)
            .iter()
            .flat_map(|(_, contents)| contents.stacks());
        let held = held.filter(|(thing, _)| thing.base == base);
        let held: u64 = held.map(|(_, count)| u64::from(count)).sum();
        let there = stores.get(POSITIONS).iter().filter(|(id, _)| {
            let form = stores.forms().get::<ReferenceForm>(*id).unwrap();
            form.base == base
        });
        let lying = stores.get(LYING);
        let there: u64 = there
            .map(|(id, _)| lying.get(id).map_or(1, |lies| u64::from(lies.count)))
            .sum();
        held + there
    }

    pub fn hash(&self) -> Sha256 {
        self.sim.world().hash(Precision::Exact)
    }

    pub fn save(&self) -> SaveFile {
        let mut save = self.asleep.clone();
        save.header.tick = self.sim.world().tick().0;
        save.put::<CoreSection<Command>>(&self.sim.core(), &self.keys())
            .unwrap();
        self.put::<WorldSection>(&mut save);
        self.put::<TimeSection>(&mut save);
        self.put::<ItemsSection>(&mut save);
        save
    }

    fn put<S: DomainSection>(&self, save: &mut SaveFile) {
        let keys = self.keys();
        let asleep = save.get::<S>(&keys).unwrap().unwrap_or_default();
        let section = S::of(self.stores(), &keys, asleep).unwrap();
        save.put::<S>(&section, &keys).unwrap();
    }

    /// Goes on from a save, from its bytes and in the same order as `nvsim-game`.
    pub fn load(&mut self, save: &SaveFile) {
        self.load_with(save, |_| ());
    }

    /// Takes a body out of the world and leaves the rest, as `nvsim-actors` does when its player leaves. No domain of
    /// these tests has players, so it happens between two ticks.
    pub fn takes_out(&mut self, body: FormId) {
        self.load_with(&self.save(), |stores| {
            let mut positions = stores.get_mut(POSITIONS).at(Tick(0), &Start::ORIGIN);
            assert!(positions.remove(body).is_some(), "{body} is not there");
        });
    }

    fn load_with(&mut self, save: &SaveFile, changes: impl FnOnce(&mut Stores)) {
        let mut save = SaveFile::read(&save.to_bytes().unwrap()).unwrap();
        let keys = SessionKeys::new(self.plugins.order());
        let core = save.get::<CoreSection<Command>>(&keys).unwrap().unwrap();
        let mut stores = stores(&self.table);
        restore::<WorldSection>(&mut save, &mut stores, keys);
        restore::<TimeSection>(&mut save, &mut stores, keys);
        restore::<ItemsSection>(&mut save, &mut stores, keys);
        changes(&mut stores);
        // No number of a command is used twice, also not after many loads.
        self.sent = 1000 * (save.header.tick + 1);
        save.header = self.asleep.header.clone();
        self.asleep = save;
        self.sim.load(core, stores);
    }

    /// What this section says is asleep.
    pub fn asleep(&self) -> ItemsSection {
        let asleep = self.asleep.get::<ItemsSection>(&self.keys());
        asleep.unwrap().unwrap_or_default()
    }

    /// Reads the section of this domain from its bytes.
    pub fn read(&self, body: Vec<u8>) -> Result<ItemsSection, SaveError> {
        let mut save = self.save();
        save.insert(Section::new(ItemsSection::ID, ItemsSection::VERSION, body));
        save.get::<ItemsSection>(&self.keys()).map(Option::unwrap)
    }
}

fn restore<S: DomainSection>(save: &mut SaveFile, stores: &mut Stores, keys: SessionKeys<'_>) {
    let section = save.get::<S>(&keys).unwrap().unwrap();
    let asleep = section.restore(stores, &keys);
    save.put::<S>(&asleep, &keys).unwrap();
}

fn systems() -> Vec<Box<dyn SimSystem<Event>>> {
    // The reference `BOX` is in the first cell, and every other in the second.
    let cell_of =
        |_: &Change<'_, Event>, id: FormId| Some(of(if id == of(BOX) { CELL } else { OTHER_CELL }));
    let mut systems = nvsim_time::systems();
    systems.extend(crate::systems(Access::new(), cell_of));
    systems
}

fn stores(table: &Arc<FormTable>) -> Stores {
    let mut start = Start::new(table);
    nvsim_world::stores::register(&mut start);
    nvsim_time::stores::register(&mut start);
    crate::stores::register(&mut start);
    let mut stores = start.finish().unwrap();
    // A cell expires after three days here.
    let hours_to_respawn = Some(72);
    hand_in(&mut stores, TimeRules { hours_to_respawn });
    stores
}
