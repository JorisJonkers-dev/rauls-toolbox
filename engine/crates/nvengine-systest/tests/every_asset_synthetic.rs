// SPDX-License-Identifier: GPL-3.0-only

//! The start of a game and what the engine makes of every file, on made-up files.
//!
//! Joins the readers of `nvdata`, `nvsim-game` and the converters of the engine with the table of the game-data lane. What
//! no lower level could show: that the numbers are those of the files that were put in, whichever crate looks at them, and
//! that no name and no text of a file gets into anything that is written. No game file is read.

#[path = "every_asset/mod.rs"]
mod every_asset;

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use every_asset::{
    CREATURE_ROWS, FAR_ROWS, MADE_ROWS, PART_ROWS, PEOPLE_ROWS, PROBLEM_ROWS, Part, RECORD_ROWS,
    REFUSED_ROWS, START_ROWS, Seen, UNUSED_ROWS,
};
use nvdata_land::heights::SIDE;
use nvdata_land::write::{Heights, encode_btxt, encode_vhgt, encode_xclw};
use nvdata_lod::block::CELL_UNITS;
use nvdata_lod::names::{BlockId, FarFile};
use nvdata_lod::trees::{TreeBlock, write_block};
use nvdata_nif::figure::{Bone, Figure, FigurePart, Node, Skin};
use nvdata_nif::model::{Model, ModelPart, Transform};
use nvdata_nif::motion::{Channel, Motion, Movement, Sequence, Target, Track, TransformTrack};
use nvdata_nif::surface::{Shader, ShaderFlag, Surface};
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::game_data::{Findings, RootKind, Roots, Row};
use nvdata_testkit::lod_bsa::BsaBuilder;
use nvdata_testkit::menu::{Inside, Part as Element};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::{TempDir, write_file};
use nvsim_testkit::looks::{
    CreatureSpec, GarmentSpec, PersonSpec, SexSpec, creature, garment, on_the_head, person, race,
};
use nvsim_testkit::{CellSpec, cell, inner_cells, land_texture, object, placed, worldspace};

const GAME: RootKind = RootKind::Game;
/// It is in the name of every folder, file and plugin, and in every text of the files.
const SECRET: &str = "plantedword";

fn part() -> ModelPart {
    let texture = |name: &str| format!("textures\\{SECRET}\\{name}.dds");
    ModelPart {
        positions: vec![[0.0; 3], [70.0, 0.0, 0.0], [0.0, 70.0, 0.0]],
        triangles: vec![[0, 1, 2]],
        textures: vec![texture("there"), texture("bumps")],
        ..ModelPart::default()
    }
}

fn model(part: ModelPart) -> Vec<u8> {
    let model = Model {
        parts: vec![part],
        left_out: Vec::new(),
    };
    model.to_file().unwrap().write().unwrap()
}

/// A triangle that one bone moves. It lies on another thing, by its mark, and that is not drawn yet.
fn figure() -> Vec<u8> {
    let node = |parent| Node {
        name: SECRET.to_owned(),
        parent,
        ..Node::default()
    };
    let bone = Bone {
        node: 1,
        weights: vec![(0, 1.0), (1, 1.0), (2, 1.0)],
        ..Bone::default()
    };
    let usual = Shader::default();
    let shader = Shader {
        flags: usual.flags.with(ShaderFlag::DECAL),
        ..usual
    };
    let skinned = FigurePart {
        node: Some(0),
        part: ModelPart {
            textures: Vec::new(),
            surface: Some(Surface {
                shader: Some(shader),
                ..Surface::default()
            }),
            ..part()
        },
        skin: Some(Skin {
            root: Some(0),
            bones: vec![bone],
            ..Skin::default()
        }),
        ..FigurePart::default()
    };
    let figure = Figure {
        nodes: vec![node(None), node(Some(0))],
        parts: vec![skinned],
        ..Figure::default()
    };
    figure.to_file().unwrap().write().unwrap()
}

/// Two animations, of which the first moves a bone and an eye.
fn animations() -> Vec<u8> {
    let track = |movement| Track {
        target: Target {
            node: SECRET.to_owned(),
            ..Target::default()
        },
        movement: Some(movement),
        ..Track::default()
    };
    let first = Sequence {
        name: SECRET.to_owned(),
        stop: 1.0,
        tracks: vec![
            track(Movement::Transform(TransformTrack::default())),
            track(Movement::Number(Channel::default())),
        ],
        ..Sequence::default()
    };
    let motion = Motion {
        sequences: vec![first, Sequence::default()],
        left_out: Vec::new(),
    };
    motion.to_file().unwrap().write().unwrap()
}

/// A WAV file of one channel with this sound in it.
fn wav(data: &[u8]) -> Vec<u8> {
    let length = u32::try_from(data.len()).unwrap();
    let mut file = b"RIFF".to_vec();
    file.extend((length + 36).to_le_bytes());
    file.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    file.extend(22050_u32.to_le_bytes());
    file.extend(44100_u32.to_le_bytes());
    file.extend(b"\x02\0\x10\0data");
    file.extend(length.to_le_bytes());
    file.extend(data);
    file
}

