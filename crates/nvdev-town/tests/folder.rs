// SPDX-License-Identifier: GPL-3.0-only

//! Every file of the town is read back by the readers that the engine has, with nothing left out.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Cursor;
use std::path::Path;

use nvbase_digest::Sha256;
use nvdata_bsa::lod_reader::Archive;
use nvdata_dds::Texture;
use nvdata_esm::container::Node;
use nvdata_esm::plugin::Plugin;
use nvdata_nif::model::{Model, Why};
use nvdata_nif::solid::SolidModel;
use nvdata_records::decode::{DecodedRecord, SubStatus, decode_record};
use nvdata_records::value::Value as Field;
use nvdata_testkit::plugin_file::RecordSpec;
use nvdev_town::kit::{
    Budget, Does, Face, Frame, Kind, Kit, Lamp, Map, Material, Name, Part, Person, Piece, Plant,
    Solid, Space, State, Surface, Town, With,
};
use nvdev_town::write::{Options, Written, files};
use serde_json::Value;

/// A kit with a piece of every kind that has a record, a room behind a door, and somebody.
struct Trial;

fn piece(name: &str, kind: Kind, material: Material) -> Piece {
    let mut part = Part::new(Surface::new(material, State::Worn));
    part.block([0.5, 1.0, 0.1], [0.5, 1.0, 0.1], 0.01);
    let mut far = Part::new(Surface::new(material, State::Worn));
    far.block([0.5, 1.0, 0.1], [0.5, 1.0, 0.1], 0.0);
    let corners = vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let block = Solid::Box {
        centre: [0.5, 1.0, 0.1],
        half: [0.5, 1.0, 0.1],
        yaw: 0.0,
    };
    Piece {
        kind,
        near: vec![part],
        far: vec![far],
        solid: vec![block, Solid::Hull(corners)],
        ..Piece::new(Name::new("trial", name, State::Worn))
    }
}

fn pieces() -> Vec<Piece> {
    let lamp = Lamp {
        colour: [255, 210, 150],
        radius: 7.0,
        flickers: true,
        burns: true,
    };
    let plant = Plant {
        sown: false,
        gives: 0.1,
        on_gravel: false,
    };
    [
        ("wall", Kind::Static, Material::PaintedBoards),
        ("door", Kind::Door, Material::BareBoards),
        ("lamp", Kind::Lamp(lamp), Material::Galvanised),
        ("chest", Kind::Holds, Material::Rust),
        ("chair", Kind::Seat, Material::Leather),
        ("cup", Kind::Taken, Material::Glass),
        ("ball", Kind::Pushed, Material::Rubber),
        ("tree", Kind::Plant(plant), Material::PoleWood),
        ("hair", Kind::Hair, Material::Wool),
    ]
    .map(|(name, kind, material)| piece(name, kind, material))
    .to_vec()
}

impl Kit for Trial {
    fn name(&self) -> &'static str {
        "trial"
    }

    fn ids(&self) -> u32 {
        0x7e_0000
    }

    fn pieces(&self, _with: &With) -> Vec<Piece> {
        pieces()
    }

    fn place(&self, _map: &Map, town: &mut Town) {
        let all = pieces();
        for (piece, x) in all.iter().zip(0_u8..8) {
            let at = Frame::at(f32::from(x) * 3.0, 0.0, -60.0).yaw(0.3 * f32::from(x));
            town.put(&piece.name, at, Space::Open);
        }
        let door = &all[1].name;
        let outside = town.put(door, Frame::at(60.0, 0.0, -60.0), Space::Open);
        let room = town.room("house-5");
        let inside = town.put(door, Frame::at(1.0, 0.0, 4.0), room);
        town.leads(outside, inside);
        town.put_free(&all[0].name, [3.0, 1.0, 4.0], [0.2, 0.4, 0.1], 0.5, room);
        let somebody = Person {
            name: "Ada Trial",
            race: "none",
            female: true,
            age: 40.0,
            weight: 0.5,
            face: Face::default(),
            hair: "hair",
            hair_colour: [90, 70, 50],
            eyes: "eyes",
            wears: Vec::new(),
            does: Does::Stands,
        };
        // Another one has a record that the kit wrote.
        let other = Person {
            name: "Ben Trial",
            ..somebody.clone()
        };
        let record = RecordSpec::new(b"NPC_", OF_BEN).sub(b"EDID", b"TownBenTrial\0");
        town.record(record);
        town.person(somebody, Frame::at(20.0, 0.0, -50.0), Space::Open);
        let diner = town.in_room("diner");
        town.person(other, Frame::at(1.0, 0.0, 1.0), diner);
    }

    fn budget(&self) -> Budget {
        Budget {
            triangles: 1000,
            drawn: 20,
            texture_mib: 10,
        }
    }

    fn files(&self) -> Vec<(String, Vec<u8>)> {
        vec![(r"meshes\town\trial\walks.kf".to_owned(), vec![1, 2, 3])]
    }
}

