// SPDX-License-Identifier: GPL-3.0-only

//! What the engine makes of a menu: its tiles, worked out once without a running game, in words of this program. Nothing
//! is drawn, and no value is there that the game sets while it runs.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_menu::{Content, Fault, Includes, Limits, MenuDoc, Why};
use nvdata_testkit::game_data::RootKind;
use nvdata_vfs::VPath;
use nvsim_menu::{Setup, TileTree, TreeProblem};

use super::Part;
use super::convert::{ANOTHER, BY_READER, Kind, Looked, Refused};

/// The extension of menus.
pub const EXTENSION: &str = "xml";

/// The folder of menus, in a data folder, an archive or a mod. `[documented]`: claim C11 of `specs/mcm/menu-protocol.md`
/// names a file in it.
const MENUS: &str = "menus/";

/// Where the name of a file that is put in can count from, below the data folder, and what the report says of a file
/// that was found so. No public page says where it does `[hypothesis]` (C23), so these are tried in turn, and then the
/// folder of the file that puts it in.
const FROM: [(&str, &str); 3] = [
    (
        "menus/prefabs/",
        "a file that is put in, out of menus/prefabs",
    ),
    ("menus/", "a file that is put in, out of menus"),
    ("", "a file that is put in, out of the data folder"),
];
const BESIDE: &str = "a file that is put in, from beside the file that asks";

/// More than one of these places has another file by this name, so this one does not say which place is right.
const SEVERAL: &str = "a file that is put in, that more than one of these folders has";

/// A menu that is not worked out yet is gone on with this many times. The tree stops each time after a number of steps.
const ROUNDS: usize = 8;

const PUT_IN: &str = "a file that is put in";

/// Whether a file lies in the folder of menus.
pub fn is_in_their_folder(path: &VPath) -> bool {
    path.as_str().starts_with(MENUS)
}

/// The files that menus put in, out of the same folder and archives.
struct Pieces<'a> {
    part: &'a Part,
    /// By the name under which each file was asked for: the folder in which it was found, and what the report says of it.
    found: BTreeMap<String, (String, &'static str)>,
    /// The names of those that are there and whose bytes are not.
    unreadable: BTreeSet<String>,
}

impl Includes for Pieces<'_> {
    fn open(&mut self, name: &str, from: &str, most: usize) -> Option<Vec<u8>> {
        let source = &self.part.source;
        let beside = self.found.get(from).map(|(folder, _)| folder.clone());
        let beside = beside.as_deref().map(|folder| (folder, BESIDE));
        let mut folders = FROM.into_iter().chain(beside).filter_map(|(folder, how)| {
            let path = VPath::new(&format!("{folder}{name}")).ok()?;
            source.provider(path.as_str()).map(|_| (path, how))
        });
        let (path, how) = folders.next()?;
        let how = if folders.any(|(other, _)| other != path) {
            SEVERAL
        } else {
            how
        };
        let Ok(bytes) = source.open(path.as_str()) else {
            self.unreadable.insert(name.to_owned());
            return None;
        };
        self.found.insert(name.to_owned(), (folder_of(&path), how));
        // The reader says itself that a file is too large, and only needs to see that it is.
        Some(bytes.into_iter().take(most.saturating_add(1)).collect())
    }
}

/// The folder that a file lies in, with the mark behind it.
fn folder_of(path: &VPath) -> String {
    let folder = path.as_str().rsplit_once('/');
    folder.map_or_else(String::new, |(folder, _)| format!("{folder}/"))
}

/// Reads a menu with all that it puts in, and works out its traits. A piece that only menus put in gives no row: it counts
/// as a part of each of them.
pub fn look(part: &Part, kind: Kind, path: &VPath, bytes: &[u8]) -> Looked {
    let name = path.as_str();
    let mut pieces = Pieces {
        part,
        found: BTreeMap::from([(name.to_owned(), (folder_of(path), kind.what))]),
        unreadable: BTreeSet::new(),
    };
    let limits = Limits {
        notes: 1 << 16,
        ..Limits::default()
    };
    let doc = match MenuDoc::read(name, bytes, &mut pieces, &limits) {
        Ok(doc) => doc,
        Err(problem) if problem.why == Why::NoMenu => return Looked::default(),
        Err(_) => return Looked::refused(kind, BY_READER),
    };
    let mut tree = match TileTree::build(&doc, &Setup::default()) {
        Ok(tree) => tree,
        Err(problem) => return Looked::refused(kind, tree_class(problem)),
    };
    let mut looked = Looked {
        made: vec![(kind.what, Ok(()))],
        ..Looked::default()
    };

    // The first file is the menu itself.
    for file in doc.files().iter().skip(1).filter(|file| !file.left_out) {
        let found = pieces.found.get(&file.name);
        looked.made.extend(found.map(|(_, how)| (*how, Ok(()))));
    }

    let mut circles = 0;
    let resting = (0..ROUNDS).any(|_| {
        let settled = tree.settle();
        circles += settled.circles.len();
        !settled.unfinished
    });
    let circle = "it depends on itself and does not come to rest";
    looked.unused("a trait of a tile", circle, circles);
    let endless = "working them out takes too many steps";
    looked.unused("the traits of a menu", endless, usize::from(!resting));

    // What a mod puts in, and the tiles that it asks for, can be those of the game, which is not in this part.
    let whole = part.root != RootKind::Mods;
    for note in doc.notes() {
        let Fault::LeftOut(problem) = &note.what else {
            continue;
        };
        if pieces.unreadable.contains(&problem.file) {
            looked.unused(PUT_IN, "its bytes cannot be read", 1);
        } else if whole || problem.why != Why::Missing {
            looked.unused(PUT_IN, piece_class(&problem.why), 1);
        }
    }
    if whole {
        let why = "the tile that it reads is not there";
        let steps = tree.names_without_a_tile().count();
        looked.unused("a step of a trait", why, steps);
    }
    let words = doc
        .elements()
        .filter_map(|element| match element.content() {
            Content::Entity(word) if !["true", "false"].contains(&word) => Some(word),
            _ => None,
        });
    let why = "nobody knows its number";
    looked.unused("a word of the game", why, words.count());
    looked
}

/// Why there are no tiles of a menu that reads.
const fn tree_class(problem: TreeProblem) -> Refused {
    match problem {
        TreeProblem::TooManyParts | TreeProblem::TooManyRows => "it has more tiles than are made",
        TreeProblem::TooDeep => "its tiles lie too deep in each other",
        TreeProblem::NoMenu
        | TreeProblem::NoTile
        | TreeProblem::NoTemplate
        | TreeProblem::EmptyTemplate => ANOTHER,
    }
}

/// Why a file that is put in is left out.
const fn piece_class(why: &Why) -> &'static str {
    match why {
        Why::Missing => "no file of the game has it",
        Why::Circle => "it puts itself in",
        Why::TooManyFiles { .. } | Why::TooNested { .. } => "the menu puts in too many",
        Why::TooLarge { .. }
        | Why::TooLargeTogether { .. }
        | Why::TooManyElements { .. }
        | Why::TooDeep { .. } => "the menu is too large with it",
        _ => BY_READER,
    }
}