fn texture() -> Vec<u8> {
    masked_file(4, 4, 1, &Layout::ARGB8888, |_, _, _| 0xFF80_8080)
}

/// A menu with everything in it that is left out, and one that has nothing but a file that is put in.
fn menus() -> [Vec<u8>; 2] {
    let nowhere = format!("{SECRET}_nowhere");
    let own = |of_trait| Element::from("copy", "me()", of_trait);
    let faulty = Element::called("menu", SECRET)
        .with("justify", Inside::Word(SECRET.into()))
        .with("visible", "&true;")
        .works("x", [own("x"), Element::step("add", 1)])
        .works("y", [Element::from("copy", &nowhere, SECRET)])
        .put(Element::include(&format!("{SECRET}\\Piece.xml")))
        .put(Element::include(&format!("{SECRET}/circle.xml")))
        .put(Element::include("damaged.xml"))
        .put(Element::include("made/prefabs/piece.xml"))
        .put(Element::include(&format!("{SECRET}/nowhere.xml")))
        .put(Element::include("../nowhere.xml"));
    let small = Element::called("menu", SECRET).put(Element::include("piece.xml"));
    [faulty.bytes(), small.bytes()]
}

/// This cell with the mark that it has water.
fn wet(mut cell: RecordSpec) -> RecordSpec {
    for data in cell.subs.iter_mut().filter(|sub| &sub.sig == b"DATA") {
        data.data[0] |= 0x02;
    }
    cell
}

/// A plugin with a cell outside that has land and water, and a room with the mark for water and no height.
fn plugin() -> Vec<u8> {
    let named =
        |id: u32, file: &str| object(id).sub(b"MODL", format!("{SECRET}\\{file}.nif\0").as_bytes());
    let things = vec![
        placed(0x11, 0x20, [0.0; 3]),
        placed(0x12, 0x20, [70.0; 3]),
        placed(0x13, 0x21, [0.0; 3]),
        placed(0x14, 0x22, [0.0; 3]),
        placed(0x15, 0x23, [0.0; 3]),
        placed(0x17, 0x24, [0.0; 3]),
        // Nobody reads what a weather looks like, and no plugin has the other object.
        placed(0x18, 0x50, [0.0; 3]),
        placed(0x19, 0x99, [0.0; 3]),
        // It does not say of what it is one.
        RecordSpec::new(b"REFR", 0x16),
    ];
    let heights = Heights::from_fn(|x, y| if x + y > SIDE { 8.0 } else { 0.0 });
    let land = RecordSpec::new(b"LAND", 0x30)
        .sub(b"VHGT", &encode_vhgt(&heights))
        .sub(b"BTXT", &encode_btxt(0x40, 0, 0));
    let stand_in = CellSpec::new(RecordSpec::new(b"CELL", 2), Vec::new());
    let outside = wet(cell(3, Some([0, 0])))
        .sub(b"XCLW", &encode_xclw(4.0))
        .sub(b"XCWT", &0x60_u32.to_le_bytes());
    let outside = CellSpec::new(outside, vec![land]);
    // The first of its numbers is one that nobody knows.
    let look = [1.0_f32.to_le_bytes().as_slice(), &[0; 192]].concat();
    let water = RecordSpec::new(b"WATR", 0x60)
        .sub(b"NNAM", format!("{SECRET}\\waves.dds\0").as_bytes())
        .sub(b"DNAM", &look);
    let [land_texture, texture_set] = land_texture(0x40, &format!("{SECRET}\\nowhere.dds"));
    let weather = |id| RecordSpec::new(b"WTHR", id).sub(b"EDID", SECRET.as_bytes());
    let file = PluginFile::new()
        .group(GroupSpec::top(b"TXST").record(texture_set))
        .group(GroupSpec::top(b"LTEX").record(land_texture))
        .group(
            GroupSpec::top(b"STAT")
                .record(named(0x20, "good"))
                .record(named(0x21, "nowhere"))
                .record(named(0x22, "damaged"))
                .record(object(0x23))
                .record(object(0x24).sub(b"MODL", format!("{SECRET}\\tree.spt\0").as_bytes())),
        )
        .group(
            GroupSpec::top(b"WTHR")
                .record(weather(0x50))
                .record(weather(0x51)),
        )
        .group(
            GroupSpec::top(b"WATR")
                .record(water)
                .record(RecordSpec::new(b"WATR", 0x61)),
        )
        .group(inner_cells(vec![CellSpec::new(wet(cell(4, None)), things)]))
        .group(worldspace(
            RecordSpec::new(b"WRLD", 1),
            stand_in,
            vec![outside],
        ));
    file.build()
}

