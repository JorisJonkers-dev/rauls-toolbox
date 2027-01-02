// SPDX-License-Identifier: GPL-3.0-only

//! The plugin: what each piece is, where it stands, the cells with their land, the weathers, and who the player is.

use std::collections::BTreeMap;

use nvdata_testkit::plugin_file::{Entry, GroupSpec, PluginFile, RecordSpec};
use nvsim_testkit::records::healthy;
use nvsim_testkit::script::a_global;
use nvsim_testkit::{CellSpec, cell, inner_cells, worldspace};

use super::ground::{CELLS, SQUARES, land, textures};
use super::pictures::Pictures;
use super::town::{Placed, Put, Space, Town};
use super::units::{UNITS, angles, to_plugin};
use super::weather;
use crate::kit::{Frame, Kind, Lamp, Map, Name, Piece, turned};

/// The worldspace.
pub(super) const WORLD: u32 = 0x100;
/// The cell that stands for all of it and holds what is persistent.
const STAND_IN: u32 = 0x101;
const CLIMATE: u32 = 0x110;
const WEATHERS: u32 = 0x111;
/// The first of the four numbers of the clock.
const CLOCK: u32 = 0x11a;
/// The day on which a game in the town begins: 4 May 2281, whose midnight has a full moon. The month counts from 1,
/// as everybody writes it. The program that starts the town hands this day over where it starts it, in the file of
/// the views; no rule of the engine reads it out of the plugin.
pub(super) const BEGIN_DAY: [u16; 3] = [2281, 5, 4];
/// The globals of the clock before the first tick: noon on that day. They say the same day as `BEGIN_DAY`, so that
/// nothing reads another one before the clock has written them; the months of the globals count from 0.
const BEGINS: [(&str, u8, f32); 4] = [
    ("GameHour", b'f', 12.0),
    ("GameDay", b's', BEGIN_DAY[2] as f32),
    ("GameMonth", b's', (BEGIN_DAY[1] - 1) as f32),
    ("GameYear", b's', BEGIN_DAY[0] as f32),
];
/// The water of the sinkhole.
const WATER: u32 = 0x119;
/// Who the player is.
pub(super) const PLAYER: u32 = 0x120;
/// The first cell, the first land, the first room and the first person.
const FIRST_CELL: u32 = 0x2000;
const FIRST_LAND: u32 = 0x2800;
const FIRST_ROOM: u32 = 0x3000;
const FIRST_PERSON: u32 = 0x4000;
/// The first of the things that stand in the town, and the first of the people in it. Every kit has its ids below them.
pub(super) const FIRST_PUT: u32 = 0x80_0000;
const FIRST_IN_TOWN: u32 = 0xc0_0000;

/// How many units a cell is wide.
const CELL: f32 = 4096.0;
/// In the header of a record: it is always in the memory, and it is seen from afar.
const PERSISTENT: u32 = 0x400;
const FROM_AFAR: u32 = 0x8000;

/// A piece with the number of its record.
pub(super) type Made = (u32, Piece);

pub(super) const fn person(number: u32) -> u32 {
    FIRST_IN_TOWN + number
}

pub(super) const fn room(number: u32) -> u32 {
    FIRST_ROOM + number
}

pub(super) fn weather(of: crate::map::Weather) -> u32 {
    let number = weather::ALL.iter().position(|one| *one == of);
    let number = number.expect("every weather is in the list");
    WEATHERS + u32::try_from(number).expect("there are five")
}

/// What the town has before any kit brings something: the textures of its ground, the player, the weathers, the water and the
/// clock.
/// `sown` has the ids of the plants that grow by themselves, and `gravel` of those that grow on the gravel as well.
pub(super) fn first(sown: &[u32], gravel: &[u32], pictures: &mut Pictures) -> Vec<RecordSpec> {
    let mut top = textures(sown, gravel, pictures);
    top.extend([
        healthy(
            RecordSpec::new(b"NPC_", PLAYER).sub(b"EDID", b"TownVisitor\0"),
            100,
        ),
        weather::climate(CLIMATE, weather::ALL.map(weather)),
        RecordSpec::new(b"WATR", WATER).sub(b"EDID", b"TownPond\0"),
    ]);
    for ((name, kind, value), id) in BEGINS.into_iter().zip(CLOCK..) {
        let name = format!("{name}\0");
        top.push(a_global(id, kind, value).sub(b"EDID", name.as_bytes()));
    }
    top.extend(weather::ALL.map(|one| weather::record(weather(one), one)));
    top
}

