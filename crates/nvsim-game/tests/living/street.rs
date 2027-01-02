// SPDX-License-Identifier: GPL-3.0-only

//! The street: one cell of flat land, the things that stand in it, and rooms behind its doors.

use std::io;

use nvdata_land::write::{Heights, encode_vhgt};
use nvdata_nif::figure::{Figure, Node};
use nvdata_nif::model::Transform;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::commands::{join, steer};
use nvsim_actors::{ActorCommand, CharacterId, Walk};
use nvsim_core::{CommandSource, PeerId};
use nvsim_testkit::records::healthy;
use nvsim_testkit::village::functions;
use nvsim_testkit::{Plugins, UPRIGHT, limbs};
use nvsim_world::Space;
use nvsim_world::stores::spaces::{SPACES, space_of};

use crate::made::cells::{Cell, WORLD, plugins};
use crate::made::teleport;
use crate::place::models::{Corners, STATIC, blocks, drawn, file, unknown};
use crate::place::{Played, of};

/// The cell of the street, on the grid of the worldspace.
pub const STREET: u32 = 0x10;
/// The room behind the first door.
pub const HOUSE: u32 = 0x11;
/// The object of everybody who plays.
pub const VISITOR: u32 = 0x50;
/// The object of every door. It is 80 units wide and 6 thick.
pub const DOOR: u32 = 0x51;
/// The object of every key.
pub const KEY: u32 = 0x52;
/// A wall of 400 units from the west to the east, 10 thick, with an open doorway of 80 in its middle.
pub const GATE: u32 = 0x53;
/// A fence of 200 units from the west to the east, 10 thick.
pub const FENCE: u32 = 0x54;
/// The floor of a room: 2,000 units to each side, and its top is where it stands.
pub const FLOOR: u32 = 0x55;
/// A beam of light as large as the fence. Its file has no body.
pub const LIGHT: u32 = 0x56;
/// Drawn like the fence. Nobody can read its body.
pub const ODD: u32 = 0x57;

/// The size of the fence.
const RAIL: Corners = ([-100.0, -5.0, 0.0], [100.0, 5.0, 100.0]);

/// The files of the models by their paths in the game.
pub fn model(path: &str) -> io::Result<Vec<u8>> {
    let solid = |boxes: &[Corners], look| file(&blocks(boxes, STATIC), Some(&drawn(look)));
    let one = |size| solid(&[size], size);
    let bytes = match path {
        "meshes\\gate.nif" => {
            let west = ([-200.0, -5.0, 0.0], [-40.0, 5.0, 200.0]);
            let east = ([40.0, -5.0, 0.0], [200.0, 5.0, 200.0]);
            let above = ([-40.0, -5.0, 150.0], [40.0, 5.0, 200.0]);
            solid(&[west, east, above], (west.0, east.1))
        }
        "meshes\\fence.nif" => one(RAIL),
        "meshes\\wide.nif" => one(([-128.0, -3.0, 0.0], [128.0, 3.0, 130.0])),
        "meshes\\floor.nif" => one(([-2000.0, -2000.0, -20.0], [2000.0, 2000.0, 0.0])),
        "meshes\\door.nif" => one(([-40.0, -3.0, 0.0], [40.0, 3.0, 130.0])),
        "meshes\\characters\\_male\\skeleton.nif" => {
            limbs(&UPRIGHT).to_file().unwrap().write().unwrap()
        }
        "meshes\\bare.nif" => bare(),
        "meshes\\rooted.nif" => {
            let mut rooted = limbs(&UPRIGHT);
            rooted.bones.iter_mut().for_each(|body| body.mass = 0.0);
            rooted.to_file().unwrap().write().unwrap()
        }
        "meshes\\light.nif" => drawn(RAIL).to_file().unwrap().write().unwrap(),
        "meshes\\odd.nif" => unknown(&blocks(&[RAIL], STATIC), Some(&drawn(RAIL))),
        _ => return Err(io::ErrorKind::NotFound.into()),
    };
    Ok(bytes)
}

/// A skeleton of three bones without any body.
fn bare() -> Vec<u8> {
    let bone = |(name, up): (&str, f32)| Node {
        name: name.to_owned(),
        parent: None,
        transform: Transform {
            translation: [0.0, 0.0, up],
            ..Transform::default()
        },
        hidden: false,
    };
    let bones = [("Made Foot", 0.0), ("Made Hip", 60.0), ("Made Head", 115.0)];
    let figure = Figure {
        nodes: bones.map(bone).to_vec(),
        ..Figure::default()
    };
    figure.to_file().unwrap().write().unwrap()
}

fn objects() -> Vec<RecordSpec> {
    let fixed = |local, path: &str| {
        let path = format!("{path}\0");
        RecordSpec::new(b"STAT", local).sub(b"MODL", path.as_bytes())
    };
    let mut door = fixed(DOOR, "Door.nif");
    door.sig = *b"DOOR";
    vec![
        healthy(RecordSpec::new(b"NPC_", VISITOR), 100),
        door,
        RecordSpec::new(b"KEYM", KEY),
        fixed(GATE, "gate.nif"),
        fixed(FENCE, "fence.nif"),
        fixed(FLOOR, "floor.nif"),
        fixed(LIGHT, "light.nif"),
        fixed(ODD, "odd.nif"),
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
    let mut game = Played::start(&plugins, functions());
    game.game = game.game.with_models(model);
    game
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

/// Lets a player come into a room.
pub fn comes_inside(player: u16, room: u32, at: [f32; 3]) -> ActorCommand {
    comes_to(player, Space::Inside(of(room)), at)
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

/// Where a reference is: the cell or the worldspace, and the place there.
pub fn space(game: &Played, reference: u32) -> Option<Space> {
    let stores = game.stores();
    space_of(stores.forms(), stores.get(SPACES), of(reference))
}

/// A player wants to walk to where this look points, for so many ticks.
pub fn walks(game: &mut Played, source: &CommandSource, around: u16, ticks: u32) {
    for tick in 0..ticks {
        // A wish holds for half a second.
        if tick.is_multiple_of(20) {
            let command = steer::Command {
                walk: Walk {
                    direction: 0,
                    share: 255,
                },
                around,
                up: 0,
                jump: false,
            };
            game.send(source.clone(), ActorCommand::from(command));
        }
        game.ticks(1);
    }
}