/// A game, and an Instance with one mod.
fn install(world: &Path) -> Roots {
    let data = world.join(SECRET).join("Data");
    let of_mod = world.join("mods").join(SECRET);
    let good = model(part());
    let far = model(ModelPart {
        positions: vec![[f32::MAX; 3]; 3],
        transform: Transform {
            scale: 1000.0,
            ..Transform::default()
        },
        ..part()
    });
    let [faulty, small] = menus();
    let damaged = format!("<menu name=\"{SECRET}\"><rect name=\"{SECRET}\"></menu>");
    // The piece asks for a tile that only the whole menu has.
    let piece = Element::called("rect", SECRET)
        .works("x", [Element::from("copy", "parent()", "y")])
        .bytes();
    let circle = Element::include(&format!("{SECRET}/circle.xml")).bytes();
    let archive = BsaBuilder::new()
        .file(&format!("menus\\prefabs\\{SECRET}\\piece.xml"), &piece)
        .file(&format!("menus\\{SECRET}\\circle.xml"), &circle)
        .file("menus\\made\\piece.xml", &piece)
        .file("made\\prefabs\\piece.xml", &piece)
        .file(&format!("meshes\\{SECRET}\\good.nif"), &good)
        .file(&format!("sound\\{SECRET}\\{SECRET}.wav"), &wav(&[1; 400]))
        .build();
    write_file(&data, &format!("Menus/{SECRET}.XML"), &faulty);
    write_file(&data, "menus/made/small.xml", &small);
    write_file(&data, "menus/damaged.xml", damaged.as_bytes());
    write_file(&data, "made/menus/settings.xml", damaged.as_bytes());
    write_file(&of_mod, &format!("menus/{SECRET}.xml"), &faulty);
    write_file(&data, &format!("{SECRET}.esm"), &plugin());
    write_file(&data, &format!("{SECRET}.BSA"), &archive);
    write_file(&data, &format!("textures/{SECRET}/THERE.DDS"), &texture());
    // The archive has it too, and the engine sees one of them.
    write_file(&data, &format!("Meshes/{SECRET}/Good.nif"), &good);
    write_file(&data, &format!("Meshes/{SECRET}/tree.spt"), b"made up");
    let meshes = format!("Meshes/{SECRET}");
    write_file(
        &data,
        &format!("{meshes}/damaged.nif"),
        &good[..good.len() / 2],
    );
    write_file(&data, &format!("{meshes}/far.nif"), &far);
    write_file(&data, &format!("{meshes}/{SECRET}.nif"), &figure());
    write_file(&data, &format!("{meshes}/Skeleton{SECRET}.nif"), &figure());
    write_file(&data, &format!("{meshes}/{SECRET}.kf"), &animations());
    let text = SECRET.repeat(40);
    for name in ["text.kf", "text.dds", "text.ogg", "text.mp3", "text.txt"] {
        write_file(&data, &format!("{meshes}/{name}"), text.as_bytes());
        write_file(&of_mod, &format!("{SECRET}/{name}"), text.as_bytes());
    }
    write_file(&of_mod, &format!("{SECRET}.esp"), text.as_bytes());
    write_file(&of_mod, "meshes/good.nif", &good);
    Roots {
        game: data,
        fallout3: None,
        mods: Some(world.join("mods")),
    }
}

fn looked_at(roots: &Roots) -> Seen {
    let mut findings = Findings::new();
    let parts = Part::all(roots, &mut findings);
    assert_eq!(findings.failures(), []);
    let done = AtomicU64::new(0);
    let count = |files| {
        done.fetch_add(files, Ordering::Relaxed);
    };
    let seen = every_asset::everything(&parts, count, |_| ());
    assert_eq!(done.into_inner(), every_asset::files(&parts));
    seen
}

