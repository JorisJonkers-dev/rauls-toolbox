// SPDX-License-Identifier: GPL-3.0-only

//! Records of quests, conversations and land, for a made-up place in which somebody plays.

use nvdata_land::write::{Heights, encode_vhgt};
use nvdata_resolve::{FormId, LocalId};
use nvdata_testkit::plugin_file::{GroupSpec, RecordSpec};
use nvsim_actors::commands::join;
use nvsim_actors::{ActorCommand, CharacterId};
use nvsim_core::{CommandSource, PeerId};
use nvsim_world::Space;

use crate::{CellSpec, cell, id, worldspace};

/// A topic with its lines, which stand in the group of its children.
pub struct Topic {
    record: RecordSpec,
    lines: Vec<RecordSpec>,
}

impl Topic {
    /// The topic with this name. Its text is made up.
    #[must_use]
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
#[must_use]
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
#[must_use]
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
#[must_use]
pub fn choices(line: RecordSpec, topics: &[u32]) -> RecordSpec {
    let add = |line: RecordSpec, topic: &u32| line.sub(b"TCLT", &topic.to_le_bytes());
    topics.iter().fold(line, add)
}

/// Whom a condition asks in a conversation.
#[derive(Clone, Copy)]
pub enum Whom {
    /// The one who speaks.
    Speaker = 0,
    /// The player who leads.
    Player = 2,
}

/// A condition: this function gives at least `least`.
#[must_use]
pub fn asks(whom: Whom, function: u32, parameters: [u32; 2], least: f32) -> Vec<u8> {
    let marks = 0x60 | whom as u32;
    let [first, second] = parameters;
    let parts = [marks, least.to_bits(), function, first, second, 0, 0];
    parts.iter().flat_map(|part| part.to_le_bytes()).collect()
}

/// A quest with these stages. Each has one entry, to which a script can be added.
#[must_use]
pub fn quest(local: u32, runs: bool) -> RecordSpec {
    RecordSpec::new(b"QUST", local).sub(b"DATA", &[u8::from(runs), 0])
}

/// The quest with one more stage, whose one entry begins here.
#[must_use]
pub fn stage(quest: RecordSpec, number: i16) -> RecordSpec {
    let quest = quest.sub(b"INDX", &number.to_le_bytes());
    quest.sub(b"QSDT", &[0])
}

/// The quest with one more objective.
#[must_use]
pub fn objective(quest: RecordSpec, number: i32) -> RecordSpec {
    quest.sub(b"QOBJ", &number.to_le_bytes())
}

/// The worldspace of these places.
pub const WORLD: u32 = 0x1000;
/// The cell of the grid at 0, 0 and those east of it, one after the other. Each has a land.
pub const FIELDS: u32 = 0x1100;

/// How high the land is here. It rises to the east and to the north.
#[must_use]
pub fn ground([x, y, _]: [f32; 3]) -> f32 {
    x / 16.0 + y / 8.0
}

/// The [`WORLD`]: one cell for each of these lists of references, from the west to the east.
///
/// # Panics
///
/// Panics when there are more than 65,536 cells.
#[must_use]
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
#[must_use]
pub fn players(count: u16) -> Vec<CommandSource> {
    match count {
        1 => vec![CommandSource::Input],
        _ => (0..count)
            .map(|it| CommandSource::Peer(PeerId(it)))
            .collect(),
    }
}

/// Lets a player come into the [`WORLD`] with a character of the same number, as the person of this record.
#[must_use]
pub fn joins(player: u16, base: u32, at: [f32; 3]) -> ActorCommand {
    joins_at(player, base, Space::World(id(0, WORLD)), at)
}

/// The same for a room. A player is near everything that is in the same room, so the scripts there run.
#[must_use]
pub fn joins_in(room: u32, player: u16, base: u32, at: [f32; 3]) -> ActorCommand {
    joins_at(player, base, Space::Inside(id(0, room)), at)
}

/// The first reference that is made in play in a game: the body of whoever comes first.
///
/// # Panics
///
/// Never: 0 is the number of a form.
#[must_use]
pub fn first_made() -> FormId {
    FormId::run_time(LocalId::new(0).expect("the first number"))
}

fn joins_at(player: u16, base: u32, space: Space, at: [f32; 3]) -> ActorCommand {
    let command = join::Command {
        player: PeerId(player),
        character: CharacterId(player.into()),
        base: id(0, base),
        space,
        at,
        around: 0,
    };
    command.into()
}

/// Something that holds this many of a thing: a container or a person.
#[must_use]
pub fn holder(kind: [u8; 4], local: u32, thing: u32, count: i32) -> RecordSpec {
    let entry = [thing.to_le_bytes(), count.to_le_bytes()].concat();
    RecordSpec::new(&kind, local).sub(b"CNTO", &entry)
}

/// The same person with so much health. One whose record says nothing about it has none, and is dead.
#[must_use]
pub fn healthy(person: RecordSpec, health: i32) -> RecordSpec {
    let attributes = [5; 7];
    person.sub(b"DATA", &[&health.to_le_bytes()[..], &attributes].concat())
}
