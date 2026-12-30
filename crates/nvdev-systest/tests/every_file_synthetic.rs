// SPDX-License-Identifier: GPL-3.0-only
//! The table of every file, on a made-up install.
//!
//! Joins: `nvdev-synth` (the install), `nvdata-testkit` (archives, and the table) and the readers of `nvdata`. What no
//! lower level could show: that the numbers are those of the files that were put in, whoever reads them, and that no
//! name and no text of a file gets into anything that is written. No game file is read.

#[path = "every_file/mod.rs"]
#[allow(dead_code)]
mod every_file;
#[path = "../../nvdata-face/src/tests/made.rs"]
#[allow(dead_code)]
mod made_face;
#[path = "../../nvdata-tree/src/tests/made.rs"]
#[allow(dead_code)]
mod made_tree;

use std::path::Path;

use every_file::{Files, KIND_ROWS, LEFT_OUT_ROWS, PART_ROWS, REFUSED_ROWS, TEXTURE_ROWS};
use nvdata_nif::figure::{Bone, Figure, FigurePart, Node, Skin};
use nvdata_nif::model::{Model, ModelPart, Tangents};
use nvdata_nif::surface::{Shader, ShaderFlag, Stencil, Surface};
use nvdata_nif::{Block, Body, NifFile};
use nvdata_testkit::dds::{
    Layout, bc7_block, blocks_of_levels, mark_cube, masked_file, newer_header,
};
use nvdata_testkit::font::FontMaker;
use nvdata_testkit::game_data::{Findings, RootKind, Roots, Table};
use nvdata_testkit::lod_bsa::BsaBuilder;
use nvdata_testkit::menu::{Inside, Part};
use nvdata_testkit::{TempDir, write_file};
use nvdata_tree::section::{Section, Value};
use nvdev_synth::builder::build;
use nvdev_synth::spec::{Game, Size, Spec};
use nvdev_synth::write::{Counts, write_install};

const GAME: RootKind = RootKind::Game;

fn roots(world: &Path) -> Roots {
    let mods = world.join("mods");
    Roots {
        game: world.join("fnv").join("Data"),
        fallout3: None,
        mods: mods.is_dir().then_some(mods),
    }
}

fn install(world: &Path) -> Counts {
    let made = build(Spec::new(Game::NewVegas, Size::Tiny, 7));
    write_install(&made, &world.join("fnv")).unwrap()
}

fn looked_at(world: &Path) -> (Findings, Table) {
    Files::find(&roots(world)).read(|_| (), |_| ())
}

fn files_in(folder: &Path) -> usize {
    let entries = std::fs::read_dir(folder).unwrap();
    let paths = entries.map(|entry| entry.unwrap().path());
    paths
        .map(|path| if path.is_dir() { files_in(&path) } else { 1 })
        .sum()
}

/// The numbers of a kind: loose, packed, whole, in part and refused.
fn numbers(table: &Table, root: RootKind, extension: &str) -> [u64; 5] {
    let mut rows = table.rows(root, KIND_ROWS);
    let row = rows.find(|row| row[1] == extension);
    ["loose", "packed", "whole", "part", "refused"]
        .map(|column| row.map_or(0, |row| table.number(root, row, column)))
}

fn triangle() -> ModelPart {
    ModelPart {
        positions: vec![[0.0; 3], [70.0, 0.0, 0.0], [0.0, 70.0, 0.0]],
        triangles: vec![[0, 1, 2]],
        ..ModelPart::default()
    }
}

/// A model with one triangle.
fn model() -> NifFile {
    let model = Model {
        parts: vec![triangle()],
        left_out: Vec::new(),
    };
    model.to_file().unwrap()
}

/// Adds a block to a file, below its root.
fn hang(file: &mut NifFile, kind: &[u8]) {
    file.header.block_types.push(kind.to_vec());
    file.blocks.push(Block {
        type_index: u16::try_from(file.header.block_types.len() - 1).unwrap(),
        body: Body::Opaque(vec![1, 2, 3]),
    });
    let link = i32::try_from(file.blocks.len() - 1).unwrap();
    file.roots.push(link);
}

