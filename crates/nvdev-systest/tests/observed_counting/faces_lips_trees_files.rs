// SPDX-License-Identifier: GPL-3.0-only
//! What `game_data_observed_faces_lips_and_trees.rs` does with each file that it finds, and what it makes of all of
//! them. The tests of `observed_faces_lips_and_trees_synthetic.rs` run the same code on made-up archives.
//!
//! An archive or a file in it that cannot be read is a failure with its reason. None is left out without a word.

use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::BufReader;

use nvdata_bsa::lod_error::Error;
use nvdata_bsa::lod_reader::Archive;
use nvdata_testkit::game_data::{Findings, RootKind, Source, guarded};

use crate::counting::{self, Lips, Table, Vertices};

/// Floor: the fewest archives that the lane must read of each game. The games without their add-ons have fewer than ten,
/// so this is a low number. It only keeps an empty or a wrong folder from passing.
pub const FLOOR_ARCHIVES: usize = 5;
/// The most bytes that one file may have.
const LARGEST_FILE: u64 = 256 * 1024 * 1024;
/// The most files of lips that are read from one archive.
const LIPS_OF_AN_ARCHIVE: usize = 2000;

pub const FACES: [&str; 4] = ["egm", "egt", "tri", "ctl"];

fn told(findings: &mut Findings, source: &Source, table: Table) {
    let root = source.root.label();
    for (key, count) in table {
        findings.count(&format!("{root}.{key}"), count);
    }
}

/// The class of a refusal: a fixed word.
fn refusal(error: &Error) -> &'static str {
    match error {
        Error::NotAnArchive => "no_archive",
        Error::UnsupportedVersion(_) => "version",
        Error::Unsupported(_) => "unsupported",
        Error::Truncated { .. } => "truncated",
        Error::Malformed(_) => "malformed",
        Error::TooLarge { .. } => "too_large",
        Error::Decompress => "decompress",
        Error::Io(_) => "io",
    }
}

/// A way to read one file of an archive.
type Extract<'a> = &'a mut dyn FnMut() -> Result<Vec<u8>, Error>;

/// Opens an archive and hands over its entries as the name without its ending, the ending in small letters and a way to
/// read it. It counts as checked, and nothing else does. False when it cannot be opened, which is a failure then.
fn entries(
    findings: &mut Findings,
    source: &Source,
    mut each: impl FnMut(&mut Findings, &str, &str, Extract<'_>),
) -> bool {
    let opened = File::open(&source.path).map_err(|why| Error::Io(why.kind()));
    let opened = opened.and_then(|file| {
        let mut reader = BufReader::new(file);
        Ok((Archive::open(&mut reader)?, reader))
    });
    let (archive, mut reader) = match opened {
        Ok(opened) => opened,
        Err(why) => {
            let why = refusal(&why);
            findings.fail(&format!("archive.refused.{why}"), source, source.len());
            return false;
        }
    };
    for entry in archive.entries() {
        if let Some((stem, kind)) = entry.path().rsplit_once('.') {
            each(findings, stem, &kind.to_ascii_lowercase(), &mut || {
                archive.extract(&mut reader, entry, LARGEST_FILE)
            });
        }
    }
    true
}

/// The bytes of one file of an archive. None when it cannot be read, which is a failure then.
fn extracted(
    findings: &mut Findings,
    source: &Source,
    kind: &str,
    extract: Extract<'_>,
) -> Option<Vec<u8>> {
    let read = extract();
    let said = |why| format!("{kind}.not_extracted.{}", refusal(&why));
    read.map_err(|why| findings.fail(&said(why), source, source.len()))
        .ok()
}

fn read_one(
    findings: &mut Findings,
    source: &Source,
    kind: &str,
    data: &[u8],
    table: &mut Table,
) -> Vertices {
    if kind == "spt" {
        if let Err(why) = counting::tree(data, table) {
            findings.fail(&format!("spt.refused.{why}"), source, data.len());
        }
        return None;
    }
    counting::face(kind, data, table).unwrap_or_else(|why| {
        findings.fail(&format!("{kind}.refused.{why}"), source, data.len());
        None
    })
}

fn is_stub(findings: &mut Findings, source: &Source) -> bool {
    // Folders of mods have some: `game-data-expected.tsv` of `nvdata-testkit` says how many there were. Nothing is in them.
    let stub = source.root == RootKind::Mods && source.is_empty();
    if stub {
        findings.count("mods.archive.of_no_bytes", 1);
    }
    stub
}

/// Reads the faces and trees of an archive, or one that is loose.
pub fn faces_and_trees(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "faces_and_trees", source, |findings| {
        let mut table = Table::new();
        let kind = source.extension();
        if kind != "bsa" {
            table.insert(format!("{kind}.loose"), 1);
            if source.len() > LARGEST_FILE {
                findings.fail(&format!("{kind}.too_large"), source, source.len());
            } else if let Ok(data) = std::fs::read(&source.path) {
                read_one(findings, source, &kind, &data, &mut table);
            } else {
                findings.fail(&format!("{kind}.not_opened"), source, source.len());
            }
            return told(findings, source, table);
        }
        if is_stub(findings, source) {
            return;
        }
        // How many vertices the shapes and the mesh of one head have.
        let mut heads: HashMap<String, [Vertices; 2]> = HashMap::new();
        let opened = entries(findings, source, |findings, stem, kind, extract| {
            if kind != "spt" && !FACES.contains(&kind) {
                return;
            }
            let Some(data) = extracted(findings, source, kind, extract) else {
                return;
            };
            let vertices = read_one(findings, source, kind, &data, &mut table);
            if vertices.is_some() {
                let head = heads.entry(stem.to_ascii_lowercase()).or_default();
                head[usize::from(kind == "tri")] = vertices;
            }
        });
        if opened {
            findings.checked(source.root);
        }
        for [shapes, mesh] in heads.into_values() {
            if let (Some(shapes), Some(mesh)) = (shapes, mesh) {
                let same = if shapes == mesh { "as_many" } else { "other" };
                *table.entry(format!("head.vertices.{same}")).or_insert(0) += 1;
            }
        }
        told(findings, source, table);
    });
    findings
}