/// The record of somebody that the kit wrote itself.
const OF_BEN: u32 = 0x7e_8000;

const SMALL: Options = Options {
    seed: 1,
    pixels: 16,
};

fn file<'a>(written: &'a Written, name: &str) -> &'a [u8] {
    let mut all = written.files.iter();
    &all.find(|(other, _)| *other == name)
        .expect("it is written")
        .1
}

/// Every record of a plugin by its number.
fn records(plugin: &[u8]) -> BTreeMap<u32, DecodedRecord> {
    fn walk(nodes: &[Node<'_>], all: &mut BTreeMap<u32, DecodedRecord>) {
        for node in nodes {
            match node {
                Node::Record(record) => {
                    let read = decode_record(nvsim_testkit::schema(), record, None);
                    assert_eq!(read.unreadable, None);
                    let id = record.header.form_id.as_u32();
                    assert!(all.insert(id, read).is_none(), "two records are {id:#x}");
                }
                Node::Group(group) => walk(&group.children, all),
            }
        }
    }
    let plugin = Plugin::parse(plugin).unwrap();
    let mut all = BTreeMap::new();
    walk(plugin.nodes(), &mut all);
    all
}

/// The files of an archive by their paths.
fn archived(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut reader = Cursor::new(bytes);
    let archive = Archive::open(&mut reader).unwrap();
    let all = archive.entries().iter().map(|entry| {
        let bytes = archive.extract(&mut reader, entry, 1 << 28).unwrap();
        (entry.path().to_owned(), bytes)
    });
    all.collect()
}

/// Whether a path is that of such a file.
fn is(path: &str, kind: &str) -> bool {
    let end = path.rsplit_once('.').map(|(_, end)| end);
    end == Some(kind)
}

/// Reads everything of a town back.
fn reads_back(written: &Written) {
    let records = records(file(written, "Town.esm"));
    // The header of a plugin is not one of the records.
    for (id, record) in records.iter().filter(|(id, _)| **id != 0) {
        for sub in &record.subs {
            let sig = [record.sig, sub.sig].map(|sig| String::from_utf8_lossy(&sig).into_owned());
            assert_eq!(
                sub.status,
                SubStatus::Ok,
                "{id:#x} {sig:?}: {:?}",
                sub.value
            );
        }
    }
    let files = archived(file(written, "Town.bsa"));
    let mut asked = BTreeSet::new();
    for (path, bytes) in &files {
        if is(path, "nif") {
            let model = Model::read(bytes).unwrap();
            let other = |why| matches!(why, Why::Physics | Why::Skin);
            let left = model.left_out.iter().filter(|out| !other(out.why));
            assert_eq!(left.count(), 0, "{path}: {:?}", model.left_out);
            assert_eq!(SolidModel::read(bytes).unwrap().left_out, [], "{path}");
            let pictures = model.parts.iter().flat_map(|part| &part.textures);
            asked.extend(pictures.map(|path| path.to_ascii_lowercase()));
        } else if is(path, "dds") {
            Texture::read(bytes).unwrap_or_else(|error| panic!("{path}: {error}"));
        }
    }
    for path in asked {
        assert!(files.contains_key(&path), "nobody makes {path}");
    }

    let views: Value = serde_json::from_slice(file(written, "views.json")).unwrap();
    let begins = &views["begins"];
    let mut numbers = vec![&begins["person"], &begins["space"]["world"]];
    numbers.extend(views["weathers"].as_object().unwrap().values());
    for view in views["views"].as_array().unwrap() {
        numbers.extend(view["space"].as_object().unwrap().values());
        let weather = view["weather"].as_str().unwrap();
        assert!(views["weathers"].get(weather).is_some(), "{weather}");
    }
    for number in numbers {
        let number = u32::try_from(number.as_u64().unwrap()).unwrap();
        assert!(records.contains_key(&number), "no record is {number:#x}");
    }
}

#[test]
fn a_town_with_a_piece_of_every_kind_is_read_back() {
    let written = files(&[&Trial], SMALL).unwrap();
    reads_back(&written);
    assert_eq!([written.pieces, written.puts], [9, 11]);
    // The views of the diner and of the hotel wait for the kits that make them, and not only put somebody there.
    assert_eq!(written.missing, ["people", "hotel-lobby"]);
    let records = records(file(&written, "Town.esm"));
    let count = |sig: &[u8; 4]| records.values().filter(|one| one.sig == *sig).count();
    let objects = [
        b"STAT", b"DOOR", b"LIGH", b"CONT", b"FURN", b"MISC", b"MSTT",
    ];
    assert_eq!(objects.map(count), [2, 1, 1, 1, 1, 1, 1]);
    assert_eq!([b"REFR", b"ACHR", b"NPC_"].map(count), [11, 2, 3]);
    let is_ben = |record: &&DecodedRecord| {
        let mut values = record.subs.iter().map(|sub| &sub.value);
        values.any(|value| matches!(value, Some(Field::FormId(id)) if id.as_u32() == OF_BEN))
    };
    assert_eq!(records.values().filter(is_ben).count(), 1);
    // A stand-in, two rooms and the squares of the grid with their land.
    assert_eq!([b"CELL", b"LAND", b"WTHR"].map(count), [199, 196, 5]);
}

/// The digest finds a system that calculates otherwise. The pictures are not in it, because the materials get better on their
/// own.
#[test]
fn the_same_seed_gives_the_same_bytes_on_every_system() {
    let [first, second] = [(); 2].map(|()| files(&[&Trial], SMALL).unwrap());
    assert_eq!(first, second);
    let mut all = file(&first, "Town.esm").to_vec();
    all.extend(file(&first, "views.json"));
    for (path, bytes) in archived(file(&first, "Town.bsa")) {
        if is(&path, "nif") {
            all.extend(bytes);
        }
    }
    assert_eq!(
        Sha256::of(&all).to_string(),
        "df220f6eb4122290a04faf8c5f9ded6c169712de3e78490205371aaf85f1d140"
    );
}

/// Writes the town of one kit, or of one part of a kit that is divided for its tests, and reads every file back. The
/// build writes a test for every kit it finds, so a kit that comes in later is read back by itself; a kit that is
/// divided but does not answer [`Kit::part`] fails its test.
fn read_back_kit(name: &str, number: usize, parts: usize) {
    let all = nvdev_town::kits::all();
    let (_, kit) = all
        .iter()
        .find(|(folder, _)| *folder == name)
        .expect("the build found the kit");
    assert_eq!(kit.name(), name, "a kit is called like its folder");
    let one = (parts > 1).then(|| {
        kit.part(number, parts)
            .expect("the kit is divided into parts")
    });
    let kits: Vec<&dyn Kit> = match &one {
        Some(one) => vec![&**one],
        None => vec![*kit],
    };
    reads_back(&files(&kits, SMALL).unwrap());
}

/// These functions have other last bits on another system, and the town would have other bytes there.
/// `kit::sine_and_cosine` is the way.
#[test]
fn no_code_of_the_town_asks_the_system_for_a_sine() {
    let refused = [
        ".sin()",
        ".cos()",
        ".tan()",
        ".sin_cos()",
        ".asin()",
        ".acos()",
        ".atan()",
        ".atan2(",
        ".powf(",
        ".exp()",
        ".ln()",
        ".log2()",
        ".log10()",
        ".hypot(",
        ".cbrt()",
    ];
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ending| ending == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                // A test may compare with the function of the system.
                let code = text.split("#[cfg(test)]").next().unwrap_or("");
                let used = refused.iter().filter(|name| code.contains(**name));
                found.extend(used.map(|name| format!("{}: {name}", path.display())));
            }
        }
    }
    assert_eq!(found, Vec::<String>::new());
}

// The tests of the kits, which the build writes: one for each kit, and one for each part of a divided kit.
include!(concat!(env!("OUT_DIR"), "/read_back_kits.rs"));