#[test]
fn every_file_of_a_made_up_install_is_counted_once_and_none_is_refused() {
    let world = TempDir::new("every-file-install");
    let made = install(world.path());
    let (findings, table) = looked_at(world.path());
    let kinds: Vec<_> = table.rows(GAME, KIND_ROWS).collect();
    let sum = |column| -> usize {
        let all = kinds.iter().map(|row| table.number(GAME, *row, column));
        usize::try_from(all.sum::<u64>()).unwrap()
    };
    assert_eq!(
        sum("loose"),
        files_in(&world.path().join("fnv").join("Data"))
    );
    assert_eq!(sum("packed"), made.archived_files);
    assert_eq!(sum("refused"), 0, "{}", table.text());
    let plugins = numbers(&table, GAME, "esm")[0] + numbers(&table, GAME, "esp")[0];
    assert_eq!(usize::try_from(plugins).unwrap(), made.plugins);
    assert_eq!(findings.failures(), []);
}

#[test]
fn unknown_and_damaged_files_that_are_added_are_the_difference_of_the_numbers() {
    let world = TempDir::new("every-file-added");
    install(world.path());
    let (_, before) = looked_at(world.path());

    let data = world.path().join("fnv").join("Data");
    let good = model().write().unwrap();
    let archive = BsaBuilder::new()
        .compressed()
        .file("meshes\\made\\good.nif", &good)
        .file("meshes\\made\\cut.nif", &good[..good.len() / 2])
        .file("sound\\made\\line.lip", b"made up")
        .file("made\\up.qqq", b"made up")
        .build();
    write_file(&data, "MADE.BSA", &archive);
    write_file(&data, "cut.bsa", &archive[..60]);
    write_file(&data, "empty.bsa", b"");
    write_file(&data, "Made/Up/GOOD.NIF", &good);
    write_file(&data, "Made/Up/empty.nif", b"");
    write_file(&data, "Made/Up/text.nif", b"made up");
    write_file(&data, "Made/Up/text.dds", b"made up");
    write_file(&data, "Made/Up/text.esp", b"made up");
    write_file(&data, "Made/Up/voice.OGG", b"made up");
    write_file(&data, "Made/Up/noextension", b"made up");
    write_file(&data, "Made/Up/name.with.dots.zzz", b"made up");
    let (findings, after) = looked_at(world.path());

    let added = |extension| {
        let (before, after) = (
            numbers(&before, GAME, extension),
            numbers(&after, GAME, extension),
        );
        [0, 1, 2, 3, 4].map(|at| after[at] - before[at])
    };
    //                               loose, packed, whole, in part, refused
    assert_eq!(added("bsa"), [3, 0, 1, 0, 2]);
    assert_eq!(added("nif"), [3, 2, 2, 0, 3]);
    assert_eq!(added("dds"), [1, 0, 0, 0, 1]);
    assert_eq!(added("esp"), [1, 0, 0, 0, 1]);
    assert_eq!(added("lip"), [0, 1, 0, 0, 0]);
    assert_eq!(added("ogg"), [1, 0, 0, 0, 0]);
    assert_eq!(added("other"), [2, 1, 0, 0, 0]);
    let why = |extension, why| after.number(GAME, [REFUSED_ROWS, extension, why, ""], "files");
    assert_eq!(why("nif", "it has no bytes"), 1);
    assert_eq!(why("nif", "it is cut off"), 1);
    assert_eq!(why("nif", "it is of another format"), 1);
    assert_eq!(why("bsa", "it has no bytes"), 1);
    assert_eq!(why("dds", "it is cut off"), 1);
    // They are numbers and do not fail the lane.
    assert_eq!(findings.failures(), []);
}

#[test]
fn what_is_left_out_of_a_model_is_counted_by_the_type_of_its_block() {
    let world = TempDir::new("every-file-left-out");
    install(world.path());
    let data = world.path().join("fnv").join("Data");
    let mut file = model();
    for kind in [
        "NiParticleSystem",
        "NiParticleSystem",
        "MadeUpBlock",
        "BSXFlags",
    ] {
        hang(&mut file, kind.as_bytes());
    }
    write_file(&data, "made/up.nif", &file.write().unwrap());
    let hidden = Figure {
        nodes: vec![Node {
            name: "Made Up".to_owned(),
            hidden: true,
            ..Node::default()
        }],
        ..Figure::default()
    };
    let hidden = hidden.to_file().unwrap().write().unwrap();
    write_file(&data, "made/hidden.nif", &hidden);

    let (_, table) = looked_at(world.path());
    let left = |what, why, column| table.number(GAME, [LEFT_OUT_ROWS, what, why, "nif"], column);
    let unknown = "no reader knows the type";
    // These have none of their fields.
    let damaged = "it says how something looks or moves, and is damaged";
    assert_eq!(left("NiParticleSystem", damaged, "files"), 1);
    assert_eq!(left("NiParticleSystem", damaged, "times"), 2);
    assert_eq!(left("another type", unknown, "times"), 1);
    assert_eq!(left("NiNode", "the file hides it", "times"), 1);
    // One is read in part. Nobody misses what a file hides, so the other is whole.
    assert_eq!(numbers(&table, GAME, "nif")[3], 1);
}

