// SPDX-License-Identifier: GPL-3.0-only

//! Writes a folder with made-up plugins and Mods, for the examples of docs/features/python-library.md and for the tests:
//!
//! ```text
//! cargo run --manifest-path python/Cargo.toml --example made-up-mods -- made-up
//! ```
//!
//! - `Data` holds a master and two plugins that change it, `loadorder.txt` their order.
//! - `mods` holds the same two plugins as Mods, with a file that both have.
//! - `odd` holds plugins that are damaged or strange, each in one way.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use nvdata_testkit::modfolder::ModFolder;
use nvdata_testkit::plugin_file::{Body, GroupSpec, PluginFile, RecordSpec};

const DELETED: u32 = 0x20;
const QUEST_ITEM: u32 = 1 << 10;

fn main() {
    let root = std::env::args_os().nth(1).map(PathBuf::from);
    let root = root.expect("usage: made-up-mods <folder>");
    let world = world().build();
    let lighter = lighter().build();
    let stronger = stronger().build();

    let data = ModFolder::new(root.join("Data"))
        .file("StrongerRifle.esp", &stronger)
        .file("LighterRifle.esp", &lighter)
        .file("MadeUpWorld.esm", &world)
        .write();
    // The times say another order than the names do, and the master is the youngest file.
    for (at, name) in ["LighterRifle.esp", "StrongerRifle.esp", "MadeUpWorld.esm"]
        .iter()
        .enumerate()
    {
        set_time(&data.join(name), at);
    }
    let _ = ModFolder::new(root.join("mods").join("Lighter Rifle"))
        .file("LighterRifle.esp", &lighter)
        .file("textures/made-up/rifle.dds", b"made up")
        .file("textures/made-up/strap.dds", b"made up")
        .write();
    let _ = ModFolder::new(root.join("mods").join("Stronger Rifle"))
        .file("StrongerRifle.esp", &stronger)
        .file("Textures/Made-Up/Rifle.dds", b"made up as well")
        .write();
    let mut odd = ModFolder::new(root.join("odd"));
    for (name, bytes) in strange(&world) {
        odd = odd.file(name, &bytes);
    }
    let _ = odd.write();
    let order = "# made up\nmadeupworld.esm\nLighterRifle.esp\nStrongerRifle.esp\n";
    let _ = ModFolder::new(&root)
        .file("loadorder.txt", order.as_bytes())
        .write();
}

/// The files of one folder a minute apart.
fn set_time(path: &Path, minutes: usize) {
    let minutes = u64::try_from(minutes).expect("a small number");
    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000 + 60 * minutes);
    let file = File::options().write(true).open(path);
    file.and_then(|file| file.set_modified(time))
        .expect("the time of a file can be set");
}

fn text(text: &str) -> Vec<u8> {
    [text.as_bytes(), b"\0"].concat()
}

fn weapon(id: u32, editor_id: &str, name: &str, weight: f32, damage: i16) -> RecordSpec {
    let mut data = Vec::new();
    data.extend(250_i32.to_le_bytes());
    data.extend(400_i32.to_le_bytes());
    data.extend(weight.to_le_bytes());
    data.extend(damage.to_le_bytes());
    data.push(5);
    RecordSpec::new(b"WEAP", id)
        .sub(b"EDID", &text(editor_id))
        .sub(b"FULL", &text(name))
        .sub(b"DATA", &data)
}

fn world() -> PluginFile {
    let mut pistol = weapon(0x802, "MadeUpPistol", "Made-Up Pistol", 1.1, 12);
    pistol.flags = QUEST_ITEM;
    let number = RecordSpec::new(b"GLOB", 0x803)
        .sub(b"EDID", &text("MadeUpNumber"))
        .sub(b"FNAM", b"f")
        .sub(b"FLTV", &0.1_f32.to_le_bytes());
    let list = RecordSpec::new(b"FLST", 0x804)
        .sub(b"EDID", &text("MadeUpWeapons"))
        .sub(b"LNAM", &0x801_u32.to_le_bytes())
        .sub(b"LNAM", &0x802_u32.to_le_bytes());
    PluginFile::new()
        .master_flag(true)
        .group(
            GroupSpec::top(b"WEAP")
                .record(weapon(0x801, "MadeUpRifle", "Made-Up Rifle", 7.5, 24))
                .record(pistol),
        )
        .group(GroupSpec::top(b"GLOB").record(number))
        .group(GroupSpec::top(b"FLST").record(list))
}