#[test]
fn the_numbers_are_those_of_the_files_that_were_put_in() {
    let world = TempDir::new("every-asset");
    let Seen { findings, table } = looked_at(&install(world.path()));
    assert_eq!(findings.failures(), []);
    let number = |row: Row, column| table.number(GAME, row, column);

    let made = |what, extension| {
        let row = [MADE_ROWS, what, extension, ""];
        [number(row, "made"), number(row, "refused")]
    };
    assert_eq!(made("the picture of a model", "nif"), [3, 2]);
    assert_eq!(made("a model that bones move", "nif"), [2, 0]);
    assert_eq!(made("a skeleton, in a file named so", "nif"), [1, 0]);
    assert_eq!(made("an animation of bones", "kf"), [1, 1]);
    assert_eq!(made("a texture", "dds"), [1, 1]);
    assert_eq!(made("a sound", "wav"), [1, 0]);
    assert_eq!(made("a sound", "ogg"), [0, 1]);
    assert_eq!(made("a sound", "mp3"), [0, 1]);

    let why = |what, why| number([REFUSED_ROWS, what, why, ""], "files");
    let by_reader = "the reader of its format refuses it";
    assert_eq!(why("the picture of a model", by_reader), 1);
    let far = "something in it is too far away";
    assert_eq!(why("the picture of a model", far), 1);
    assert_eq!(why("a texture", by_reader), 1);

    let unused = |what, why, from| {
        let row = [UNUSED_ROWS, what, why, from];
        [number(row, "files"), number(row, "times")]
    };
    let (not_yet, nobody) = (
        "the engine does not use it yet",
        "no file of the game has it",
    );
    assert_eq!(unused("directions by a texture", not_yet, "nif"), [0, 0]);
    let decal = "something that lies on another thing";
    assert_eq!(unused(decal, not_yet, "nif"), [2, 2]);
    assert_eq!(
        unused("an animation after the first one", not_yet, "kf"),
        [1, 1]
    );
    assert_eq!(unused("a track that moves no bone", not_yet, "kf"), [1, 1]);
    let ground = "a texture of the ground";
    assert_eq!(unused(ground, nobody, "the ground of a cell"), [1, 1]);
    let colours = "the texture with the colours of a part";
    assert_eq!(unused(colours, nobody, "nif"), [0, 0]);
    let directions = "the texture with the directions of a part";
    assert_eq!(unused(directions, nobody, "nif"), [2, 2]);

    let shown = |shown| {
        let row = [PART_ROWS, "what a picture of the engine shows", shown, ""];
        [number(row, "files"), number(row, "parts")]
    };
    // Those without a skin have a texture of directions, which is drawn.
    assert_eq!(shown("all that its file says"), [2, 2]);
    assert_eq!(shown("less than its file says"), [2, 2]);

    let of_mod = [MADE_ROWS, "the picture of a model", "nif", ""];
    assert_eq!(table.number(RootKind::Mods, of_mod, "made"), 1);
}

#[test]
fn a_texture_that_a_part_mirrors_needs_six_sides() {
    /// The bits for a texture with six sides and for each of them.
    const SIX: u32 = 0xFE00;
    let world = TempDir::new("every-asset-surroundings");
    let data = world.path().join("fnv").join("Data");
    let with = |file: &str, flag: Option<ShaderFlag>| {
        let usual = Shader::default();
        let shader = Shader {
            flags: flag.map_or(usual.flags, |flag| usual.flags.with(flag)),
            ..usual
        };
        let mut textures = vec![String::new(); 4];
        textures.push(format!("textures\\{file}.dds"));
        model(ModelPart {
            textures,
            surface: Some(Surface {
                shader: Some(shader),
                ..Surface::default()
            }),
            ..part()
        })
    };
    let mirror = Some(ShaderFlag::ENVIRONMENT);
    let mut six = texture();
    six[112..116].copy_from_slice(&SIX.to_le_bytes());
    let side = six[128..].to_vec();
    let mut five = six.clone();
    (0..4).for_each(|_| five.extend_from_slice(&side));
    let mut no_picture = six.clone();
    no_picture.truncate(100);
    six = [&five[..], &side[..]].concat();
    for (name, file, texture) in [
        ("whole", with("whole", mirror), &six),
        ("five", with("five", mirror), &five),
        ("one", with("one", mirror), &texture()),
        ("damaged", with("damaged", mirror), &no_picture),
    ] {
        write_file(&data, &format!("meshes/{name}.nif"), &file);
        write_file(&data, &format!("textures/{name}.dds"), texture);
    }
    // The same texture by another name counts once, and one that no part looks at does not.
    write_file(&data, "meshes/again.nif", &with("WHOLE", mirror));
    write_file(&data, "meshes/nowhere.nif", &with("nowhere", mirror));
    write_file(&data, "meshes/plain.nif", &with("there", None));
    write_file(&data, "textures/there.dds", &texture());
    let Seen { findings, table } = looked_at(&Roots {
        game: data,
        fallout3: None,
        mods: None,
    });
    assert_eq!(findings.failures(), []);
    let number = |row: Row, column| table.number(GAME, row, column);
    let mirrored = "the surroundings that a part mirrors";
    let made = [MADE_ROWS, mirrored, "dds", ""];
    assert_eq!([number(made, "made"), number(made, "refused")], [1, 3]);
    let why = |why| number([REFUSED_ROWS, mirrored, why, ""], "files");
    assert_eq!(why("it has one side and not six"), 1);
    assert_eq!(why("it is cut off before its sixth side"), 1);
    assert_eq!(why("the reader of its format refuses it"), 1);
    let missing = "the texture with the surroundings of a part";
    let missing = [UNUSED_ROWS, missing, "no file of the game has it", "nif"];
    assert_eq!(number(missing, "times"), 1);
    // As textures of any other kind they are all made but for the damaged one.
    let texture = [MADE_ROWS, "a texture", "dds", ""];
    assert_eq!(
        [number(texture, "made"), number(texture, "refused")],
        [4, 1]
    );
}

