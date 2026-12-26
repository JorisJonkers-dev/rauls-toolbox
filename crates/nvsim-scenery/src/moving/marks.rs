// SPDX-License-Identifier: GPL-3.0-only

//! Marks: what a player or a mod says of a model that the rule cannot see or gets wrong.
//!
//! A mark always counts more than the rule, and `still` is one too, so a wrong guess can be put right. The page for people
//! who write such files is `docs/features/wind-marks.md`.

mod read;
mod write;

use std::collections::BTreeMap;
use std::fmt;

use nvdata_precedence::{PathRefused, VPath};

use super::{Fastened, Moves};

/// The version of the form of a file with marks, which stands in every such file.
pub const VERSION: i64 = 1;

/// What a mark can say of a model. Grass has its own records, and a movement of its own is in the file of the model.
const CHOICES: [Moves; 6] = [
    Moves::Cloth,
    Moves::Hanging,
    Moves::Line,
    Moves::Bush,
    Moves::Tree,
    Moves::Nothing,
];

/// The words for where a thing is fastened.
const PLACES: [(&str, Fastened); 6] = [
    ("top", Fastened::Top),
    ("left", Fastened::Left),
    ("right", Fastened::Right),
    ("bottom", Fastened::Bottom),
    ("corners", Fastened::Corners),
    ("ends", Fastened::Ends),
];

/// What a file with marks says of one model.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    /// The path of the model below `meshes`.
    pub model: VPath,
    /// How it moves.
    pub moves: Moves,
    /// Where it is held. When nobody says it, the shape and the joints do.
    pub fastened: Option<Fastened>,
    /// From 0 for silk to 1 for a board.
    pub stiff: Option<f32>,
    /// The names of the nodes and parts that move. When there are none, the shape and the joints say it.
    pub parts: Vec<String>,
    /// The line of the file where it begins. 0 when it comes from no file.
    pub line: usize,
}

impl Mark {
    /// A mark that says only how a model moves.
    ///
    /// # Errors
    ///
    /// When the text is no path of a file.
    pub fn new(model: &str, moves: Moves) -> Result<Self, PathRefused> {
        Ok(Self {
            model: path_of(model)?,
            moves,
            fastened: None,
            stiff: None,
            parts: Vec::new(),
            line: 0,
        })
    }
}

/// Something in a file with marks that does not count, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkProblem {
    /// The number of the line. The first is 1.
    pub line: usize,
    /// What is wrong, and what to write in its place.
    pub what: String,
}

impl fmt::Display for MarkProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.what)
    }
}

impl std::error::Error for MarkProblem {}

/// A file with marks.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MarkFile {
    /// What it says, in its order. No model is in it twice.
    pub marks: Vec<Mark>,
    /// What does not count, in the order of the lines. The rest of the file counts all the same.
    pub problems: Vec<MarkProblem>,
}

/// The marks of all files, each file stronger than the one before.
#[derive(Debug, Clone, Default)]
pub struct Marks {
    files: Vec<(String, BTreeMap<VPath, Mark>)>,
}

/// The mark that counts for a model.
#[derive(Debug, Clone, PartialEq)]
pub struct Won<'a> {
    /// The name of its file.
    pub from: &'a str,
    /// What it says.
    pub mark: &'a Mark,
    /// The files that say something of this model too and are weaker, the weakest first.
    pub over: Vec<&'a str>,
}

impl Marks {
    /// Adds a file that is stronger than all before it. One that is there already keeps its place in the order.
    pub fn add(&mut self, from: impl Into<String>, file: MarkFile) {
        let from = from.into();
        let marks = file.marks.into_iter();
        let marks = marks.map(|mark| (mark.model.clone(), mark)).collect();
        match self.files.iter_mut().find(|(name, _)| *name == from) {
            Some((_, own)) => *own = marks,
            None => self.files.push((from, marks)),
        }
    }

    /// Takes a file away, and with it all that it says. What the others say counts again. Says whether it was there.
    pub fn remove(&mut self, from: &str) -> bool {
        let before = self.files.len();
        self.files.retain(|(name, _)| name != from);
        self.files.len() < before
    }

    /// The mark that counts for a model, by the path of its file.
    #[must_use]
    pub fn of(&self, model: &str) -> Option<Won<'_>> {
        self.won(&path_of(model).ok()?)
    }

    fn won(&self, model: &VPath) -> Option<Won<'_>> {
        let files = self.files.iter();
        let mut all = files.filter_map(|(from, marks)| Some((from.as_str(), marks.get(model)?)));
        let (from, mark) = all.next_back()?;
        let over = all.map(|(from, _)| from).collect();
        Some(Won { from, mark, over })
    }

    /// The models of which several files say something, by their paths, with the file that wins.
    #[must_use]
    pub fn contested(&self) -> Vec<(&VPath, Won<'_>)> {
        let mut files_of: BTreeMap<&VPath, usize> = BTreeMap::new();
        for model in self.files.iter().flat_map(|(_, marks)| marks.keys()) {
            *files_of.entry(model).or_default() += 1;
        }
        let several = files_of.into_iter().filter(|(_, files)| *files > 1);
        several
            .filter_map(|(model, _)| Some((model, self.won(model)?)))
            .collect()
    }
}

/// The path of a model below `meshes`, in one spelling. Records name it so, and a list of files names it with that folder.
fn path_of(model: &str) -> Result<VPath, PathRefused> {
    let whole = VPath::new(model)?;
    match whole.as_str().strip_prefix("meshes/") {
        Some(below) => VPath::new(below),
        None => Ok(whole),
    }
}

/// Whether a thing that moves so can be fastened there. The error says where it can.
fn can_be_held(moves: Moves, fastened: Fastened) -> Result<(), &'static str> {
    use Fastened::{Bottom, Corners, Ends, Left, Point, Right, Top};
    let (fits, places) = match moves {
        Moves::Cloth => (
            matches!(fastened, Top | Left | Right | Bottom | Corners),
            "at the top, left, right, bottom or corners",
        ),
        Moves::Hanging => (
            matches!(fastened, Top | Point { .. }),
            "at the top or at a place of three numbers",
        ),
        Moves::Line => (matches!(fastened, Ends), "at its ends"),
        Moves::Bush | Moves::Tree | Moves::Grass => {
            (matches!(fastened, Top | Bottom), "at the bottom or top")
        }
        Moves::OwnMovement | Moves::Nothing => (false, "nowhere"),
    };
    if fits { Ok(()) } else { Err(places) }
}

/// Several words in a sentence.
fn listed<'a>(words: impl Iterator<Item = &'a str>) -> String {
    words.collect::<Vec<_>>().join(", ")
}
