// SPDX-License-Identifier: GPL-3.0-only
//! Test level T1 for `game_data_observed_faces_lips_and_trees.rs`: the functions that the game-data lane runs on the
//! player's files, run on bytes and archives built here. No game file is read.

use std::path::Path;

use nvdata_face::Moves;
use nvdata_face::ctl::{Controls, Layout, Modes, PEOPLES, Usual, WAYS, Way};
use nvdata_face::egm::Shapes;
use nvdata_face::egt::{Colours, Shade};
use nvdata_face::tri::{Expression, FaceMesh, NamedVertex};
use nvdata_testkit::game_data::{Findings, RootKind, Source};
use nvdata_testkit::lod_bsa::BsaBuilder;
use nvdata_testkit::tempdir::{TempDir, write_file};
use nvdata_tree::section::{Section, Value, write};

#[path = "observed_counting/faces_lips_trees.rs"]
mod counting;
#[path = "observed_counting/faces_lips_trees_files.rs"]
mod files;

use counting::{Lips, Table, face, lips, milliseconds, summary, tree};

fn shapes(symmetric: usize, asymmetric: usize) -> Shapes {
    Shapes {
        basis: 77,
        symmetric: vec![Moves::default(); symmetric],
        asymmetric: vec![Moves::default(); asymmetric],
        ..Shapes::default()
    }
}

fn table_of<const N: usize>(expected: [(&str, u64); N]) -> Table {
    expected.map(|(key, count)| (key.to_owned(), count)).into()
}

#[test]
fn faces_are_counted_by_what_is_in_them_and_no_name_of_a_file_is_told() {
    let mut table = Table::new();
    let mut file = shapes(50, 30).write().unwrap();
    assert_eq!(face("egm", &file, &mut table), Ok(Some(0)));
    file.push(0);
    assert_eq!(face("egm", &file, &mut table), Ok(Some(0)));
    assert_eq!(face("egt", &file, &mut table), Err("bad_magic"));
    let expression = |name: &str| Expression {
        name: name.to_owned(),
        moves: Moves::default(),
    };
    let mesh = FaceMesh {
        named_vertices: vec![NamedVertex::new(3, "MadeTip")],
        expressions: vec![expression("Aah"), expression("MadeUp")],
        ..FaceMesh::default()
    };
    let file = mesh.write().unwrap();
    assert_eq!(face("tri", &file, &mut table), Ok(Some(0)));
    let expected = [
        ("egm.asymmetric.30", 2),
        ("egm.basis.77", 2),
        ("egm.behind_the_end.none", 1),
        ("egm.behind_the_end.up_to_16_bytes", 1),
        ("egm.read", 2),
        ("egm.symmetric.50", 2),
        ("tri.behind_the_end.none", 1),
        ("tri.expression.Aah", 1),
        ("tri.expression.other", 1),
        ("tri.named_vertex.not_there", 1),
        ("tri.read", 1),
    ];
    assert_eq!(table, table_of(expected));
}

#[test]
fn the_layout_of_the_controls_is_told() {
    let mut controls = Controls {
        shape_basis: 77,
        modes: Modes {
            shape: 1,
            ..Modes::default()
        },
        age_and_sex: vec![Default::default(); PEOPLES],
        ways: vec![Way::default(); WAYS],
        usual: vec![Usual::default(); PEOPLES],
        ..Controls::default()
    };
    for reading in controls.age_and_sex.as_flattened_mut() {
        reading.shape = vec![0.5];
    }
    for way in &mut controls.ways {
        way.shape = vec![0.5];
    }
    for usual in &mut controls.usual {
        (usual.both.mean, usual.both.columns) = (vec![0.5], vec![0.5]);
        usual.shape = vec![0.5];
    }
    let mut table = Table::new();
    let file = controls.write().unwrap();
    assert_eq!(face("ctl", &file, &mut table), Ok(None));
    let spread = controls.usual[0].both.clone();
    controls.layout = Layout::Newer([spread.clone(), spread]);
    let file = controls.write().unwrap();
    assert_eq!(face("ctl", &file, &mut table), Ok(None));
    let expected = [
        ("ctl.asymmetric.0", 2),
        ("ctl.basis.77", 2),
        ("ctl.behind_the_end.none", 2),
        ("ctl.layout.newer", 1),
        ("ctl.layout.older", 1),
        ("ctl.read", 2),
        ("ctl.symmetric.1", 2),
    ];
    assert_eq!(table, table_of(expected));
}