#[test]
fn a_model_with_a_damaged_skin_is_read_in_part_when_something_else_is_in_it() {
    let world = TempDir::new("every-file-skin");
    let data = world.path().join("fnv").join("Data");
    let with_a_skin = FigurePart {
        name: "Made Up Skin".to_owned(),
        part: triangle(),
        skin: Some(Skin {
            root: Some(0),
            bones: vec![Bone {
                weights: vec![(0, 1.0), (1, 1.0), (2, 1.0)],
                ..Bone::default()
            }],
            ..Skin::default()
        }),
        ..FigurePart::default()
    };
    let without = FigurePart {
        name: "Made Up".to_owned(),
        part: triangle(),
        ..FigurePart::default()
    };
    let file = |parts: &[&FigurePart], damaged: bool| {
        let figure = Figure {
            nodes: vec![Node::default()],
            parts: parts.iter().copied().cloned().collect(),
            ..Figure::default()
        };
        let mut file = figure.to_file().unwrap();
        for kind in &mut file.header.block_types {
            if damaged && kind == b"NiSkinData" {
                *kind = b"NiSkinPartition".to_vec();
            }
        }
        file.write().unwrap()
    };
    write_file(&data, "good.nif", &file(&[&with_a_skin, &without], false));
    let (_, table) = looked_at(world.path());
    assert_eq!(numbers(&table, GAME, "nif"), [1, 0, 1, 0, 0]);
    write_file(&data, "mixed.nif", &file(&[&with_a_skin, &without], true));
    write_file(&data, "skin.nif", &file(&[&with_a_skin], true));
    let (_, table) = looked_at(world.path());
    assert_eq!(numbers(&table, GAME, "nif"), [3, 0, 1, 1, 1]);
    let skin = [LEFT_OUT_ROWS, "NiTriShape", "bones move it", "nif"];
    assert_eq!(table.number(GAME, skin, "times"), 1, "{}", table.text());
}

/// A triangle whose file says much about how it looks.
fn looks() -> ModelPart {
    let mut shader = Shader::default();
    let unnamed = [62, 63].map(|number| ShaderFlag::new(number).unwrap());
    for flag in [ShaderFlag::SPECULAR].into_iter().chain(unnamed) {
        shader.flags = shader.flags.with(flag);
    }
    let slots = ["made\\up.dds", "", "", "", "made\\up.dds"];
    ModelPart {
        normals: Some(vec![[0.0, 0.0, 1.0]; 3]),
        tangents: Some(Tangents {
            across: vec![[1.0, 0.0, 0.0]; 3],
            down: vec![[0.0, 1.0, 0.0]; 3],
        }),
        textures: slots.map(str::to_owned).to_vec(),
        // The usual stencil says so.
        double_sided: true,
        surface: Some(Surface {
            shader: Some(shader),
            stencil: Some(Stencil::default()),
            wireframe: Some(1),
            ..Surface::default()
        }),
        ..triangle()
    }
}

