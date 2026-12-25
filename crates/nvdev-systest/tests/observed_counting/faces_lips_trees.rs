// SPDX-License-Identifier: GPL-3.0-only
//! The counting of `game_data_observed_faces_lips_and_trees.rs`, on bytes and nothing else. The tests of
//! `observed_faces_lips_and_trees_synthetic.rs` run the same code on made-up bytes.
//!
//! What comes out are counts, lengths and rates under fixed words. Three numbers of a file may be in them: that of a
//! section, which belongs to the format, how many modes there are, and that of the basis, which says which files belong
//! together.

use std::collections::BTreeMap;

use nvdata_face::FaceError;
use nvdata_face::ctl::{Controls, Layout};
use nvdata_face::egm::Shapes;
use nvdata_face::egt::Colours;
use nvdata_face::tri::FaceMesh;
use nvdata_tree::section::{Section, Value};
use nvdata_tree::tree::Tree;
use nvdata_tree::{TreeError, section};

pub type Table = BTreeMap<String, u64>;

fn bump(table: &mut Table, key: String) {
    *table.entry(key).or_insert(0) += 1;
}

/// The names of expressions that the public pages list (claim C9 of `specs/faces/face-files.md`).
const KNOWN_NAMES: [&str; 18] = [
    "Fear", "Surprise", "Aah", "BigAah", "BMP", "ChJSh", "DST", "Eee", "Eh", "FV", "I", "K", "N",
    "Oh", "OohQ", "R", "Th", "W",
];

/// How many vertices the shapes of a file move, or how many a mesh has with those that expressions go to.
pub type Vertices = Option<usize>;

fn trailing(table: &mut Table, kind: &str, bytes: usize) {
    let much = match bytes {
        0 => "none",
        1..=16 => "up_to_16_bytes",
        _ => "more",
    };
    bump(table, format!("{kind}.behind_the_end.{much}"));
}

fn there(is_there: bool) -> &'static str {
    if is_there { "there" } else { "not_there" }
}

/// The class of a refusal: a fixed word.
fn face_refusal(error: &FaceError) -> &'static str {
    match error {
        FaceError::BadMagic { .. } => "bad_magic",
        FaceError::Truncated { .. } => "truncated",
        FaceError::BadCount { .. } => "bad_count",
        FaceError::TooMany { .. } => "too_many",
        FaceError::NotThere { .. } => "not_there",
        FaceError::BadNumber { .. } => "bad_number",
        FaceError::Disagree { .. } => "disagree",
        _ => "other",
    }
}

/// Reads a file of a face by its extension.
///
/// # Errors
/// The class of the refusal.
pub fn face(kind: &str, data: &[u8], table: &mut Table) -> Result<Vertices, &'static str> {
    let modes = |table: &mut Table, symmetric: usize, asymmetric: usize| {
        bump(table, format!("{kind}.symmetric.{symmetric}"));
        bump(table, format!("{kind}.asymmetric.{asymmetric}"));
    };
    let basis = |table: &mut Table, basis: u32| bump(table, format!("{kind}.basis.{basis}"));
    let refused = |error: FaceError| face_refusal(&error);
    let (behind, vertices) = match kind {
        "egm" => {
            let shapes = Shapes::read(data).map_err(refused)?;
            modes(table, shapes.symmetric.len(), shapes.asymmetric.len());
            basis(table, shapes.basis);
            (shapes.trailing, Some(shapes.vertices))
        }
        "egt" => {
            let colours = Colours::read(data).map_err(refused)?;
            modes(table, colours.symmetric.len(), colours.asymmetric.len());
            basis(table, colours.basis);
            (colours.trailing, None)
        }
        "ctl" => {
            let controls = Controls::read(data).map_err(refused)?;
            let counts = controls.modes;
            modes(table, counts.shape, counts.shape_sides);
            basis(table, controls.shape_basis);
            let layout = match controls.layout {
                Layout::Older => "older",
                Layout::Newer(_) => "newer",
            };
            bump(table, format!("{kind}.layout.{layout}"));
            (controls.trailing, None)
        }
        _ => {
            let mesh = FaceMesh::read(data).map_err(refused)?;
            for one in &mesh.expressions {
                let name = KNOWN_NAMES.iter().find(|name| **name == one.name);
                let name = name.map_or("other", |name| name);
                bump(table, format!("{kind}.expression.{name}"));
            }
            for named in &mesh.named_vertices {
                let there = there(mesh.place_of(named).is_some());
                bump(table, format!("{kind}.named_vertex.{there}"));
            }
            let moved = mesh.targets.iter().map(|target| target.vertices.len());
            (
                mesh.trailing,
                Some(mesh.vertices.len() + moved.sum::<usize>()),
            )
        }
    };
    bump(table, format!("{kind}.read"));
    trailing(table, kind, behind);
    Ok(vertices)
}