fn source(root: RootKind, folder: &Path, name: &str, bytes: &[u8]) -> Source {
    write_file(folder, name, bytes);
    let path = folder.join(name);
    Source { root, path }
}

fn kinds(findings: &Findings) -> Vec<&str> {
    let failures = findings.failures().iter();
    failures.map(|failure| failure.kind.as_str()).collect()
}

/// An archive with a head whose shapes have as many vertices as its mesh, and a picture of skin with one asymmetric mode.
fn archive() -> BsaBuilder {
    let colours = Colours {
        symmetric: vec![Shade::default(); 50],
        asymmetric: vec![Shade::default()],
        ..Colours::default()
    };
    BsaBuilder::new()
        .file("made\\head.egm", &shapes(50, 30).write().unwrap())
        .file("made\\head.egt", &colours.write().unwrap())
        .file("made\\head.tri", &FaceMesh::default().write().unwrap())
        .file("made\\other.txt", b"made up")
}

#[test]
fn an_archive_is_read_and_what_it_holds_is_as_expected() {
    let temp = TempDir::new("faces");
    let archive = archive().build();
    let source = source(RootKind::Game, temp.path(), "Made.BSA", &archive);
    let mut findings = files::faces_and_trees(&source);
    assert_eq!(findings.counted("game.head.vertices.as_many"), 1);
    assert_eq!(findings.counted("game.egt.asymmetric.1"), 1);
    assert_eq!(findings.checked_in(RootKind::Game), 1);
    files::expected_of_faces_and_trees(&mut findings, &source);
    assert_eq!(kinds(&findings), [""; 0]);
}

#[test]
fn what_is_not_as_expected_is_a_failure() {
    let temp = TempDir::new("faces");
    let archive = BsaBuilder::new()
        .file("made\\head.egm", &shapes(49, 31).write().unwrap())
        .file("made\\head.egt", &Colours::default().write().unwrap())
        .build();
    let source = source(RootKind::Game, temp.path(), "made.bsa", &archive);
    let mut findings = files::faces_and_trees(&source);
    files::expected_of_faces_and_trees(&mut findings, &source);
    let expected = [
        "observed.no_file_read",
        "observed.refuted.egm.symmetric",
        "observed.refuted.egm.asymmetric",
        "observed.refuted.egt.symmetric",
    ];
    assert_eq!(kinds(&findings), expected);
}

/// Loose files go to the reader of their kind also when their ending is in capital letters, and are no archives.
#[test]
fn loose_files_are_read_and_do_not_count_as_archives() {
    let temp = TempDir::new("faces");
    let mut findings = Findings::new();
    let shapes = shapes(50, 30).write().unwrap();
    for (name, bytes) in [("HEAD.EGM", &shapes[..]), ("MADE.SPT", b"made up")] {
        let source = source(RootKind::Game, temp.path(), name, bytes);
        findings.merge(files::faces_and_trees(&source));
    }
    assert_eq!(findings.counted("game.egm.read"), 1);
    assert_eq!(findings.counted("game.egm.loose"), 1);
    assert_eq!(kinds(&findings), ["spt.refused.bad_magic"]);
    assert_eq!(findings.checked_in(RootKind::Game), 0);
}