/// The whole plugin.
pub(super) fn plugin(pieces: &[Made], town: &Town, pictures: &mut Pictures) -> Vec<u8> {
    let by_name: BTreeMap<_, _> = pieces.iter().map(|one| (&one.1.name, one)).collect();
    let sown = pieces.iter().filter(|(_, piece)| is_sown(&piece.kind));
    let sown: Vec<u32> = sown.map(|(id, _)| *id).collect();
    let gravel = pieces.iter().filter(|(_, piece)| on_gravel(&piece.kind));
    let gravel: Vec<u32> = gravel.map(|(id, _)| *id).collect();
    let mut top = first(&sown, &gravel, pictures);
    top.extend(pieces.iter().filter_map(|(id, piece)| object(*id, piece)));
    top.extend(town.records().iter().cloned());
    let own = |name: &str| who(town, name);
    for ((somebody, ..), number) in town.people().iter().zip(FIRST_PERSON..) {
        if own(somebody.name).is_none() {
            let record = RecordSpec::new(b"NPC_", number);
            let record = record.sub(b"EDID", (known_as(somebody.name) + "\0").as_bytes());
            top.push(healthy(record, 50));
        }
    }

    let mut held = Held::default();
    for (put, number) in town.puts().iter().zip(0_u32..) {
        let (id, piece) = by_name[&put.piece];
        if recorded(&piece.kind) {
            let record = reference(FIRST_PUT + number, *id, piece, put, town, &by_name);
            held.take(record, put.space, put.at);
        }
    }
    for ((somebody, at, space), number) in town.people().iter().zip(0_u32..) {
        let [x, y, z] = at.at;
        let ground = match space {
            Space::Open => town.map().height(x, z),
            Space::Room(_) => 0.0,
        };
        let at_ground = [x, ground + y, z];
        let mut record = RecordSpec::new(b"ACHR", person(number))
            .sub(
                b"NAME",
                &own(somebody.name)
                    .unwrap_or(FIRST_PERSON + number)
                    .to_le_bytes(),
            )
            .sub(b"DATA", &placed(at_ground, [0.0, at.yaw, 0.0]));
        record.flags |= PERSISTENT;
        held.take(record, *space, at_ground);
    }

    let mut kinds: BTreeMap<[u8; 4], GroupSpec> = BTreeMap::new();
    for record in top {
        let group = kinds
            .entry(record.sig)
            .or_insert_with(|| GroupSpec::top(&record.sig));
        group.entries.push(Entry::Record(record));
    }
    let rooms = town.rooms().iter().zip(0_u32..);
    let rooms = rooms.map(|(name, number)| {
        let (persistent, temporary) = held.rooms.remove(&number).unwrap_or_default();
        CellSpec {
            record: cell(room(number), None)
                .sub(b"EDID", (room_id(name) + "\0").as_bytes())
                .sub(b"XCLL", &weather::of_a_room()),
            persistent,
            temporary,
        }
    });
    let rooms = rooms.collect();
    let file = kinds
        .into_values()
        .fold(PluginFile::new(), PluginFile::group);
    file.master_flag(true)
        .group(inner_cells(rooms))
        .group(outside(town.map(), held))
        .build()
}

/// The editor id of somebody: `TownOldMabel`.
pub(super) fn known_as(name: &str) -> String {
    format!("Town{}", name.replace(' ', ""))
}

/// The editor id that a kit gave to a record of its own.
pub(super) fn own_id(record: &RecordSpec) -> Option<String> {
    let sub = record.subs.iter().find(|sub| sub.sig == *b"EDID")?;
    let text = String::from_utf8_lossy(&sub.data);
    Some(text.trim_end_matches('\0').to_owned())
}

/// The record of somebody that a kit wrote itself, by the editor id.
fn who(town: &Town, name: &str) -> Option<u32> {
    let name = known_as(name);
    let mut all = town.records().iter();
    let found = all.find(|record| record.sig == *b"NPC_" && own_id(record).as_ref() == Some(&name));
    found.map(|record| record.form_id)
}

/// What is persistent and what is not.
type Both = (Vec<RecordSpec>, Vec<RecordSpec>);

/// The things of the town by where they are.
#[derive(Default)]
struct Held {
    persistent: Vec<RecordSpec>,
    cells: BTreeMap<[i16; 2], Vec<RecordSpec>>,
    rooms: BTreeMap<u32, Both>,
}