#[test]
fn the_parts_of_models_are_counted_by_how_they_look() {
    let world = TempDir::new("every-file-parts");
    let data = world.path().join("fnv").join("Data");
    let standing = |part, hidden| FigurePart {
        part,
        hidden,
        ..FigurePart::default()
    };
    let skinned = |hidden| FigurePart {
        skin: Some(Skin {
            root: Some(0),
            bones: vec![Bone {
                weights: vec![(0, 1.0), (1, 1.0), (2, 1.0)],
                ..Bone::default()
            }],
            ..Skin::default()
        }),
        ..standing(looks(), hidden)
    };
    let figure = Figure {
        nodes: vec![Node::default()],
        // What is hidden does not count, with a skin or without one.
        parts: vec![
            standing(looks(), false),
            standing(triangle(), false),
            standing(looks(), true),
            skinned(false),
            skinned(true),
        ],
        ..Figure::default()
    };
    let mut file = figure.to_file().unwrap();
    write_file(&data, "whole.nif", &file.write().unwrap());
    let (_, table) = looked_at(world.path());
    // Of everything that a surface has, nothing is left out.
    assert_eq!(numbers(&table, GAME, "nif"), [1, 0, 1, 0, 0]);
    let row = |what, which| [PART_ROWS, what, which, ""];
    let parts = |what, which| table.number(GAME, row(what, which), "parts");
    assert_eq!(parts("a part", "every one that is read"), 3);
    assert_eq!(parts("a part", "it has the directions of its texture"), 2);
    assert_eq!(parts("a part", "it turns with the camera"), 0);
    assert_eq!(parts("a property", "NiStencilProperty"), 2);
    assert_eq!(parts("a property", "NiWireframeProperty"), 2);
    assert_eq!(parts("a flag of the shader", "specular light"), 2);
    // Two such flags in one part are one part.
    let unknown = "one without a known meaning";
    assert_eq!(parts("a flag of the shader", unknown), 2);
    assert_eq!(parts("a texture", "the colours"), 2);
    assert_eq!(parts("a texture", "the height"), 0);
    assert_eq!(parts("a texture", "the surroundings"), 2);
    let files = table.number(GAME, row("a part", "every one that is read"), "files");
    assert_eq!(files, 1);

    // One byte too many in a property is said, and costs no part, also when the part has a skin.
    let is_stencil = |kind: &Vec<u8>| kind == b"NiStencilProperty";
    let stencil = file.header.block_types.iter().position(is_stencil).unwrap();
    for block in &mut file.blocks {
        if let Body::Opaque(bytes) = &mut block.body
            && usize::from(block.type_index) == stencil
        {
            bytes.push(0);
        }
    }
    write_file(&data, "whole.nif", &file.write().unwrap());
    let (_, table) = looked_at(world.path());
    assert_eq!(numbers(&table, GAME, "nif"), [1, 0, 0, 1, 0]);
    let damaged = "it says how something looks or moves, and is damaged";
    let damaged = [LEFT_OUT_ROWS, "NiStencilProperty", damaged, "nif"];
    assert!(
        table.number(GAME, damaged, "times") >= 2,
        "{}",
        table.text()
    );
    assert_eq!(
        table.number(GAME, row("a part", "every one that is read"), "parts"),
        3
    );
}

#[test]
fn textures_are_counted_by_how_they_are_stored_and_by_their_size() {
    let world = TempDir::new("every-file-textures");
    let data = world.path().join("fnv").join("Data");
    let bc7 = |_| bc7_block([1, 2, 3], 4);
    let newer = |width, height, mips| {
        let header = newer_header(width, height, mips, 98);
        [header, blocks_of_levels(width, height, mips, bc7)].concat()
    };
    let grey = masked_file(600, 1, 1, &Layout::L8, |_, _, _| 7);
    let mut cube = [newer_header(4, 4, 1, 98), bc7(0).repeat(6)].concat();
    mark_cube(&mut cube);
    for (name, bytes) in [
        ("all.dds", &newer(8, 4, 4)[..]),
        ("some.dds", &newer(4, 4, 2)),
        ("odd.dds", &newer(6, 4, 1)),
        ("grey.dds", &grey),
        ("cube.dds", &cube),
        ("open.dds", &cube[..cube.len() - 1]),
        ("float.dds", &newer_header(4, 4, 1, 10)),
        ("deep.dds", &{
            let mut deep = newer(4, 4, 1);
            deep[132] = 4;
            deep
        }),
    ] {
        write_file(&data, name, bytes);
    }
    let (_, table) = looked_at(world.path());
    // One cube lacks a side, and two are refused.
    assert_eq!(numbers(&table, GAME, "dds"), [8, 0, 5, 1, 2]);
    let files = |what, which| table.number(GAME, [TEXTURE_ROWS, what, which, ""], "files");
    assert_eq!(files("it is stored as", "BC7"), 5);
    assert_eq!(files("it is stored as", "grey without blocks"), 1);
    assert_eq!(files("its longer side has", "up to 256 pixels"), 5);
    assert_eq!(files("its longer side has", "up to 1,024 pixels"), 1);
    assert_eq!(files("it has", "every smaller size"), 1);
    assert_eq!(files("it has", "some of the smaller sizes"), 1);
    assert_eq!(files("it has", "its largest size alone"), 4);
    assert_eq!(files("it has", "six sides"), 1);
    assert_eq!(
        files("the engine unpacks it", "a side is no multiple of four"),
        1
    );
    let left = [
        LEFT_OUT_ROWS,
        "some of the six sides",
        "the file does not have them",
        "dds",
    ];
    assert_eq!(table.number(GAME, left, "files"), 1);
    for why in [
        "its pixels are stored in an unknown way",
        "it is neither flat nor a cube",
    ] {
        assert_eq!(
            table.number(GAME, [REFUSED_ROWS, "dds", why, ""], "files"),
            1
        );
    }
}