/// The three menus of the engine that are filled with its entries, and why one is not there.
#[test]
fn a_menu_that_the_engine_shows_is_counted_with_the_reason_for_which_it_is_not() {
    let world = TempDir::new("every-asset-shown");
    let data = world.path().join("fnv").join("Data");
    let damaged = format!("<menu name=\"{SECRET}\"><rect name=\"{SECRET}\"></menu>");
    write_file(&data, "menus/options/start_menu.xml", damaged.as_bytes());
    let shared = Element::called("menu", SECRET);
    write_file(&data, "menus/globals.xml", &shared.bytes());
    let Seen { findings, table } = looked_at(&Roots {
        game: data,
        fallout3: None,
        mods: None,
    });
    assert_eq!(findings.failures(), []);
    let first = "the first screen, out of its file";
    let row = [MADE_ROWS, first, "xml", ""];
    let made = ["made", "refused"].map(|column| table.number(GAME, row, column));
    assert_eq!(made, [0, 1], "{}", table.text());
    let row = [REFUSED_ROWS, first, "not closed", ""];
    assert_eq!(table.number(GAME, row, "files"), 1);
    assert!(!table.text().contains(SECRET), "{}", table.text());
}

#[test]
fn every_menu_is_worked_out_and_what_is_left_out_of_it_is_counted() {
    let world = TempDir::new("every-asset-menus");
    let Seen { findings, table } = looked_at(&install(world.path()));
    assert_eq!(findings.failures(), []);
    let made = |root| {
        let row = [MADE_ROWS, "the tiles of a menu", "xml", ""];
        ["made", "refused"].map(|column| table.number(root, row, column))
    };
    // Pieces alone are no menus, and what lies elsewhere is none either.
    assert_eq!(made(GAME), [2, 1], "{}", table.text());
    let found = |place| {
        let row = [MADE_ROWS, place, "xml", ""];
        table.number(GAME, row, "made")
    };
    let places = [
        "a file that is put in, out of menus/prefabs",
        "a file that is put in, out of menus",
        "a file that is put in, out of the data folder",
        "a file that is put in, from beside the file that asks",
    ];
    // The damaged one is there too, and only counts as left out.
    assert_eq!(places.map(found), [1, 1, 1, 1]);
    let why = "the reader of its format refuses it";
    let refused = [REFUSED_ROWS, "the tiles of a menu", why, ""];
    assert_eq!(table.number(GAME, refused, "files"), 1);

    let left = |root, what, why| {
        let row = [UNUSED_ROWS, what, why, "xml"];
        ["files", "times"].map(|column| table.number(root, row, column))
    };
    let (piece, nobody) = ("a file that is put in", "no file of the game has it");
    assert_eq!(left(GAME, piece, nobody), [1, 2]);
    assert_eq!(left(GAME, piece, "it puts itself in"), [1, 1]);
    assert_eq!(left(GAME, piece, why), [1, 1]);
    let itself = "it depends on itself and does not come to rest";
    assert_eq!(left(GAME, "a trait of a tile", itself), [1, 1]);
    let step = ("a step of a trait", "the tile that it reads is not there");
    assert_eq!(left(GAME, step.0, step.1), [1, 1]);
    let unknown = ("a word of the game", "nobody knows its number");
    assert_eq!(left(GAME, unknown.0, unknown.1), [1, 1]);

    // A mod puts in what the game has, which is not in its own folder.
    assert_eq!(made(RootKind::Mods), [1, 0]);
    assert_eq!(left(RootKind::Mods, piece, nobody), [0, 0]);
    assert_eq!(left(RootKind::Mods, step.0, step.1), [0, 0]);
    assert_eq!(left(RootKind::Mods, unknown.0, unknown.1), [1, 1]);
}

#[test]
fn a_name_that_two_folders_have_says_nothing_about_the_folder() {
    let world = TempDir::new("every-asset-twice");
    let data = world.path().join("Data");
    let menu = Element::called("menu", SECRET)
        .put(Element::include("both.xml"))
        .put(Element::include("one.xml"));
    write_file(&data, "menus/made.xml", &menu.bytes());
    let piece = Element::called("rect", SECRET).bytes();
    for file in ["both.xml", "prefabs/both.xml", "one.xml"] {
        write_file(&data, &format!("menus/{file}"), &piece);
    }
    let Seen { table, .. } = looked_at(&Roots {
        game: data,
        fallout3: None,
        mods: None,
    });
    let found = |place| {
        let row = [MADE_ROWS, place, "xml", ""];
        table.number(GAME, row, "made")
    };
    let several = "a file that is put in, that more than one of these folders has";
    assert_eq!(found(several), 1, "{}", table.text());
    // The folder of menus is also the one beside the file that asks: that is one place and not two.
    assert_eq!(found("a file that is put in, out of menus"), 1);
    assert_eq!(found("a file that is put in, out of menus/prefabs"), 0);
}