impl Held {
    fn take(&mut self, record: RecordSpec, space: Space, at: [f32; 3]) {
        let persistent = record.flags & PERSISTENT != 0;
        match space {
            Space::Room(number) => {
                let room = self.rooms.entry(number).or_default();
                let list = if persistent { &mut room.0 } else { &mut room.1 };
                list.push(record);
            }
            Space::Open if persistent => self.persistent.push(record),
            Space::Open => {
                let [x, y, _] = to_plugin(at);
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "the town is some cells wide"
                )]
                let grid = [x, y].map(|n| (n / CELL).floor() as i16);
                self.cells.entry(grid).or_default().push(record);
            }
        }
    }
}

/// The worldspace with its cells.
fn outside(map: &Map, mut held: Held) -> GroupSpec {
    let [[west, east], [south, north]] = CELLS;
    let mut cells = Vec::new();
    for (grid, number) in (south..=north)
        .flat_map(|north| (west..=east).map(move |east| [east, north]))
        .zip(0_u32..)
    {
        let mut things = vec![land(FIRST_LAND + number, map, grid)];
        things.extend(held.cells.remove(&grid).unwrap_or_default());
        let mut points = (0..=SQUARES).flat_map(|n| (0..=SQUARES).map(move |e| [e, n]));
        let has_water = points.any(|[e, n]| {
            let high = map.drawn(grid[0] * SQUARES + e, grid[1] * SQUARES + n);
            f32::from(high) * 8.0 < Map::WATER * UNITS
        });
        let record = if has_water {
            let place = grid.map(|n| i32::from(n).to_le_bytes()).concat();
            RecordSpec::new(b"CELL", FIRST_CELL + number)
                .sub(b"DATA", &[2])
                .sub(b"XCLC", &place)
                .sub(b"XCLW", &(Map::WATER * UNITS).to_le_bytes())
        } else {
            cell(FIRST_CELL + number, Some(grid.map(i32::from)))
        };
        cells.push(CellSpec::new(record, things));
    }
    assert!(
        held.cells.is_empty(),
        "something stands beyond the land, in the cells {:?}",
        held.cells.keys()
    );
    // The land where nothing is said lies far below, and the water where nothing is said is that of the sinkhole.
    let heights = [-2048.0, Map::WATER * UNITS];
    let world = RecordSpec::new(b"WRLD", WORLD)
        .sub(b"EDID", b"TamariskJunction\0")
        .sub(b"FULL", b"Tamarisk Junction\0")
        .sub(b"CNAM", &CLIMATE.to_le_bytes())
        .sub(b"NAM2", &WATER.to_le_bytes())
        .sub(b"DNAM", &heights.map(f32::to_le_bytes).concat());
    let mut stand_in = CellSpec::new(RecordSpec::new(b"CELL", STAND_IN), Vec::new());
    stand_in.persistent = held.persistent;
    worldspace(world, stand_in, cells)
}

/// The editor id of a room: `house-5` makes `TownRoomHouse5`.
pub(super) fn room_id(name: &str) -> String {
    let words = name.split(['-', '_', ' ']);
    words.fold("TownRoom".to_owned(), |id, word| {
        let (first, rest) = word.split_at(word.len().min(1));
        id + &first.to_ascii_uppercase() + rest
    })
}

/// Whether a piece has a record of its own. A person is one record with several models, so its body, head, hair, eyes and
/// clothes are files only, until the engine reads the records of what people wear.
pub(super) const fn recorded(kind: &Kind) -> bool {
    !matches!(
        kind,
        Kind::Body { .. } | Kind::Head { .. } | Kind::Hair | Kind::Eyes | Kind::Worn { .. }
    )
}

/// Whether it grows by itself where the ground is right for it. Nobody puts one anywhere.
pub(super) const fn is_sown(kind: &Kind) -> bool {
    matches!(kind, Kind::Plant(plant) if plant.sown)
}

/// Whether a sown plant grows on the gravel below the cliffs as well as on the scrub.
pub(super) const fn on_gravel(kind: &Kind) -> bool {
    matches!(kind, Kind::Plant(plant) if plant.sown && plant.on_gravel)
}

/// The smallest box around what is seen of a piece, in the axes of the town.
fn bounds(piece: &Piece) -> [[f32; 3]; 2] {
    let points = piece.near.iter().flat_map(|part| &part.at);
    points.fold([[f32::MAX; 3], [f32::MIN; 3]], |[low, high], at| {
        [
            [0, 1, 2].map(|n| low[n].min(at[n])),
            [0, 1, 2].map(|n| high[n].max(at[n])),
        ]
    })
}

