// SPDX-License-Identifier: GPL-3.0-only

//! Which pieces the mods of a player add to a menu whose file they do not replace.
//!
//! A mod says it in a text file, as the "User Interface Organizer" reads them (C69 to C71). Here such lists become a plan,
//! [`Joined`], and for each menu that is read a [`Joining`] says at the end of which tile which file goes in. What does not go
//! in is kept with the reason, and so is every tile that two mods change. Nothing here opens a file.

mod condition;
mod list;
mod report;

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use nvdata_menu::{FileOfMenu, More, Place};

pub use report::{Both, LeftOut, WhyNot};

/// The folder from which the names of pieces count.
const PREFABS: &str = "menus/prefabs/";
/// The one from which a file counts that a piece goes into.
const MENUS: &str = "menus/";

/// The folders that the name of a file that a menu puts in can count from, in the order in which the engine tries them
/// `[hypothesis]` (C23), without the folder of the file that puts it in, which nobody here knows. The pieces for the
/// file are looked up under the path that each of them gives the name.
const FROM: [&str; 3] = [PREFABS, MENUS, ""];

/// The text file of a mod with the names of its pieces.
#[derive(Clone, Copy)]
pub struct List<'a> {
    /// The mod.
    pub of: &'a str,
    /// What the file says.
    pub bytes: &'a [u8],
    /// It names the pieces of other mods, which the player has or not. The organizer brings such a list for mods that have none
    /// of their own (C69).
    pub is_for_others: bool,
}

impl fmt::Debug for List<'_> {
    /// Without any text of a mod.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "List({} bytes)", self.bytes.len())
    }
}

/// What the player has. Every name comes in lower case and every path below the data folder, with `/`.
pub trait Installed {
    /// Whether this file is there.
    fn has_file(&self, path: &str) -> bool;

    /// Whether a file lies in this folder, or deeper in it. The path has a slash at its end.
    fn has_folder(&self, path: &str) -> bool;

    /// Whether the game runs with this plugin.
    fn has_plugin(&self, name: &str) -> bool;
}

/// Where a piece goes, in lower case.
#[derive(Clone, PartialEq, Eq, Hash)]
#[cfg_attr(test, derive(Debug))]
enum Goes {
    /// Into the menu with this name.
    Menu(String),
    /// Into this file, wherever a menu puts it in.
    File(String),
}

/// A piece of a mod for a menu.
#[derive(Clone, PartialEq, Eq)]
pub struct PieceOfMod {
    /// The mod whose list names it.
    pub of: Arc<str>,
    /// Its file, as the list writes it.
    pub file: String,
    into: Goes,
    /// The tile at whose end it goes, in lower case. Nothing: at the end of the menu or of the file.
    tile: Option<String>,
}

impl PieceOfMod {
    /// The menu or the file that it goes into, in lower case.
    #[must_use]
    pub fn goes_into(&self) -> &str {
        match &self.into {
            Goes::Menu(name) | Goes::File(name) => name,
        }
    }

    /// Whether it goes into a file that menus put in, and not into a menu.
    #[must_use]
    pub fn is_for_a_file(&self) -> bool {
        matches!(self.into, Goes::File(_))
    }
}

impl fmt::Debug for PieceOfMod {
    /// Without any text of a mod.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let into = match self.into {
            Goes::Menu(_) => "a menu",
            Goes::File(_) => "a file",
        };
        write!(f, "PieceOfMod({} bytes, into {into})", self.file.len())
    }
}

/// The pieces of all mods of a player, in the order in which they go in: the mod that stands last in the list of mods is put
/// in last, and what it says counts.
#[derive(Default)]
pub struct Joined {
    pieces: Vec<PieceOfMod>,
    /// The pieces for each menu and each file, by its name.
    of: HashMap<String, Vec<usize>>,
    out: Vec<LeftOut>,
    not_here: Vec<(Arc<str>, usize)>,
}

impl fmt::Debug for Joined {
    /// Only how much there is, so that no text of a mod gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (pieces, out) = (self.pieces.len(), self.out.len());
        write!(f, "Joined({pieces} pieces, {out} left out)")
    }
}

impl Joined {
    /// Reads the lists of the mods, which come in the order of the list of mods.
    #[must_use]
    pub fn new(lists: &[List<'_>], installed: &dyn Installed) -> Self {
        let mut joined = Self::default();
        let mut wanted: Vec<PieceOfMod> = Vec::new();
        let mut places = HashMap::new();
        let mut again = HashMap::new();
        for list in lists {
            let of: Arc<str> = list.of.into();
            // A list is in the letters of its author, as a menu file is.
            let text = nvdata_menu::text_of(list.bytes);
            let mut not_here = 0;
            for named in list::read(&text) {
                if list.is_for_others && !installed.has_file(&path_of(named.file)) {
                    not_here += 1;
                    continue;
                }
                let piece = PieceOfMod {
                    of: Arc::clone(&of),
                    file: named.file.to_owned(),
                    into: named.into,
                    tile: named.tile.map(str::to_lowercase),
                };
                if let Some(why) = why_not(named.condition, installed) {
                    joined.out.push(LeftOut { piece, why });
                    continue;
                }
                let key = (path_of(named.file), piece.into.clone(), piece.tile.clone());
                if let Some(before) = places.insert(key, wanted.len()) {
                    again.insert(before, Arc::clone(&of));
                }
                wanted.push(piece);
            }
            if not_here > 0 {
                joined.not_here.push((of, not_here));
            }
        }
        for (place, piece) in wanted.into_iter().enumerate() {
            if let Some(of) = again.remove(&place) {
                let why = WhyNot::NamedAgain(of);
                joined.out.push(LeftOut { piece, why });
                continue;
            }
            let of = joined.of.entry(piece.goes_into().to_owned());
            of.or_default().push(joined.pieces.len());
            joined.pieces.push(piece);
        }
        joined
    }

    /// Whether no mod adds anything.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    /// The pieces that go in where their place is there.
    #[must_use]
    pub fn pieces(&self) -> &[PieceOfMod] {
        &self.pieces
    }

    /// The pieces that no menu gets, whichever is opened.
    #[must_use]
    pub fn left_out(&self) -> &[LeftOut] {
        &self.out
    }

    /// How many pieces a list names that belong to mods that the player has not, with the mod that brings the list.
    #[must_use]
    pub fn not_here(&self) -> &[(Arc<str>, usize)] {
        &self.not_here
    }

    /// For one menu that is read now.
    #[must_use]
    pub fn joining(&self) -> Joining<'_> {
        Joining {
            joined: self,
            done: HashSet::new(),
            in_the_menu: HashSet::new(),
            file: (usize::MAX, FROM.map(|_| String::new())),
        }
    }
}

