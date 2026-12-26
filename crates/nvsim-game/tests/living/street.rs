// SPDX-License-Identifier: GPL-3.0-only

//! The street: one cell of flat land, the things that stand in it, and rooms behind its doors.

use nvdata_land::write::{Heights, encode_vhgt};
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::commands::join;
use nvsim_actors::{ActorCommand, CharacterId};
use nvsim_core::PeerId;
use nvsim_testkit::Plugins;
use nvsim_testkit::records::healthy;
use nvsim_testkit::village::functions;
use nvsim_world::Space;

use crate::made::cells::{Cell, WORLD, plugins};
use crate::made::teleport;
use crate::place::{Played, of};

/// The cell of the street, on the grid of the worldspace.
pub const STREET: u32 = 0x10;
/// The room behind the first door.
pub const HOUSE: u32 = 0x11;
/// The object of everybody who plays.
pub const VISITOR: u32 = 0x50;
/// The object of every door.
pub const DOOR: u32 = 0x51;
/// The object of every key.
pub const KEY: u32 = 0x52;
fn objects() -> Vec<RecordSpec> {
    vec![
        healthy(RecordSpec::new(b"NPC_", VISITOR), 100),
        RecordSpec::new(b"DOOR", DOOR),
        RecordSpec::new(b"KEYM", KEY),
    ]
}

/// A reference that stands upright and is turned by so many radians.
pub fn stands(local: u32, base: u32, at: [f32; 3], turn: f32) -> RecordSpec {
    let [x, y, z] = at;
    let place = [x, y, z, 0.0, 0.0, turn].map(f32::to_le_bytes);
    RecordSpec::new(b"REFR", local)
        .sub(b"NAME", &base.to_le_bytes())
        .sub(b"DATA", &place.concat())
}

/// A door that leads to another one, where somebody arrives at `to` and is turned by so many radians.
pub fn door(local: u32, at: [f32; 3], other: u32, to: [f32; 3], turn: f32) -> RecordSpec {
    teleport(stands(local, DOOR, at, 0.0), other, to, turn)
}

/// The same with a lock that this key opens.
pub fn locked(door: RecordSpec, key: u32) -> RecordSpec {
    door.sub(
        b"XLOC",
        &[[25, 0, 0, 0], key.to_le_bytes(), [0; 4]].concat(),
    )
}

/// A game with these things in the street and in the rooms.
pub fn street(outside: Vec<RecordSpec>, rooms: Vec<Cell>, others: &[RecordSpec]) -> Played {
    let plugins = plugins_with(outside, rooms, others);
    Played::start(&plugins, functions())
}

/// The plugin of that game.
pub fn plugins_with(outside: Vec<RecordSpec>, rooms: Vec<Cell>, others: &[RecordSpec]) -> Plugins {
    let flat = Heights::from_fn(|_, _| 0.0);
    let land = RecordSpec::new(b"LAND", STREET + 0x100).sub(b"VHGT", &encode_vhgt(&flat));
    let outside = [vec![land], outside].concat();
    let cells = [vec![(STREET, Some([0, 0]), outside)], rooms].concat();
    plugins(cells, &[&objects(), others].concat())
}

/// Lets a player come into the street.
pub fn comes(player: u16, at: [f32; 3]) -> ActorCommand {
    comes_to(player, outside(), at)
}

/// The space of the street.
pub fn outside() -> Space {
    Space::World(of(WORLD))
}

fn comes_to(player: u16, space: Space, at: [f32; 3]) -> ActorCommand {
    let command = join::Command {
        player: PeerId(player),
        character: CharacterId(player.into()),
        base: of(VISITOR),
        space,
        at,
        around: 0,
    };
    command.into()
}