#[test]
fn an_archive_or_a_file_in_it_that_cannot_be_read_is_a_failure() {
    let temp = TempDir::new("faces");
    let game = |name: &str, bytes: &[u8]| source(RootKind::Game, temp.path(), name, bytes);
    let none = game("none.bsa", &[7; 64]);
    let refused = ["archive.refused.no_archive"];
    let findings = files::faces_and_trees(&none);
    assert_eq!(kinds(&findings), refused);
    assert_eq!(findings.checked_in(RootKind::Game), 0);
    let (findings, _) = files::lips(&none);
    assert_eq!(kinds(&findings), refused);
    assert_eq!(findings.checked_in(RootKind::Game), 0);

    // The last file is packed, and its last bytes are others than they were.
    let damaged = |builder: BsaBuilder, name: &str| {
        let mut archive = builder.compressed().build();
        let end = archive.len() - 8;
        archive[end..].fill(0x55);
        game(name, &archive)
    };
    let last = archive().file("made\\last.egm", &shapes(1, 1).write().unwrap());
    let findings = files::faces_and_trees(&damaged(last, "face.bsa"));
    assert_eq!(kinds(&findings), ["egm.not_extracted.decompress"]);
    assert_eq!(findings.counted("game.egm.read"), 1);
    let lips = BsaBuilder::new().file("made\\one.lip", b"made up");
    let (findings, all) = files::lips(&damaged(lips.clone(), "lip.bsa"));
    assert_eq!(kinds(&findings), ["lip.not_extracted.decompress"]);
    assert_eq!(all, []);
    let voice = lips.file("made\\one.ogg", b"made up");
    let (findings, all) = files::lips(&damaged(voice.clone(), "ogg.bsa"));
    assert_eq!(kinds(&findings), ["ogg.not_extracted.decompress"]);
    assert_eq!(all.len(), 1);
    let (findings, _) = files::lips(&game("whole.bsa", &voice.build()));
    assert_eq!(kinds(&findings), [""; 0]);
    assert_eq!(findings.counted("game.ogg.length.not_known"), 1);

    // Only a mod may have an archive without a byte.
    let stub = files::faces_and_trees(&game("stub.bsa", b""));
    assert_eq!(kinds(&stub), ["archive.refused.truncated"]);
    let stub = source(RootKind::Mods, temp.path(), "stub.bsa", b"");
    let findings = files::faces_and_trees(&stub);
    assert_eq!(kinds(&findings), [""; 0]);
    assert_eq!(findings.counted("mods.archive.of_no_bytes"), 1);
}

#[test]
fn each_game_must_have_a_few_archives() {
    let temp = TempDir::new("faces");
    let any = source(RootKind::Game, temp.path(), "any.bsa", b"");
    let with = |archives: usize, is_there: bool| {
        let mut findings = Findings::new();
        for _ in 0..archives {
            findings.checked(RootKind::Fallout3);
        }
        files::enough_of_fallout3(&mut findings, is_there, &any);
        findings.failures().len()
    };
    let floor = files::FLOOR_ARCHIVES;
    assert_eq!((with(floor, true), with(floor - 1, true)), (0, 1));
    assert_eq!(with(0, false), 0);
    let none = Findings::new().verdict(floor, &std::collections::BTreeMap::new());
    assert!(!none.passed(), "the game itself is always there");
}

#[test]
fn a_tree_that_is_refused_says_which_section_it_is_about() {
    let first = |inside| Section {
        number: 1000,
        value: Value::Text(b"__IdvSpt_02_".to_vec()),
        inside,
        at: 0,
    };
    let curve = |text: &str| Section {
        number: 2000,
        value: Value::Text(text.as_bytes().to_vec()),
        ..Section::default()
    };
    let mut file = write(&[first(vec![
        curve("BezierSpline 1 1 0 { 1 0 0 1 0 1 }"),
        curve("BezierSpline 1 1 0 { 0 0 1 0 1 }"),
    ])])
    .unwrap();
    let mut table = Table::new();
    assert_eq!(tree(&file, &mut table).unwrap_err(), "missing.1002.in.1000");
    assert_eq!(table["spt.sections_read"], 1);
    assert_eq!(table["spt.curve.one_number_and_points"], 1);
    assert_eq!(table["spt.curve.only_points"], 1);
    assert_eq!(table["spt.curve.words_in_front.3"], 2);
    file.extend_from_slice(&1099_u32.to_le_bytes());
    let said = tree(&file, &mut table).unwrap_err();
    assert_eq!(said, "unknown.1099.after.1001");
    let end = file.len() - 4;
    file[end..].copy_from_slice(b"made");
    let said = tree(&file, &mut table).unwrap_err();
    assert_eq!(said, "unknown.no_section.after.1001");
}

/// A page of a voice: what it is (4 for the last), its place and what is inside.
fn page(kind: u8, place: u64, inside: &[u8]) -> Vec<u8> {
    let mut page = vec![b'O', b'g', b'g', b'S', 0, kind];
    page.extend_from_slice(&place.to_le_bytes());
    page.extend_from_slice(&[0; 12]);
    let sizes: Vec<u8> = inside
        .chunks(255)
        .map(|part| u8::try_from(part.len()).unwrap())
        .collect();
    page.push(u8::try_from(sizes.len()).unwrap());
    page.extend(sizes);
    page.extend_from_slice(inside);
    page
}