/// The numbers of the files with the extension `xml` that are menus.
fn menus(table: &Table) -> [u64; 5] {
    let row = [KIND_ROWS, "xml", "menu", "nvdata-menu"];
    ["loose", "packed", "whole", "part", "refused"].map(|column| table.number(GAME, row, column))
}

#[test]
fn a_menu_is_read_and_what_is_left_out_of_it_is_counted() {
    let world = TempDir::new("every-file-menus");
    let data = world.path().join("fnv").join("Data");
    let whole = Part::called("menu", "MadeUp")
        .with("visible", "&true;")
        .put(Part::called("rect", "made_up").with("x", 5))
        .put(Part::include("made_up_piece.xml"));
    let faulty = Part::called("menu", "MadeUp")
        .attribute("made", "up")
        .put(Part::called("rect", "one").attribute("made", "up"))
        .put(Part::new("include"))
        .holds(Inside::Raw("made up<!-- made -- up --> made up".into()));
    write_file(&data, "Menus/whole.XML", &whole.bytes());
    write_file(&data, "menus/made/up/faulty.xml", &faulty.bytes());
    let archive = BsaBuilder::new()
        .file(
            "menus\\prefabs\\piece.xml",
            &Part::called("rect", "piece").bytes(),
        )
        .file(
            "menus\\prefabs\\pieces.xml",
            &Part::include("piece.xml").bytes(),
        )
        .file("menus\\open.xml", b"<menu name=\"MadeUp\"><rect></menu>")
        .file("menus\\text.xml", b"made up")
        .file("menus\\bare.xml", b"<menu name=MadeUp/>")
        .file("made\\menus\\up.xml", b"made up")
        .build();
    write_file(&data, "made.bsa", &archive);
    write_file(&data, "menus.xml", b"made up");
    write_file(&data, "made/menus/up.xml", b"made up");
    write_file(&data, "menus/made_up.txt", b"made up");

    let (findings, table) = looked_at(world.path());
    let settings = [
        KIND_ROWS,
        "xml",
        "text outside the folder of menus",
        "nobody yet",
    ];
    assert_eq!(menus(&table), [2, 5, 3, 2, 2], "{}", table.text());
    let of_settings = |column| table.number(GAME, settings, column);
    assert_eq!([of_settings("loose"), of_settings("packed")], [2, 1]);
    assert_eq!(numbers(&table, GAME, "txt")[0], 1);
    let refused = |why| table.number(GAME, [REFUSED_ROWS, "xml", why, ""], "files");
    assert_eq!(refused("an element is not closed"), 1);
    assert_eq!(refused("there is no element in it"), 1);
    let left = |what, why| table.number(GAME, [LEFT_OUT_ROWS, what, why, "xml"], "times");
    assert_eq!(left("a file that is put in", "it has no name"), 1);
    let attribute = "an attribute of an element";
    assert_eq!(left(attribute, "no reader asks for it"), 2);
    let bare = "it has no value, or one without quotation marks";
    assert_eq!(left(attribute, bare), 1);
    let text = "a text outside of a trait";
    assert_eq!(left(text, "it belongs to nothing"), 2);
    assert_eq!(findings.failures(), []);
}

#[test]
fn a_font_and_its_picture_are_read_and_a_damaged_one_is_counted_with_its_reason() {
    let world = TempDir::new("every-file-fonts");
    let data = world.path().join("fnv").join("Data");
    let maker = FontMaker::new("made_up");
    let (table, sheet) = (maker.table(), maker.sheet());
    let mut without_height = table.clone();
    without_height[..4].fill(0);
    let archive = BsaBuilder::new()
        .file("textures\\fonts\\made_up.fnt", &table)
        .file("textures\\fonts\\made_up.tex", &sheet)
        .file("textures\\fonts\\cut.fnt", &table[..table.len() - 1])
        .file("textures\\fonts\\cut.tex", &sheet[..sheet.len() - 1])
        .file("textures\\fonts\\flat.fnt", &without_height)
        .build();
    write_file(&data, "made.bsa", &archive);

    let (findings, table) = looked_at(world.path());
    let of = |extension, what| {
        let row = [KIND_ROWS, extension, what, "nvdata-font"];
        ["packed", "whole", "refused"].map(|column| table.number(GAME, row, column))
    };
    assert_eq!(of("fnt", "font"), [3, 1, 2], "{}", table.text());
    assert_eq!(of("tex", "picture of a font"), [2, 1, 1]);
    let refused = |kind, why| table.number(GAME, [REFUSED_ROWS, kind, why, ""], "files");
    assert_eq!(refused("fnt", "it is cut off"), 1);
    assert_eq!(refused("tex", "it is cut off"), 1);
    let height = "a number in it is none, or far too large";
    assert_eq!(refused("fnt", height), 1);
    assert_eq!(findings.failures(), []);
}