#[test]
fn a_piece_that_does_not_come_out_of_its_archive_is_not_called_missing() {
    let world = TempDir::new("every-asset-packed");
    let data = world.path().join("Data");
    let piece = Element::called("rect", SECRET).bytes();
    let mut archive = BsaBuilder::new()
        .compressed()
        .file("menus\\prefabs\\piece.xml", &piece)
        .build();
    let end = archive.len() - 12;
    archive[end..].fill(0xff);
    write_file(&data, "made.bsa", &archive);
    let menu = Element::called("menu", SECRET).put(Element::include("piece.xml"));
    write_file(&data, "menus/made.xml", &menu.bytes());
    let Seen { table, .. } = looked_at(&Roots {
        game: data,
        fallout3: None,
        mods: None,
    });
    let row = [
        UNUSED_ROWS,
        "a file that is put in",
        "its bytes cannot be read",
        "xml",
    ];
    assert_eq!(table.number(GAME, row, "times"), 1, "{}", table.text());
}

#[test]
fn the_start_says_what_became_of_the_records_and_what_stands_in_the_world() {
    let world = TempDir::new("every-asset-world");
    let Seen { table, .. } = looked_at(&install(world.path()));
    let start = |what| table.number(GAME, [START_ROWS, what, "", ""], "number");
    assert_eq!(start("plugins"), 1);
    assert_eq!(start("things placed in the world"), 8);
    assert_eq!(start("things placed whose model is of another kind"), 1);
    let without = "things placed that have no model";
    assert_eq!(start(without), 3);
    for (why, kind) in [
        ("their object names no model", "STAT"),
        ("nobody reads what such a thing looks like", "WTHR"),
        ("no plugin has their object", ""),
    ] {
        let row = [START_ROWS, without, why, kind];
        assert_eq!(table.number(GAME, row, "number"), 1, "{why}");
    }
    assert_eq!(start("things placed whose model no file has"), 1);
    assert_eq!(start("things placed whose model the engine makes"), 2);
    assert_eq!(start("things placed whose model the engine refuses"), 1);
    assert_eq!(start("cells whose ground the engine makes"), 1);
    let plain = "quarters of the ground without a texture of their own";
    assert_eq!(start(plain), 3);

    let record = |kind| {
        let row = [RECORD_ROWS, kind, "", ""];
        ["records", "used", "unused"].map(|column| table.number(GAME, row, column))
    };
    assert_eq!(record("STAT"), [5, 5, 0]);
    assert_eq!(record("WTHR"), [2, 0, 2]);
    assert_eq!(record("REFR"), [9, 8, 1]);
    let missing = [
        PROBLEM_ROWS,
        "REFR",
        "a part that it needs is not there",
        "",
    ];
    assert_eq!(table.number(GAME, missing, "number"), 1);
    // The mods have no load order here, so no game starts with them.
    assert_eq!(table.rows(RootKind::Mods, START_ROWS).count(), 0);
}

#[test]
fn the_start_says_where_water_is_and_what_of_it_is_not_used() {
    let world = TempDir::new("every-asset-water");
    let Seen { table, .. } = looked_at(&install(world.path()));
    let start = |what| table.number(GAME, [START_ROWS, what, "", ""], "number");
    assert_eq!(start("kinds of water"), 2);
    assert_eq!(start("kinds of water that some cell has"), 1);
    assert_eq!(start("cells that are marked as having water"), 2);
    assert_eq!(
        start("cells that say themselves how high their water stands"),
        1
    );
    assert_eq!(start("cells outside with water"), 1);
    assert_eq!(start("marked rooms without water"), 1);
    assert_eq!(start("pictures of waves in cells"), 1);
    assert_eq!(start("pictures of waves that no file of the game has"), 1);
    let unknown = "kinds of water with a first number that nobody knows";
    assert_eq!(start(unknown), 1);
}

#[test]
fn no_name_and_no_text_of_a_file_is_in_anything_that_is_written() {
    let world = TempDir::new("every-asset-planted");
    let roots = install(world.path());
    let Seen {
        mut findings,
        table,
    } = looked_at(&roots);
    let source = roots.parts().remove(0).2.files.remove(0);
    findings.fail("engine.made_up", &source, source.name());
    let verdict = findings.verdict(1, &std::collections::BTreeMap::new());
    let written = [
        table.text(),
        findings.summary("made_up", &roots, &verdict),
        findings.private_report("made_up"),
        findings.counts_file(&verdict),
    ];
    for text in written {
        assert_ne!(text, "");
        assert!(!text.to_lowercase().contains("planted"), "{text}");
    }
}