/// What a piece is. The layout of each record is that of `nvdata-records`.
fn object(id: u32, piece: &Piece) -> Option<RecordSpec> {
    if !recorded(&piece.kind) {
        return None;
    }
    let sig = match &piece.kind {
        Kind::Door => b"DOOR",
        Kind::Lamp(lamp) if lamp.burns => b"LIGH",
        Kind::Holds => b"CONT",
        Kind::Seat => b"FURN",
        Kind::Taken => b"MISC",
        Kind::Pushed => b"MSTT",
        Kind::Plant(plant) if plant.sown => b"GRAS",
        // A lamp that is dead gives no light, and a plant stands still until the wind has a mark for it.
        _ => b"STAT",
    };
    let [low, high] = bounds(piece).map(to_plugin);
    let corners = [
        [low[0], high[1], low[2]].map(f32::floor),
        [high[0], low[1], high[2]].map(f32::ceil),
    ];
    #[allow(
        clippy::cast_possible_truncation,
        reason = "a piece is some metres long"
    )]
    let bytes = |n: f32| (n as i16).to_le_bytes();
    let corners = corners.concat().into_iter().flat_map(bytes);
    let file = piece.name.file().replacen(r"meshes\", "", 1) + "\0";
    let mut record = RecordSpec::new(sig, id)
        .sub(b"EDID", (piece.name.editor_id() + "\0").as_bytes())
        .sub(b"OBND", &corners.collect::<Vec<_>>())
        .sub(b"MODL", file.as_bytes());
    if !piece.far.is_empty() {
        record.flags |= FROM_AFAR;
    }
    Some(match &piece.kind {
        Kind::Plant(plant) if plant.sown => record.sub(b"DATA", &sown(bounds(piece))),
        Kind::Lamp(lamp) if lamp.burns => light(record, lamp),
        Kind::Door => record.sub(b"FNAM", &[0]),
        // It does not fill again, and weighs nothing.
        Kind::Holds => record.sub(b"DATA", &[0; 5]),
        // One place to sit.
        Kind::Seat => record.sub(b"MNAM", &1_u32.to_le_bytes()),
        // Its price and its weight.
        Kind::Taken => record.sub(
            b"DATA",
            &[1_i32.to_le_bytes(), 0.5_f32.to_le_bytes()].concat(),
        ),
        Kind::Pushed => record.sub(b"DATA", &[0]),
        _ => record,
    })
}

/// How a plant grows by itself. Each kind covers about the same part of the ground, so there are few of the large ones.
fn sown([low, high]: [[f32; 3]; 2]) -> Vec<u8> {
    /// So many square metres of a plant come to one of its spots, of which each has 0.84 square metres.
    const COVERS: f32 = 0.030;
    let area = (high[0] - low[0]) * (high[2] - low[2]);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 1 to 100"
    )]
    let density = (100.0 * COVERS / area.max(1e-3)).clamp(1.0, 100.0) as u8;
    // Not on what is steeper than 32 degrees, and with no rule for water.
    let mut data = vec![density, 0, 32, 0, 0, 0, 0, 0];
    data.extend(7_u32.to_le_bytes());
    // How far from its spot, how much the heights and the colours differ, and the period of its wave.
    for number in [48.0_f32, 0.35, 0.22, 3.0] {
        data.extend(number.to_le_bytes());
    }
    // One that is higher is wider too.
    data.extend([0x02, 0, 0, 0]);
    data
}

fn light(record: RecordSpec, lamp: &Lamp) -> RecordSpec {
    let [red, green, blue] = lamp.colour;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a lamp reaches some metres"
    )]
    let radius = (lamp.radius.max(0.0) * UNITS) as u32;
    let flags = u32::from(lamp.flickers) << 3;
    let data = [
        (-1_i32).to_le_bytes(),
        radius.to_le_bytes(),
        [red, green, blue, 0],
        flags.to_le_bytes(),
        // How it falls off, how wide a spot is, its price and its weight.
        1.0_f32.to_le_bytes(),
        90.0_f32.to_le_bytes(),
        [0; 4],
        [0; 4],
    ];
    record
        .sub(b"DATA", &data.concat())
        .sub(b"FNAM", &1.0_f32.to_le_bytes())
}

/// The place and the turn of a reference.
fn placed(at: [f32; 3], turn: [f32; 3]) -> Vec<u8> {
    let numbers = [to_plugin(at), angles(turn)].concat();
    numbers.into_iter().flat_map(f32::to_le_bytes).collect()
}