/// The number of a section, or a word when it cannot be one.
fn section_name(number: u32) -> String {
    if (1000..100_000).contains(&number) {
        number.to_string()
    } else {
        "no_section".to_owned()
    }
}

/// Reads the file of a tree.
///
/// # Errors
/// The class of the refusal, with the sections that it is about.
pub fn tree(data: &[u8], table: &mut Table) -> Result<(), String> {
    let refused = |error: TreeError| match error {
        TreeError::BadMagic => "bad_magic".to_owned(),
        TreeError::Truncated { .. } => "truncated".to_owned(),
        TreeError::BadCount { .. } => "bad_count".to_owned(),
        TreeError::UnknownSection { number, after, .. } => {
            format!("unknown.{}.after.{after}", section_name(number))
        }
        TreeError::WrongEnd { number, .. } => format!("wrong_end.{number}"),
        TreeError::NotClosed { number, .. } => format!("not_closed.{number}"),
        TreeError::Missing { number, block, .. } => format!("missing.{number}.in.{block}"),
        TreeError::Disagree { number, .. } => format!("disagree.{number}"),
        TreeError::BadNumber { number, .. } => format!("bad_number.{number}"),
        TreeError::BadCurve { number, .. } => format!("bad_curve.{number}"),
        _ => "other".to_owned(),
    };
    let sections = section::read(data).map_err(refused)?;
    bump(table, "spt.sections_read".to_owned());
    curves(&sections, table);
    let tree = Tree::of(sections).map_err(refused)?;
    bump(table, "spt.read".to_owned());
    for one in &tree.left_out {
        bump(table, format!("spt.left_out.{}", one.number));
    }
    for mesh in tree.parts.leaf_meshes.iter().flat_map(|all| &all.list) {
        let there = there(mesh.triangles().is_some());
        bump(table, format!("spt.leaf_mesh.corners.{there}"));
    }
    Ok(())
}

/// Whether a curve has the number of its points in front of them (claim C7 of `specs/trees/tree-files.md`), and how many
/// words stand between its name and the points (C6).
fn curves(sections: &[Section], table: &mut Table) {
    for one in sections {
        curves(&one.inside, table);
        let Value::Text(text) = &one.value else {
            continue;
        };
        let text = String::from_utf8_lossy(text);
        let Some((front, points)) = text.split_once('{') else {
            continue;
        };
        let Some(front) = front.trim_start().strip_prefix("BezierSpline") else {
            continue;
        };
        let words = front.split_whitespace().count();
        bump(table, format!("spt.curve.words_in_front.{words}"));
        let numbers = points.split_whitespace().take_while(|word| *word != "}");
        let form = match numbers.count() % 5 {
            0 => "only_points",
            1 => "one_number_and_points",
            _ => "neither",
        };
        bump(table, format!("spt.curve.{form}"));
    }
}

/// How long the sound of an Ogg Vorbis file is: the place of its last page, by the rate in its first. The pages are gone
/// through one by one, because the sound in them may have the four letters that a page starts with. None when a page is
/// not where the one before it ends. [documented] RFC 3533, section 6, and the Vorbis I specification, section 4.2.
pub fn milliseconds(ogg: &[u8]) -> Option<u64> {
    /// Set in the page that ends the sound.
    const LAST: u8 = 4;
    let (mut rest, mut rate, mut place) = (ogg, None, None);
    while !rest.is_empty() {
        let (head, behind) = rest.split_at_checked(27)?;
        if !head.starts_with(b"OggS") {
            return None;
        }
        let (sizes, behind) = behind.split_at_checked(usize::from(head[26]))?;
        let size = sizes.iter().map(|size| usize::from(*size)).sum();
        let (inside, behind) = behind.split_at_checked(size)?;
        if rate.is_none() {
            // The version and how many sounds there are at once stand in front of the rate.
            let start = inside.strip_prefix(b"\x01vorbis")?;
            rate = Some(u32::from_le_bytes(start.get(5..9)?.try_into().ok()?));
        }
        // A page in which no piece of the sound ends has no place.
        let here = u64::from_le_bytes(head[6..14].try_into().ok()?);
        place = if here == u64::MAX { place } else { Some(here) };
        if head[5] & LAST != 0 {
            break;
        }
        rest = behind;
    }
    place?.checked_mul(1000)?.checked_div(u64::from(rate?))
}

/// How many words at the start of a file of lips are looked at.
const WORDS: usize = 5;

/// What is counted of one file of lips.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lips {
    pub length: u64,
    /// How long the voice beside it is.
    pub voice: Option<u64>,
    /// The first words. They are compared and never told.
    words: [Option<u32>; WORDS],
    stride: Option<usize>,
}

impl Lips {
    /// The same with the length of the voice beside it.
    pub fn beside(self, voice: Option<u64>) -> Self {
        Self { voice, ..self }
    }
}

