// SPDX-License-Identifier: GPL-3.0-only

//! A corner of the village whose things are turned and have a size of their own, as a plugin that adds them to the hills of
//! the made-up world.
//!
//! One crate is turned about all three axes at once. How it leans depends on the order in which the angles are applied, which
//! is a `[hypothesis]`: claim C10 of `specs/records/placed-reference.md`. When somebody has measured it, `Turn::axes` of
//! `nvsim-world` changes together with `turn_to_bevy` of `nvengine-world`, and this crate leans the other way.

use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::{Hills, Place};
use nvsim_testkit::{CellSpec, object, worldspace};
use nvsim_world::Space;

use crate::world::thing;

/// The slot of the plugin behind its one master, as the top byte of its ids.
const OWN: u32 = 1 << 24;

/// The models of the corner. The village and the hills have their files.
const MODELS: [&str; 5] = ["wide", "fence", "rock", "crate", "pole"];

/// What stands there: the model, metres to the east, up and to the south, degrees about each axis of a file, and how many
/// times as large as its model it is.
const THINGS: [(&str, [f32; 3], [f32; 3], f32); 14] = [
    // A house that stands across.
    ("wide", [-21.0, 0.0, -7.0], [0.0, 0.0, 45.0], 1.0),
    // A fence around the corner of its yard, and on along the way.
    ("fence", [-24.0, 0.5, 6.0], [0.0; 3], 1.0),
    ("fence", [-16.0, 0.5, 6.0], [0.0; 3], 1.0),
    ("fence", [-12.0, 0.5, 2.0], [0.0, 0.0, 90.0], 1.0),
    ("fence", [-9.2, 0.5, -4.8], [0.0, 0.0, -45.0], 1.0),
    // One stone, four times: from half a metre to eleven.
    ("rock", [-26.5, 0.0, 1.5], [0.0, 0.0, 70.0], 3.0),
    ("rock", [-13.6, 0.0, 4.2], [0.0, 0.0, 200.0], 0.35),
    ("rock", [-10.4, 0.0, 6.4], [0.0, 0.0, 130.0], 0.25),
    ("rock", [-9.4, 0.0, 7.4], [0.0, 0.0, 10.0], 0.15),
    // A large crate with a small one on it, and one that leans about all three axes.
    ("crate", [-15.8, 0.0, 1.0], [0.0, 0.0, 20.0], 1.5),
    ("crate", [-15.7, 1.8, 1.0], [0.0, 0.0, 65.0], 0.6),
    ("crate", [-13.6, 0.25, 1.6], [24.0, -18.0, 40.0], 1.0),
    // A pole that has fallen, away from its foot to the north-west.
    ("pole", [-8.6, 0.15, 4.0], [90.0, 35.0, 0.0], 1.0),
    ("pole", [-28.0, 0.0, 7.0], [0.0, 4.0, 90.0], 1.1),
];

/// The plugin, which goes after the one of the world.
pub fn corner() -> PluginFile {
    let Space::World(hills) = Hills.space() else {
        unreachable!("the hills are a worldspace");
    };
    // The master is the first plugin, so its ids are the same here.
    let hills = hills.local().get();
    let objects = (OWN + 1..).zip(MODELS).map(|(number, model)| {
        object(number).sub(b"MODL", format!("made\\{model}.nif\0").as_bytes())
    });
    let things = (OWN + 0x100..).zip(THINGS);
    let things = things.map(|(number, (model, place, degrees, size))| {
        let base = (OWN + 1..).zip(MODELS).find(|(_, name)| *name == model);
        let base = base.expect("its model is in the list").0;
        thing(number, base, place.into(), degrees, size)
    });
    let mut stand_in = CellSpec::new(RecordSpec::new(b"CELL", hills + 1), Vec::new());
    stand_in.persistent = things.collect();
    PluginFile::new()
        .master(MadeUpWorld::PLUGIN)
        .group(objects.fold(GroupSpec::top(b"STAT"), GroupSpec::record))
        .group(worldspace(
            RecordSpec::new(b"WRLD", hills),
            stand_in,
            Vec::new(),
        ))
}