fn reference(
    id: u32,
    base: u32,
    piece: &Piece,
    put: &Put,
    town: &Town,
    pieces: &BTreeMap<&Name, &Made>,
) -> RecordSpec {
    let mut record = RecordSpec::new(b"REFR", id).sub(b"NAME", &base.to_le_bytes());
    if let Some(Placed(to)) = put.leads_to {
        let door = &town.puts()[to as usize];
        let (_, there) = pieces[&door.piece];
        let arrives = in_front(door, there);
        let place = placed(arrives.at, [0.0, arrives.yaw, 0.0]);
        let there = (FIRST_PUT + to).to_le_bytes();
        record = record.sub(b"XTEL", &[&there[..], &place, &[0; 4]].concat());
        record.flags |= PERSISTENT;
    }
    if !piece.far.is_empty() {
        record.flags |= FROM_AFAR;
    }
    if (put.scale - 1.0).abs() > 1e-6 {
        record = record.sub(b"XSCL", &put.scale.to_le_bytes());
    }
    record.sub(b"DATA", &placed(put.at, put.turn))
}

/// Where somebody stands who has come through a door: a metre before its front, with the door behind.
fn in_front(door: &Put, piece: &Piece) -> Frame {
    let [low, high] = bounds(piece);
    let middle = f32::midpoint(low[0], high[0]) * door.scale;
    let [x, _, z] = turned([middle, 0.0, -1.0], door.turn[1]);
    let [at_x, at_y, at_z] = door.at;
    Frame::at(at_x + x, at_y, at_z + z).yaw(door.turn[1])
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use super::*;
    use crate::kit::{Material, Part, State, Surface};

    fn piece(kind: Kind) -> Piece {
        let mut part = Part::new(Surface::new(Material::PoleWood, State::Kept));
        part.block([0.4, 1.0, 0.02], [0.4, 1.0, 0.02], 0.0);
        Piece {
            kind,
            near: vec![part],
            ..Piece::new(Name::new("houses", "door_leaf", State::Worn))
        }
    }

    #[test]
    fn a_dead_lamp_gives_no_light() {
        let lamp = Lamp {
            colour: [255, 200, 120],
            radius: 6.0,
            flickers: true,
            burns: true,
        };
        let burning = object(5, &piece(Kind::Lamp(lamp))).unwrap();
        assert_eq!(burning.sig, *b"LIGH");
        let data = burning.subs.iter().find(|sub| sub.sig == *b"DATA").unwrap();
        assert_eq!(data.data[4..8], 420_u32.to_le_bytes());
        assert_eq!(data.data[12], 8);
        let dead = Lamp {
            burns: false,
            ..lamp
        };
        let dead = object(5, &piece(Kind::Lamp(dead))).unwrap();
        assert_eq!(dead.sig, *b"STAT");
        assert!(object(5, &piece(Kind::Hair)).is_none());
    }

    #[test]
    fn a_piece_says_how_large_it_is() {
        let record = object(5, &piece(Kind::Static)).unwrap();
        let bounds = record.subs.iter().find(|sub| sub.sig == *b"OBND").unwrap();
        let numbers = bounds.data.chunks(2);
        let numbers = numbers.map(|two| i16::from_le_bytes([two[0], two[1]]));
        assert_eq!(numbers.collect::<Vec<_>>(), [0, -3, 0, 56, 0, 140]);
        assert_eq!(record.subs[0].data, b"TownHousesDoorLeafWorn\0");
        assert_eq!(record.subs[2].data, b"town\\houses\\door_leaf_worn.nif\0");
    }

    #[test]
    fn one_arrives_before_a_door_with_the_back_to_it() {
        let door = Put {
            piece: Name::new("houses", "door_leaf", State::Worn),
            at: [10.0, 0.5, -3.0],
            // It looks to the west.
            turn: [0.0, FRAC_PI_2, 0.0],
            scale: 1.0,
            space: Space::Open,
            leads_to: None,
        };
        let arrives = in_front(&door, &piece(Kind::Door));
        for (found, expected) in arrives.at.into_iter().zip([9.0, 0.5, -3.4]) {
            assert!((found - expected).abs() < 1e-5, "{:?}", arrives.at);
        }
        assert_eq!(arrives.yaw, FRAC_PI_2);
    }

    #[test]
    fn a_room_has_a_name_for_the_editor() {
        assert_eq!(room_id("house-5"), "TownRoomHouse5");
    }
}