/// Reads the lips of an archive with the voices beside them.
pub fn lips(source: &Source) -> (Findings, Vec<Lips>) {
    let mut findings = Findings::new();
    let mut all = Vec::new();
    guarded(&mut findings, "lips", source, |findings| {
        if is_stub(findings, source) {
            return;
        }
        // Lips and voices by their path without the ending.
        let mut pairs: BTreeMap<String, (Option<Lips>, Option<u64>)> = BTreeMap::new();
        let opened = entries(findings, source, |_, stem, kind, _| {
            if kind == "lip" && pairs.len() < LIPS_OF_AN_ARCHIVE {
                pairs.insert(stem.to_ascii_lowercase(), (None, None));
            }
        });
        if opened {
            findings.checked(source.root);
        }
        if pairs.is_empty() {
            return;
        }
        let mut table = Table::new();
        entries(findings, source, |findings, stem, kind, extract| {
            let Some(pair) = pairs.get_mut(&stem.to_ascii_lowercase()) else {
                return;
            };
            if kind != "lip" && kind != "ogg" {
                return;
            }
            let Some(data) = extracted(findings, source, kind, extract) else {
                return;
            };
            if kind == "lip" {
                pair.0 = Some(counting::lips(&data));
            } else {
                pair.1 = counting::milliseconds(&data);
                let known = if pair.1.is_some() {
                    "known"
                } else {
                    "not_known"
                };
                *table.entry(format!("ogg.length.{known}")).or_insert(0) += 1;
            }
        });
        told(findings, source, table);
        let files = pairs.into_values();
        all = files
            .filter_map(|(lips, voice)| Some(lips?.beside(voice)))
            .collect();
    });
    (findings, all)
}

/// Whether enough archives of Fallout 3 were read, when it is there. `any` stands for the root in the report. That of the
/// game itself is looked at by [`Findings::finish`].
pub fn enough_of_fallout3(findings: &mut Findings, is_there: bool, any: &Source) {
    let read = findings.checked_in(RootKind::Fallout3);
    if is_there && read < FLOOR_ARCHIVES {
        findings.fail("observed.too_few_archives.fo3", any, read);
    }
}

/// What the requests expect of the files of the two games. Mods may do as they like.
pub fn expected_of_faces_and_trees(findings: &mut Findings, any: &Source) {
    for kind in ["egm", "egt", "tri"] {
        if findings.counted(&format!("game.{kind}.read")) == 0 {
            findings.fail("observed.no_file_read", any, kind);
        }
    }
    for root in ["game", "fo3"] {
        let of = |key: &str| findings.counted(&format!("{root}.{key}"));
        let not =
            |kind: &str, key: &str| of(&format!("{kind}.read")) - of(&format!("{kind}.{key}"));
        let behind = FACES.map(|kind| not(kind, "behind_the_end.none"));
        let others = [
            ("behind_the_end", behind.into_iter().sum()),
            ("egm.symmetric", not("egm", "symmetric.50")),
            ("egm.asymmetric", not("egm", "asymmetric.30")),
            ("egt.symmetric", not("egt", "symmetric.50")),
            ("head.vertices", of("head.vertices.other")),
            ("spt.leaf_mesh", of("spt.leaf_mesh.corners.not_there")),
            (
                "spt.curve",
                of("spt.curve.only_points") + of("spt.curve.neither"),
            ),
        ];
        for (what, count) in others.into_iter().filter(|(_, count)| *count > 0) {
            findings.fail(&format!("observed.refuted.{what}"), any, count);
        }
    }
}