#[test]
fn the_far_land_is_counted_for_each_worldspace_that_has_some() {
    let world = TempDir::new("every-asset-far-land");
    let data = world.path().join("fnv").join("Data");
    let side = 4.0 * CELL_UNITS;
    let square = |east: f32, picture: Option<&str>| {
        model(ModelPart {
            positions: vec![[east, 0.0, 0.0], [east + side, 0.0, 0.0], [east, side, 0.0]],
            triangles: vec![[0, 1, 2]],
            textures: picture.into_iter().map(str::to_owned).collect(),
            ..ModelPart::default()
        })
    };
    let at = |x| BlockId { level: 4, x, y: 0 };
    let far = |name: &str, file: FarFile, bytes: &[u8]| {
        write_file(&data, &file.path(name).unwrap(), bytes);
    };
    let picture = texture();
    write_file(&data, &format!("textures/{SECRET}/far.dds"), &picture);
    let named = format!("Data\\Textures\\{SECRET}\\Far.dds");
    far(SECRET, FarFile::Land(at(0)), &square(0.0, Some(&named)));
    far(SECRET, FarFile::Land(at(4)), &square(side, Some(&named)));
    // It is where another block is, one is damaged, and one lies on no grid of the others.
    far(SECRET, FarFile::Land(at(8)), &square(0.0, Some(&named)));
    far(SECRET, FarFile::Land(at(12)), SECRET.as_bytes());
    far(SECRET, FarFile::Land(at(17)), &square(0.0, Some(&named)));
    far(
        SECRET,
        FarFile::Things(at(0)),
        &square(0.0, Some("textures\\nowhere.dds")),
    );
    let blocks = TreeBlock { groups: Vec::new() };
    far(
        "other",
        FarFile::Trees(BlockId {
            level: 8,
            x: 0,
            y: 0,
        }),
        &write_block(&blocks),
    );

    let named = |id: u32, name: &str| {
        RecordSpec::new(b"WRLD", id).sub(b"EDID", format!("{name}\0").as_bytes())
    };
    let below = named(2, "Below")
        .sub(b"WNAM", &1_u32.to_le_bytes())
        .sub(b"PNAM", &[2, 0]);
    let worlds = GroupSpec::top(b"WRLD")
        .record(named(1, SECRET))
        .record(below)
        .record(named(3, "Alone"));
    let plugin = PluginFile::new().group(worlds).build();
    write_file(&data, &format!("{SECRET}.esm"), &plugin);

    let Seen { findings, table } = looked_at(&Roots {
        game: data,
        fallout3: None,
        mods: None,
    });
    assert_eq!(findings.failures(), []);
    let numbers = |world, what| {
        let row = [FAR_ROWS, world, what, ""];
        ["read", "refused", "without", "bytes"].map(|column| table.number(GAME, row, column))
    };
    // Three corners of 32 bytes and one triangle of 6 for each block, and the picture once.
    let block = 3 * 32 + 6;
    let picture = picture.len() as u64;
    assert_eq!(numbers("01", "land"), [2, 3, 0, 2 * block + picture]);
    assert_eq!(numbers("01", "things"), [1, 0, 1, block]);
    assert_eq!(numbers("02", "trees"), [1, 0, 1, 0]);
    let why = |why| {
        let row = [REFUSED_ROWS, "a block of far land", why, ""];
        table.number(GAME, row, "files")
    };
    assert_eq!(why("its land is not where its name says"), 1);
    assert_eq!(why("the reader of its format refuses it"), 1);
    assert_eq!(why("it is not on the grid of its worldspace"), 1);

    let start = |what| table.number(GAME, [START_ROWS, what, "", ""], "number");
    assert_eq!(start("worldspaces"), 3);
    assert_eq!(
        start("worldspaces that show the far land of another one"),
        1
    );
    let none = "worldspaces without a file of far land, which `raul lod generate` can make";
    assert_eq!(start(none), 1);
    assert!(!table.text().contains(SECRET), "{}", table.text());
}