#[test]
fn faces_and_trees_are_read_and_what_is_left_out_of_them_is_counted() {
    let world = TempDir::new("every-file-faces");
    let data = world.path().join("fnv").join("Data");
    let shapes = made_face::shapes().write().unwrap();
    let longer = [&shapes[..], b"made up"].concat();
    write_file(&data, "made/up.egm", &shapes);
    write_file(&data, "made/longer.egm", &longer);
    let colours = made_face::colours().write().unwrap();
    write_file(&data, "made/up.egt", &colours);
    write_file(&data, "made/shapes.egt", &shapes);
    let mesh = made_face::mesh(made_face::of_corners());
    write_file(&data, "made/up.tri", &mesh.write().unwrap());
    let controls = made_face::controls(true).write().unwrap();
    write_file(&data, "made/up.ctl", &controls);
    write_file(&data, "made/cut.ctl", &controls[..controls.len() / 2]);
    let tree = nvdata_tree::section::write(&made_tree::old_tree()).unwrap();
    let archive = BsaBuilder::new()
        .file("trees\\made.spt", &tree)
        .file("trees\\cut.spt", &tree[..tree.len() - 1])
        .file("trees\\text.spt", b"made up made up made up")
        .build();
    write_file(&data, "made.bsa", &archive);

    let (findings, table) = looked_at(world.path());
    let of = |extension| numbers(&table, GAME, extension);
    //                        loose, packed, whole, in part, refused
    assert_eq!(of("egm"), [2, 0, 1, 1, 0], "{}", table.text());
    assert_eq!(of("egt"), [2, 0, 1, 0, 1]);
    assert_eq!(of("tri"), [1, 0, 1, 0, 0]);
    assert_eq!(of("ctl"), [2, 0, 1, 0, 1]);
    assert_eq!(of("spt"), [0, 3, 0, 1, 2]);
    let refused = |extension, why| table.number(GAME, [REFUSED_ROWS, extension, why, ""], "files");
    assert_eq!(refused("egt", "it is of another format"), 1);
    let no_room = "it says that there is more in it than fits";
    assert_eq!(refused("ctl", no_room), 1, "{}", table.text());
    assert_eq!(refused("spt", "it is cut off"), 1);
    assert_eq!(refused("spt", "it is of another format"), 1);
    let left = |what, why, of, column| table.number(GAME, [LEFT_OUT_ROWS, what, why, of], column);
    let behind = "what stands behind its end";
    assert_eq!(left(behind, "nobody described it", "egm", "times"), 1);
    let unknown = "nobody knows what it means, or it comes twice";
    assert_eq!(left("a section of a tree", unknown, "spt", "files"), 1);
    let times = nvdata_tree::tree::Tree::read(&tree).unwrap().left_out.len();
    let counted = left("a section of a tree", unknown, "spt", "times");
    assert_eq!(usize::try_from(counted).unwrap(), times);
    assert_eq!(findings.failures(), []);
}

/// Puts a word in the place of every made-up text of a tree. Its other texts are curves, and what the file is.
fn put_word(sections: &mut [Section], word: &str) {
    for section in sections {
        if matches!(&section.value, Value::Text(text) if text.starts_with(b"made-")) {
            section.value = Value::Text(word.as_bytes().to_vec());
        }
        put_word(&mut section.inside, word);
    }
}