/// What a file of lips has by itself, without its voice.
pub fn lips(data: &[u8]) -> Lips {
    let mut words = data.as_chunks::<4>().0.iter();
    Lips {
        length: data.len() as u64,
        voice: None,
        words: [(); WORDS].map(|()| words.next().map(|word| u32::from_le_bytes(*word))),
        stride: stride(data),
    }
}

/// How far apart two bytes may be that are compared.
const LARGEST_STRIDE: usize = 132;
/// A distance with fewer pairs says nothing.
const FEWEST_PAIRS: u32 = 64;

/// The distance at which the bytes of a file are most like themselves, by the rule of the request `lip-record-size`: the
/// smallest one within 3 points of the best share, when the best is 10 points or more above the mean of all.
fn stride(data: &[u8]) -> Option<usize> {
    let data = &data[..data.len().min(4096)];
    let share = |by: usize| {
        let pairs = data.iter().zip(data.get(by..)?);
        let pairs = pairs.filter(|(one, other)| **one != 0 || **other != 0);
        let (same, all) = pairs.fold((0_u32, 0_u32), |(same, all), (one, other)| {
            (same + u32::from(one == other), all + 1)
        });
        (all >= FEWEST_PAIRS).then(|| (by, 100 * same / all))
    };
    let shares: Vec<(usize, u32)> = (1..=LARGEST_STRIDE).filter_map(share).collect();
    let best = shares.iter().map(|(_, share)| *share).max()?;
    let sum: u32 = shares.iter().map(|(_, share)| share).sum();
    let mean = sum / u32::try_from(shares.len()).ok()?;
    let near_best = shares.iter().find(|(_, share)| share + 3 >= best)?;
    (best >= mean + 10).then_some(near_best.0)
}

/// What all files of lips of one root have in common.
pub fn summary(all: &[Lips], table: &mut Table) {
    let mut count = |key: String, by: u64| {
        *table.entry(format!("lip.{key}")).or_insert(0) += by;
    };
    count("files".to_owned(), all.len() as u64);
    for one in all {
        count(format!("length_mod_4.{}", one.length % 4), 1);
        let stride = one.stride.map_or("none".to_owned(), |by| by.to_string());
        count(format!("stride.{stride}"), 1);
    }
    for at in 0..WORDS {
        let place = 4 * at;
        let words: Vec<_> = all
            .iter()
            .filter_map(|one| Some((one, one.words[at]?)))
            .collect();
        let mut tell = |what: &str, fits: &dyn Fn(&Lips, u64) -> bool| {
            let fits = words
                .iter()
                .filter(|(one, word)| fits(one, u64::from(*word)));
            count(format!("word_at_{place}.{what}"), fits.count() as u64);
        };
        let first = words.first().map(|(_, word)| u64::from(*word));
        tell("as_in_the_first_file", &|_, word| Some(word) == first);
        tell("below_256", &|_, word| word < 256);
        tell("the_length_or_up_to_32_less", &|one, word| {
            word <= one.length && word + 32 >= one.length
        });
        tell("near_the_milliseconds", &|one, word| {
            one.voice.is_some_and(|voice| voice.abs_diff(word) <= 100)
        });
    }
    let pairs: Vec<(f64, f64)> = all
        .iter()
        .filter_map(|one| Some((seconds(one.voice?), whole(one.length))))
        .collect();
    count("with_a_voice".to_owned(), pairs.len() as u64);
    if let Some((start, rate)) = line(&pairs) {
        count("line.bytes_at_no_time".to_owned(), rounded(start));
        count("line.bytes_for_a_second".to_owned(), rounded(rate));
        for within in [16_u8, 64, 255] {
            let near = |(time, length): &&(f64, f64)| {
                (start + rate * time - length).abs() <= f64::from(within)
            };
            let near = pairs.iter().filter(near).count();
            count(format!("line.within_{within}_bytes"), near as u64);
        }
    }
}

fn whole(number: u64) -> f64 {
    f64::from(u32::try_from(number).unwrap_or(u32::MAX))
}

fn seconds(milliseconds: u64) -> f64 {
    whole(milliseconds) / 1000.0
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn rounded(number: f64) -> u64 {
    number.max(0.0).round() as u64
}

/// The straight line that is nearest to the points: its height at 0 and how steep it is.
fn line(points: &[(f64, f64)]) -> Option<(f64, f64)> {
    let count = whole(points.len() as u64);
    let mean = |of: fn(&(f64, f64)) -> f64| points.iter().map(of).sum::<f64>() / count;
    let (x, y) = (mean(|point| point.0), mean(|point| point.1));
    let along = points
        .iter()
        .map(|point| (point.0 - x).powi(2))
        .sum::<f64>();
    let both = points
        .iter()
        .map(|point| (point.0 - x) * (point.1 - y))
        .sum::<f64>();
    (along > 0.0).then(|| (y - both / along * x, both / along))
}