/// The pieces for one menu while its file is read: an implementation of [`Includes`](nvdata_menu::Includes) asks it at the end of
/// each tile.
pub struct Joining<'a> {
    joined: &'a Joined,
    /// The pieces that went in, each with the file that it went into, for one that can be there several times.
    done: HashSet<(usize, usize)>,
    /// The pieces that the files of the menu put in by themselves.
    in_the_menu: HashSet<usize>,
    /// The file that is being read, by its number, and its path as each folder of FROM gives the name under which it
    /// was put in.
    file: (usize, [String; 3]),
}

impl fmt::Debug for Joining<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Joining({} pieces of {:?})",
            self.done.len(),
            self.joined
        )
    }
}

impl Joining<'_> {
    /// The files that go in at this place. [`More::number`] is the place of the piece in [`Joined::pieces`].
    pub fn more(&mut self, place: &Place<'_>) -> Vec<More> {
        if self.joined.is_empty() {
            return Vec::new();
        }
        if self.file.0 != place.file.1 {
            self.file = (
                place.file.1,
                FROM.map(|folder| path_in(folder, place.file.0)),
            );
        }
        let all = |name: &str| self.joined.of.get(name).map_or(&[][..], Vec::as_slice);
        let of_menu = all(&place.menu.to_lowercase());
        // Which folder the name counts from is known only once the file is found, so the pieces for it are looked up
        // under the path that each folder of FROM gives it.
        let of_file = self.file.1.each_ref().map(|path| all(path));
        if of_menu.is_empty() && of_file.iter().all(|of| of.is_empty()) {
            return Vec::new();
        }
        let tile = place.tile.map(str::to_lowercase);
        let mut here: Vec<usize> = Vec::new();
        for &number in of_menu
            .iter()
            .chain(of_file.iter().flat_map(|of| of.iter()))
        {
            let piece = &self.joined.pieces[number];
            // Of several tiles with one name it is the first one that ends, and in a file that is put in often the first one of
            // each time [hypothesis] (C71).
            let (is_here, once) = match (&piece.into, &piece.tile) {
                (Goes::Menu(_), None) => (place.is_menu, 0),
                (Goes::Menu(_), Some(name)) => (tile.as_ref() == Some(name), 0),
                (Goes::File(_), name) => (tile == *name, place.file.1),
            };
            if is_here && self.done.insert((number, once)) {
                here.push(number);
            }
        }
        here.sort_unstable();
        here.retain(|number| {
            let is_there = self.is_in_the_menu(*number, place.files);
            if is_there {
                self.in_the_menu.insert(*number);
            }
            !is_there
        });
        let more = here.into_iter().map(|number| More {
            number,
            file: self.joined.pieces[number].file.clone(),
        });
        more.collect()
    }

    /// Whether the files of the menu put this piece in by themselves, because its author wrote it into them by hand.
    fn is_in_the_menu(&self, number: usize, files: &[FileOfMenu]) -> bool {
        let piece = &self.joined.pieces[number];
        if matches!(piece.into, Goes::File(_)) {
            return false;
        }
        let is_added = |(other, _): &(usize, usize)| {
            *other != number && is_same(&self.joined.pieces[*other].file, &piece.file)
        };
        !self.done.iter().any(is_added)
            && files
                .iter()
                .any(|file| !file.left_out && is_same(&file.name, &piece.file))
    }
}

/// Whether two names of files are the same, however they are spelled.
fn is_same(one: &str, two: &str) -> bool {
    let letter = |letter: u8| match letter {
        b'\\' => b'/',
        letter => letter.to_ascii_lowercase(),
    };
    one.len() == two.len() && one.bytes().map(letter).eq(two.bytes().map(letter))
}

/// Why the condition of a piece keeps it out.
fn why_not(condition: Option<&str>, installed: &dyn Installed) -> Option<WhyNot> {
    let Some(text) = condition else {
        return Some(WhyNot::NoCondition);
    };
    match condition::holds(text, installed) {
        Ok(true) => None,
        Ok(false) => Some(WhyNot::Condition(text.to_owned())),
        Err(part) => Some(WhyNot::NotKnown(part.to_owned())),
    }
}

/// The path of a piece below the data folder, by the name that a list or a menu file gives it.
#[must_use]
pub fn path_of(name: &str) -> String {
    path_in(PREFABS, name)
}

/// A path from this folder on, in lower case, with `/`, and with every `..` followed.
#[must_use]
pub fn path_in(folder: &str, name: &str) -> String {
    let name = name.trim().replace('\\', "/").to_lowercase();
    let mut all: Vec<&str> = folder.split_terminator('/').collect();
    for part in name.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                all.pop();
            }
            part => all.push(part),
        }
    }
    all.join("/")
}

#[cfg(test)]
mod tests;