#[test]
fn the_length_of_a_voice_is_the_place_of_its_last_page() {
    let mut start = b"\x01vorbis\0\0\0\0\x01".to_vec();
    start.extend_from_slice(&44_100_u32.to_le_bytes());
    let first = page(2, 0, &start);
    // The sound may have the letters of a page in it, and a page in which no piece of it ends has no place.
    let sound = [&b"OggS\0\0"[..], &[9; 600]].concat();
    let file = [
        first.clone(),
        page(0, 66_150, &sound),
        page(0, u64::MAX, &sound),
    ]
    .concat();
    assert_eq!(milliseconds(&file), Some(1500));
    let last = page(4, 88_200, &sound);
    let more = [&file[..], &last, b"something else"].concat();
    assert_eq!(milliseconds(&more), Some(2000));
    // Where a page should start there is something else, or the file ends in one.
    let wrong = [&file[..], b"something else that is no page at all"].concat();
    assert_eq!(milliseconds(&wrong), None);
    for end in [20, first.len() + 1, file.len() - 1] {
        assert_eq!(milliseconds(&file[..end]), None, "{end}");
    }
    assert_eq!(milliseconds(b"made up"), None);
    assert_eq!(milliseconds(&page(2, 0, b"\x01theora")), None);
}

/// Records of 8 bytes of which every other one has another byte at its start, in one part of the file.
#[test]
fn the_smallest_distance_near_the_best_is_the_size_of_a_record() {
    let told = |other: usize| {
        let mut file: Vec<u8> = (0..4096_u32)
            .map(|at| (at % 8 * 31 + 1).to_le_bytes()[0])
            .collect();
        for record in file.chunks_mut(16).take(other) {
            record[0] = 200;
        }
        let mut table = Table::new();
        summary(&[lips(&file)], &mut table);
        table
            .into_keys()
            .find(|key| key.starts_with("lip.stride."))
            .unwrap()
    };
    // At 8 the share is 98 in the first and 88 in the second, at 16 it is 100 or near it in both.
    assert_eq!(told(40), "lip.stride.8");
    assert_eq!(told(256), "lip.stride.16");
    let mut noise = 1_u32;
    let noise: Vec<u8> = std::iter::repeat_with(|| {
        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        noise.to_be_bytes()[0]
    })
    .take(4096)
    .collect();
    let without: Lips = lips(&noise);
    let mut table = Table::new();
    summary(&[without, lips(&[1; 40])], &mut table);
    assert_eq!(table["lip.stride.none"], 2);
}

/// Made-up lips: 12 bytes, then a record of 8 bytes for every 40 milliseconds.
#[test]
fn records_of_one_size_and_a_length_that_follows_the_time_are_found() {
    let made = |records: u16| {
        let mut file = 1_u32.to_le_bytes().to_vec();
        file.extend_from_slice(&(8 * u32::from(records) + 8).to_le_bytes());
        file.extend_from_slice(&(40 * u32::from(records)).to_le_bytes());
        for record in 0..records {
            let [low, high] = (record * 37 + 1).to_le_bytes();
            file.extend_from_slice(&[200, 100, low, 50, high, low ^ 0x5a, 25, 12]);
        }
        lips(&file).beside(Some(40 * u64::from(records)))
    };
    let mut table = Table::new();
    summary(&[made(50), made(75), made(200)], &mut table);
    let of = |key: &str| table[&format!("lip.{key}")];
    assert_eq!(
        (of("files"), of("with_a_voice"), of("length_mod_4.0")),
        (3, 3, 3)
    );
    assert_eq!(of("stride.8"), 3);
    assert_eq!(of("word_at_0.as_in_the_first_file"), 3);
    assert_eq!(of("word_at_4.the_length_or_up_to_32_less"), 3);
    assert_eq!(of("word_at_8.near_the_milliseconds"), 3);
    assert_eq!(of("word_at_8.as_in_the_first_file"), 1);
    assert_eq!(of("line.bytes_for_a_second"), 200);
    assert_eq!(of("line.bytes_at_no_time"), 12);
    assert_eq!(of("line.within_16_bytes"), 3);
}
