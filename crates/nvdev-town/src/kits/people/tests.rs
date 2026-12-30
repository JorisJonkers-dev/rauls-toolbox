// SPDX-License-Identifier: GPL-3.0-only

//! What holds for the kit with the stand-in, and for the model itself when somebody asks for it.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_dds::Texture;
use nvdata_face::egm::Shapes;
use nvdata_face::egt::Colours;
use nvdata_nif::figure::Figure;
use nvdata_nif::model::{LeftOut, Why};
use nvdata_nif::motion::Motion;
use nvdata_testkit::plugin_file::RecordSpec;

use super::*;
use crate::kit::{Face, problems};
use crate::kits::clothes;

#[test]
fn the_kit_has_no_problem() {
    assert!(
        cast().source.stands_in,
        "a test never takes what somebody has fetched"
    );
    let found = problems(&[kit()], &With::plain());
    assert!(found.is_empty(), "{found:#?}");
}

/// The readers of the engine take every file, and the two files of a face have as many points as their model.
fn is_read_back(cast: &Cast) {
    let files: BTreeMap<String, Vec<u8>> = files::all(cast).into_iter().collect();
    let mut points: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (path, bytes) in &files {
        if !path.contains(".nif") {
            continue;
        }
        let figure = Figure::read(bytes).unwrap_or_else(|error| panic!("{path}: {error}"));
        // The stand-in is too round for some beards, and then there is nothing to draw.
        let bare = |out: &LeftOut| cast.source.stands_in && out.why == Why::Empty;
        assert!(
            figure.left_out.iter().all(bare),
            "{path}: {:?}",
            figure.left_out
        );
        points.insert(path, vec![0; figure.left_out.len()]);
        for part in &figure.parts {
            let count = part.part.positions.len();
            points.get_mut(path.as_str()).unwrap().push(count);
            let skin = part
                .skin
                .as_ref()
                .unwrap_or_else(|| panic!("{path}: nothing moves it"));
            for (point, bones) in skin.influences(count).iter().enumerate() {
                let sum: f32 = bones.iter().map(|(_, weight)| weight).sum();
                assert!((sum - 1.0).abs() < 1e-3, "{path}: point {point} has {sum}");
            }
            for texture in part.part.textures.iter().filter(|path| !path.is_empty()) {
                assert!(
                    files.contains_key(texture),
                    "{path}: nobody makes {texture}"
                );
            }
        }
    }
    let of = |path: &str, end: &str| points[path.replace(end, ".nif").as_str()].clone();
    for (path, bytes) in &files {
        match path.rsplit_once('.').map(|(_, kind)| kind) {
            Some("egm") => {
                let shapes = Shapes::read(bytes).unwrap_or_else(|error| panic!("{path}: {error}"));
                assert_eq!(
                    [shapes.symmetric.len(), shapes.asymmetric.len()],
                    [50, 30],
                    "{path}"
                );
                let model = if path.ends_with("nohat.egm") {
                    of(path, "nohat.egm")[0]
                } else if path.ends_with("hat.egm") {
                    of(path, "hat.egm")[1]
                } else {
                    of(path, ".egm")[0]
                };
                assert_eq!(shapes.vertices, model, "{path}");
            }
            Some("egt") => {
                let colours =
                    Colours::read(bytes).unwrap_or_else(|error| panic!("{path}: {error}"));
                assert_eq!(colours.symmetric.len(), Face::COLOURS, "{path}");
            }
            Some("kf") => {
                let motion = Motion::read(bytes).unwrap_or_else(|error| panic!("{path}: {error}"));
                assert!(
                    motion.sequences.iter().any(|one| !one.tracks.is_empty()),
                    "{path}: nothing moves"
                );
            }
            Some("dds") => {
                Texture::read(bytes).unwrap_or_else(|error| panic!("{path}: {error}"));
            }
            Some("nif") => {}
            other => panic!("{path}: {other:?} is no kind of file"),
        }
    }
}

#[test]
fn every_file_is_read_back() {
    is_read_back(cast());
}