/// A menu, faces and a tree with a word in every place that can have one, by their names below a data folder.
fn with_a_word(word: &str) -> Vec<(String, Vec<u8>)> {
    let menu = Part::called("menu", word)
        .attribute(word, word)
        .with(word, word)
        .with("visible", Inside::Word(word.into()))
        .works(word, [Part::from("copy", word, word), Part::step(word, 5)])
        .put(Part::called(word, word).with("string", word))
        .put(Part::include(&format!("{word}.xml")))
        .holds(Inside::Raw(format!("{word}<!-- {word} -- -->")));
    let open = format!("<menu name=\"{word}\"><{word}></menu>");
    let mut mesh = made_face::mesh(made_face::of_corners());
    for vertex in &mut mesh.named_vertices {
        word.clone_into(&mut vertex.name);
    }
    for place in &mut mesh.named_places {
        word.clone_into(&mut place.name);
    }
    for expression in &mut mesh.expressions {
        word.clone_into(&mut expression.name);
    }
    for target in &mut mesh.targets {
        word.clone_into(&mut target.name);
    }
    let mut controls = made_face::controls(true);
    let lists = [
        &mut controls.shape,
        &mut controls.shape_sides,
        &mut controls.colour,
    ];
    for control in lists.into_iter().flatten() {
        word.clone_into(&mut control.name);
    }
    let mut tree = made_tree::old_tree();
    put_word(&mut tree, word);
    vec![
        (format!("menus/{word}/{word}.xml"), menu.bytes()),
        (format!("menus/{word}.xml"), open.into_bytes()),
        (format!("menus/text of {word}.xml"), word.into()),
        (format!("{word}/{word}.xml"), word.into()),
        (format!("{word}/{word}.tri"), mesh.write().unwrap()),
        (format!("{word}/{word}.ctl"), controls.write().unwrap()),
        (
            format!("{word}/{word}.spt"),
            nvdata_tree::section::write(&tree).unwrap(),
        ),
    ]
}

#[test]
fn no_name_and_no_text_of_a_file_is_in_anything_that_is_written() {
    /// It is in the name of a mod, a folder, an archive and a file, in an extension, and in every file.
    const SECRET: &str = "Plantedword";
    let world = TempDir::new("every-file-planted");
    install(world.path());
    let of_mod = world.path().join("mods").join(SECRET);
    let data = world.path().join("fnv").join("Data");
    let of_part = Model {
        parts: vec![ModelPart {
            textures: vec![format!("textures\\{SECRET}.dds"); 6],
            ..triangle()
        }],
        left_out: Vec::new(),
    };
    let mut file = of_part.to_file().unwrap();
    file.header.strings.push(SECRET.as_bytes().to_vec());
    hang(&mut file, SECRET.as_bytes());
    let bytes = file.write().unwrap();
    let others = with_a_word(SECRET);
    let mut archive = BsaBuilder::new()
        .file(&format!("meshes\\{SECRET}\\{SECRET}.nif"), &bytes)
        .file(&format!("{SECRET}\\{SECRET}.{SECRET}"), SECRET.as_bytes());
    for (name, bytes) in &others {
        archive = archive.file(&name.replace('/', "\\"), bytes);
    }
    let archive = archive.build();
    for folder in [&of_mod, &data] {
        write_file(folder, &format!("{SECRET}.bsa"), &archive);
        write_file(folder, &format!("{SECRET}/{SECRET}.nif"), &bytes);
        for (name, bytes) in &others {
            write_file(folder, name, bytes);
        }
        for extension in [
            "nif", "kf", "dds", "esp", "esm", "bsa", "egm", "egt", "tri", "ctl", "spt", "txt",
            SECRET,
        ] {
            let name = format!("{SECRET}/Text of {SECRET}.{extension}");
            write_file(folder, &name, SECRET.repeat(40).as_bytes());
        }
    }
    let (mut findings, table) = looked_at(world.path());
    // Something that failed is said too.
    let source = roots(world.path()).parts().remove(0).2.files.remove(0);
    findings.fail("every_file.made_up", &source, source.name());

    let roots = roots(world.path());
    let verdict = findings.verdict(1, &std::collections::BTreeMap::new());
    let written = [
        table.text(),
        findings.summary("made_up", &roots, &verdict),
        findings.private_report("made_up"),
        findings.counts_file(&verdict),
    ];
    for text in written {
        assert_ne!(text, "");
        let text = text.to_lowercase();
        for part in ["planted", "falloutnv", "synth"] {
            assert!(!text.contains(part), "{part} is in:\n{text}");
        }
    }
    assert_eq!(numbers(&table, RootKind::Mods, "other"), [1, 1, 0, 0, 0]);
    let colours = [PART_ROWS, "a texture", "the colours", ""];
    assert_eq!(table.number(RootKind::Mods, colours, "parts"), 2);
    // The files with the word in them were read, so it could have come from there.
    let read = |extension| {
        let [_, _, whole, part, _] = numbers(&table, RootKind::Mods, extension);
        whole + part
    };
    assert_eq!(["tri", "ctl", "spt"].map(read), [2, 2, 2]);
    let row = [KIND_ROWS, "xml", "menu", "nvdata-menu"];
    // A closing tag with another name is read, as the original reads it (C67), so the open files are whole.
    let menus =
        ["whole", "part", "refused"].map(|column| table.number(RootKind::Mods, row, column));
    assert_eq!(menus, [2, 2, 2]);
}