#[test]
fn everybody_is_counted_with_what_they_lack() {
    /// The place of a body.
    const BODY: u32 = 1 << 2;
    let world = TempDir::new("every-asset-people");
    let data = world.path().join("fnv").join("Data");
    let of_race = |numbers: &[u32]| -> Vec<_> {
        let one = |number: &u32| (*number, format!("{SECRET}\\body.nif"), String::new());
        numbers.iter().map(one).collect()
    };
    let sex = SexSpec {
        // A head, a mouth and two eyes, and a body with two hands.
        head: of_race(&[0, 2, 6, 7]),
        body: of_race(&[0, 1, 2]),
        ..SexSpec::default()
    };
    let whole = PersonSpec {
        skeleton: format!("{SECRET}\\bones.nif"),
        race: 0x60,
        ..PersonSpec::default()
    };
    // Her hair has no file and her robe no model.
    let lacking = PersonSpec {
        is_female: true,
        hair: 0x61,
        things: vec![0x62],
        ..whole.clone()
    };
    let nobody = PersonSpec::default();
    let robe = GarmentSpec {
        covers: BODY,
        ..GarmentSpec::default()
    };
    let hair = on_the_head(b"HAIR", 0x61, "nowhere.nif", "");
    let plugin = PluginFile::new()
        .group(GroupSpec::top(b"HAIR").record(hair))
        .group(GroupSpec::top(b"RACE").record(race(0x60, &[sex.clone(), sex])))
        .group(GroupSpec::top(b"ARMO").record(garment(b"ARMO", 0x62, &robe)))
        .group(
            GroupSpec::top(b"NPC_")
                .record(person(0x63, &whole))
                .record(person(0x64, &lacking))
                .record(person(0x65, &nobody)),
        );
    write_file(&data, &format!("{SECRET}.esm"), &plugin.build());
    let folder = format!("meshes/{SECRET}");
    for name in ["bones", "body"] {
        write_file(&data, &format!("{folder}/{name}.nif"), &figure());
    }
    for name in ["mtidle", "male/mtforward", "male/mtfastforward"] {
        let file = format!("{folder}/locomotion/{name}.kf");
        write_file(&data, &file, &animations());
    }
    let Seen { findings, table } = looked_at(&Roots {
        game: data,
        fallout3: None,
        mods: None,
    });
    assert_eq!(findings.failures(), []);
    let people = |what, how, fine| table.number(GAME, [PEOPLE_ROWS, what, how, fine], "people");
    let missing = |what, how| people(what, how, "missing");
    assert_eq!(people("everybody", "whole", ""), 1, "{}", table.text());
    assert_eq!(people("everybody", "something is missing", ""), 2);
    assert_eq!(missing("race", "no record names one"), 1);
    assert_eq!(people("race", "as the records say", ""), 2);
    let gone = "the record names a file that is not there";
    assert_eq!(missing("hair", gone), 1);
    let no_model = "a garment on the body names no model";
    assert_eq!(missing("clothes", no_model), 1);
    assert_eq!(people("body", "hidden by what they wear", ""), 1);
    // The walks of men are not for her.
    let no_name = "no file has the name that it is looked for by";
    assert_eq!(missing("a movement to stand", no_name), 0);
    assert_eq!(missing("a movement to walk", no_name), 1);
    assert_eq!(missing("a movement to run", no_name), 1);
    assert!(!table.text().contains(SECRET));
}

#[test]
fn a_creature_is_counted_with_what_it_lacks() {
    let world = TempDir::new("every-asset-creatures");
    let data = world.path().join("fnv").join("Data");
    let named = |models: &[&str]| CreatureSpec {
        skeleton: format!("{SECRET}\\bones.nif"),
        models: models.iter().map(|name| (*name).to_owned()).collect(),
        ..CreatureSpec::default()
    };
    let stands_in = CreatureSpec {
        skeleton: "marker_creature.nif".to_owned(),
        ..CreatureSpec::default()
    };
    let from_a_template = CreatureSpec {
        // What comes from the template is its model.
        template: Some((0x60, 64)),
        ..stands_in.clone()
    };
    let nowhere = CreatureSpec {
        skeleton: "elsewhere\\bones.nif".to_owned(),
        ..named(&["body.nif"])
    };
    let records = [
        creature(0x60, &named(&["body.nif"])),
        creature(0x61, &from_a_template),
        creature(0x62, &named(&["body.nif", "nowhere.nif"])),
        creature(0x63, &named(&[])),
        creature(0x64, &stands_in),
        creature(0x65, &nowhere),
        creature(0x66, &CreatureSpec::default()),
    ];
    let records = records.into_iter();
    let records = records.fold(GroupSpec::top(b"CREA"), GroupSpec::record);
    let plugin = PluginFile::new().group(records);
    write_file(&data, &format!("{SECRET}.esm"), &plugin.build());
    let folder = format!("meshes/{SECRET}");
    for name in ["bones", "body"] {
        write_file(&data, &format!("{folder}/{name}.nif"), &figure());
    }
    for name in ["mtidle", "locomotion/mtforward"] {
        write_file(&data, &format!("{folder}/{name}.kf"), &animations());
    }
    let Seen { findings, table } = looked_at(&Roots {
        game: data,
        fallout3: None,
        mods: None,
    });
    assert_eq!(findings.failures(), []);
    let count = |what, how, fine| {
        let row = [CREATURE_ROWS, what, how, fine];
        table.number(GAME, row, "creatures")
    };
    let missing = |what, how| count(what, how, "missing");
    assert_eq!(count("all of them", "whole", ""), 2, "{}", table.text());
    assert_eq!(count("all of them", "something is missing", ""), 5);
    assert_eq!(missing("skeleton", "what is named is no skeleton"), 1);
    assert_eq!(missing("skeleton", "no record names one"), 1);
    let gone = "the record names a file that is not there";
    assert_eq!(missing("skeleton", gone), 1);
    // The one without a skeleton has none of its models either.
    assert_eq!(missing("models", gone), 2);
    assert_eq!(missing("models", "no record names one"), 1);
    let goes = "a movement to walk or to run";
    assert_eq!(count(goes, "as the records say", ""), 4);
    assert_eq!(count(goes, "it stands while it goes", ""), 1);
    assert!(!table.text().contains(SECRET));
}