#[test]
#[ignore = "needs the model of MakeHuman, which `nvdev-town fetch` brings; no test reaches the net"]
fn every_file_of_the_model_itself_is_read_back() {
    let source = source::read(&source::folder()).expect("somebody has fetched the model");
    assert!(!source.stands_in);
    is_read_back(&Cast::new(source));
}

fn number(sub: &[u8]) -> u32 {
    u32::from_le_bytes(sub[..4].try_into().unwrap())
}

#[test]
fn every_person_names_what_there_is() {
    let own = records::all();
    let clothes = clothes::records::all();
    let ids = |sig: &[u8; 4]| -> BTreeSet<u32> {
        let all = own
            .iter()
            .chain(&clothes)
            .filter(|record| record.sig == *sig);
        all.map(|record| record.form_id).collect()
    };
    let there = [b"RACE", b"HAIR", b"EYES", b"HDPT", b"ARMO"].map(ids);
    assert_eq!(there.each_ref().map(BTreeSet::len)[..1], [2]);
    let people: Vec<&RecordSpec> = own.iter().filter(|record| record.sig == *b"NPC_").collect();
    assert_eq!(people.len(), FOLK.len());
    for (person, who) in people.iter().zip(&FOLK) {
        let named = |sig: &[u8; 4]| -> Vec<u32> {
            person
                .subs
                .iter()
                .filter(|sub| sub.sig == *sig)
                .map(|sub| number(&sub.data))
                .collect()
        };
        for (sig, among) in [b"RNAM", b"HNAM", b"ENAM", b"PNAM", b"CNTO"]
            .iter()
            .zip(&there)
        {
            let all = named(sig);
            assert!(!all.is_empty(), "{} has no {sig:?}", who.name);
            assert!(
                all.iter().all(|id| among.contains(id)),
                "{}: {sig:?} {all:x?}",
                who.name
            );
        }
        assert_eq!(named(b"CNTO").len(), who.wears.len());
    }
    // The paths of a record begin below the folder of their kind.
    let files: BTreeSet<String> = files::all(cast())
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    for record in &own {
        for (sig, folder) in [(b"MODL", "meshes"), (b"ICON", "textures")] {
            for sub in record.subs.iter().filter(|sub| sub.sig == *sig) {
                let path = std::str::from_utf8(&sub.data)
                    .unwrap()
                    .trim_end_matches('\0');
                assert!(
                    files.contains(&format!(r"{folder}\{path}")),
                    "nobody makes {path}"
                );
            }
        }
    }
}

/// The face of a race has its own mark: the numbers of a face lie under NAM2, as the layout of a RACE record has them.
#[test]
fn the_face_of_a_race_lies_under_nam2() {
    for record in records::all().iter().filter(|record| record.sig == *b"RACE") {
        let marks: Vec<[u8; 4]> = record.subs.iter().map(|sub| sub.sig).collect();
        let at = marks
            .iter()
            .position(|sig| sig == b"NAM2")
            .unwrap_or_else(|| panic!("the race {:x} has no NAM2", record.form_id));
        assert!(
            marks.iter().position(|sig| sig == b"NAM1").is_some_and(|body| body < at),
            "the NAM2 of the race {:x} comes before its body",
            record.form_id
        );
        let face = [
            *b"MNAM", *b"FGGS", *b"FGGA", *b"FGTS", *b"FNAM", *b"FGGS", *b"FGGA", *b"FGTS",
        ];
        assert_eq!(&marks[at + 1..], &face[..], "the race {:x}", record.form_id);
    }
}

/// The numbers of two faces are the ends of two ways from the middle. One is what somebody sees across a street.
#[test]
fn no_two_faces_are_alike() {
    let faces = FOLK.map(|who| who.face());
    let mut least = (f32::MAX, [""; 2]);
    for (n, one) in faces.iter().enumerate() {
        for (m, other) in faces.iter().enumerate().skip(n + 1) {
            let shapes = one
                .shape
                .iter()
                .zip(&other.shape)
                .chain(one.shape_uneven.iter().zip(&other.shape_uneven));
            let far = shapes.map(|(a, b)| (a - b) * (a - b)).sum::<f32>().sqrt();
            if far < least.0 {
                least = (far, [FOLK[n].name, FOLK[m].name]);
            }
        }
    }
    assert!(least.0 > 1.0, "{least:?}");
}