#[test]
fn the_bytes_that_are_done_add_up_and_the_numbers_are_given_out_on_the_way() {
    use std::sync::atomic::{AtomicU64, Ordering};
    let world = TempDir::new("every-file-progress");
    install(world.path());
    let files = Files::find(&roots(world.path()));
    let done = AtomicU64::new(0);
    let last = std::cell::RefCell::new(Table::default());
    let count = |bytes| {
        done.fetch_add(bytes, Ordering::Relaxed);
    };
    let keep = |sofar: &Table| *last.borrow_mut() = sofar.clone();
    let (_, table) = files.read(count, keep);
    assert_eq!(done.into_inner(), files.bytes());
    // What was given out last is all of it.
    assert_eq!(last.into_inner(), table);
}

#[test]
fn the_particles_of_models_are_counted_by_their_kinds() {
    let world = TempDir::new("every-file-particles");
    install(world.path());
    let data = world.path().join("fnv").join("Data");
    let made = nvdata_testkit::particle::model(34, 0).file;
    write_file(&data, "made/smoke.nif", &made.build());

    let (_, table) = looked_at(world.path());
    let parts = |what, which| table.number(GAME, [PART_ROWS, what, which, ""], "parts");
    for (_, kind) in nvdata_testkit::particle::SYSTEMS {
        assert_eq!(parts("a system of particles", kind), 1, "{kind}");
    }
    let modifier = "a modifier of particles";
    assert_eq!(parts(modifier, "NiPSysBoxEmitter"), 1);
    // The second system has one more.
    assert_eq!(parts(modifier, "NiPSysMeshUpdateModifier"), 2);
    assert_eq!(parts("a controller of particles", "NiPSysUpdateCtlr"), 3);
    let order = "the order of the modifiers (C11)";
    assert_eq!(parts(order, "from the lowest to the highest"), 3);
    let pictures = "the pictures of a system (C8)";
    // The numbers of the testkit are far above 1.
    let outside = "several, not all of them numbers from 0 to 1";
    assert_eq!(parts(pictures, outside), 3);
    let angles = "the angles of an emitter (C31)";
    assert_eq!(parts(angles, "beyond one turn"), 5);
    let listed = "a system in a list of systems (C7)";
    assert_eq!(parts(listed, "it is a child too"), 3);
    // Nothing of it is left out, and no reader says that it does not know a system.
    for why in [
        "no reader knows the type",
        "no reader asks for it",
        "it makes a part move",
        "it says how something looks or moves, and is damaged",
    ] {
        for kind in made.kinds() {
            // The table takes only texts of the program.
            let kind: &'static str = kind.leak();
            let row = [LEFT_OUT_ROWS, kind, why, "nif"];
            assert_eq!(table.number(GAME, row, "times"), 0, "{kind}: {why}");
        }
    }
}

#[test]
fn what_moves_in_the_wind_is_counted_and_of_a_name_only_our_own_word_is_said() {
    let world = TempDir::new("every-file-wind");
    let data = world.path().join("fnv").join("Data");
    // A sheet that hangs, and nothing in the file says what it is.
    let sheet = Model {
        parts: vec![ModelPart {
            positions: vec![[0.0; 3], [70.0, 0.0, 0.0], [70.0, 0.0, 50.0]],
            double_sided: true,
            ..triangle()
        }],
        left_out: Vec::new(),
    };
    let sheet = sheet.to_file().unwrap().write().unwrap();
    // The name counts in a folder and in an archive, and that of the folder counts nowhere.
    write_file(&data, "meshes/made/PlantedFlag01.nif", &sheet);
    write_file(&data, "meshes/flags/planted.nif", &sheet);
    let archive = BsaBuilder::new().file("meshes\\made\\plantedflag02.nif", &sheet);
    write_file(&data, "made.bsa", &archive.build());

    let (_, table) = looked_at(world.path());
    let models = |what, which| table.number(GAME, [PART_ROWS, what, which, ""], "files");
    assert_eq!(models("what moves in the wind", "cloth"), 2);
    assert_eq!(models("what moves in the wind", "still"), 1);
    let why = "why it does or does not";
    assert_eq!(models(why, "a word in a name says so"), 2);
    assert_eq!(models(why, "nothing in its file says that it moves"), 1);
    assert_eq!(models("a word in a name", "flag"), 2);
    let text = table.text().to_lowercase();
    assert!(!text.contains("planted"), "{text}");
}