fn lighter() -> PluginFile {
    PluginFile::new()
        .master("MadeUpWorld.esm")
        .group(GroupSpec::top(b"WEAP").record(weapon(
            0x801,
            "MadeUpRifle",
            "Made-Up Rifle",
            5.0,
            24,
        )))
}

/// Changes two records of the master, deletes one and adds one of its own.
fn stronger() -> PluginFile {
    let mut gone = RecordSpec::new(b"GLOB", 0x803);
    gone.flags = DELETED;
    PluginFile::new()
        .master("MadeUpWorld.esm")
        .group(
            GroupSpec::top(b"WEAP")
                .record(weapon(0x801, "MadeUpRifle", "Made-Up Rifle", 7.5, 30))
                .record(weapon(0x0100_0801, "MadeUpKnife", "Made-Up Knife", 0.5, 9)),
        )
        .group(GroupSpec::top(b"GLOB").record(gone))
}

/// Plugins that are damaged or strange.
fn strange(world: &[u8]) -> Vec<(&'static str, Vec<u8>)> {
    let alone = |record: RecordSpec| {
        let label = record.sig;
        PluginFile::new()
            .master("Away.esm")
            .group(GroupSpec::top(&label).record(record))
    };
    // What each part of the critical data becomes: numbers, bytes, a list of flags and an id that names nothing.
    let mut critical = vec![12, 0, 0, 0];
    critical.extend(1.5_f32.to_le_bytes());
    critical.extend([1, 0, 0, 0]);
    critical.extend(0_u32.to_le_bytes());
    let fields = RecordSpec::new(b"WEAP", 0x0100_0801)
        .sub(b"EDID", &text("MadeUpFields"))
        .sub(b"CRDT", &critical)
        // An id of the master that is away, and one that counts to a master the plugin does not have.
        .sub(b"NAM0", &0x0000_0ABC_u32.to_le_bytes())
        .sub(b"INAM", &0x0500_0001_u32.to_le_bytes())
        // Longer than its layout, shorter than it, and one without any.
        .sub(b"EAMT", &[1, 0, 9])
        .sub(b"VNAM", &[1])
        .sub(b"QQQQ", b"??");
    let flags = RecordSpec::new(b"MESG", 0x0100_0802).sub(b"DNAM", &0x0001_0003_u32.to_le_bytes());
    let mut packed = fields.clone().body(Body::Zlib);
    packed.form_id = 0x0100_0803;

    let packed = alone(packed).build();
    let mut unpackable = packed.clone();
    // The stream of the record is the end of the file.
    let end = unpackable.len();
    unpackable[end - 40..].fill(0xFF);

    let damage = weapon(0x801, "MadeUpRifle", "Made-Up Rifle", 1.0, 1);
    let mut no_record = world.to_vec();
    let at = no_record.windows(4).rposition(|four| four == b"FLST");
    no_record[at.expect("the last record is a list")] = b'?';
    vec![
        ("CutOff.esp", world[..world.len() - 20].to_vec()),
        ("CutHeader.esp", world[..40].to_vec()),
        ("Empty.esp", Vec::new()),
        ("NoPlugin.esp", b"This is a text and no plugin.".to_vec()),
        ("NoRecord.esp", no_record),
        ("Unpackable.esp", unpackable),
        ("Packed.esp", packed),
        (
            "Fields.esp",
            PluginFile::new()
                .master("Away.esm")
                .group(GroupSpec::top(b"WEAP").record(fields))
                .group(GroupSpec::top(b"MESG").record(flags))
                .build(),
        ),
        ("ChangesAway1.esp", alone(damage.clone()).build()),
        ("ChangesAway2.esp", alone(damage.clone()).build()),
        (
            "NoNumber.esp",
            alone(weapon(0, "MadeUpZero", "", 1.0, 1)).build(),
        ),
        ("Twice.esp", alone(damage.clone()).record(damage).build()),
    ]
}
