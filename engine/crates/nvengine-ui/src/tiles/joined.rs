// SPDX-License-Identifier: GPL-3.0-only

//! What mods add to the menu files of the player without replacing them, and what of it is not there.
//!
//! Which piece goes where is in `nvsim-menu`. Here the lists of the mods come out of the files of the player, once for all menus,
//! and what became of each piece turns into lines for the run log. A player without such mods has an empty plan, and nothing
//! more is asked then.

use std::collections::BTreeSet;
use std::fmt;

use nvdata_menu::{Fault, MenuDoc};
use nvsim_menu::join::{Both, Installed, Joined, Joining, LeftOut, List, WhyNot};

use super::read::MenuFiles;

/// The list that the organizer itself brings for mods that have none of their own `[observed]` (C69 of
/// `specs/menus/menu-files.md`). Most of the mods in it no player has.
pub const LIST_OF_THE_ORGANIZER: &str = "uio/supported.txt";

/// The files of the player, as the conditions of the lists ask for them.
struct OfPlayer<'a>(&'a dyn MenuFiles);

impl Installed for OfPlayer<'_> {
    fn has_file(&self, path: &str) -> bool {
        self.0.is_there(path)
    }

    fn has_folder(&self, path: &str) -> bool {
        self.0.has_folder(path)
    }

    fn has_plugin(&self, name: &str) -> bool {
        self.0.has_plugin(name)
    }
}

/// The plan of all pieces of the mods of this player.
pub fn plan(files: &dyn MenuFiles) -> Joined {
    let lists = files.lists();
    let read: Vec<_> = lists
        .iter()
        .filter_map(|(of, path)| Some((of, path, files.open(path).ok()?)))
        .collect();
    let lists = read.iter().map(|(of, path, bytes)| List {
        of,
        bytes,
        is_for_others: *path == LIST_OF_THE_ORGANIZER,
    });
    let lists: Vec<_> = lists.collect();
    Joined::new(&lists, &OfPlayer(files))
}

/// Something that mods bring to a menu and that the player does not see as its author meant it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfMods {
    /// A piece that is not in its menu.
    LeftOut(LeftOut),
    /// A tile in which several mods set the same thing.
    Both(Both),
    /// Pieces of mods that the player has not, in a list for mods without one of their own.
    NotHere {
        /// The mod that brings the list.
        of: String,
        /// How many there are.
        pieces: usize,
    },
    /// A file that several mods bring whole, so that only one of them is there.
    SameFile {
        /// Its path in the data folder.
        file: String,
        /// The mods. That of the last one counts.
        mods: Vec<String>,
    },
    /// A file that another one puts in and that is not there or damaged, so the menu lacks it.
    Lacks {
        /// The mod whose fault it is: that of the damaged file, or that of the one that wants it.
        of: String,
        /// The path of the file that puts it in.
        by: String,
        /// The file as that one names it.
        file: String,
        /// The kind of the fault, and the line in the file.
        why: (&'static str, u32),
    },
}

impl OfMods {
    /// Whether it is so because the mods or the player want it so: a condition that does not hold, and what a mod that stands
    /// later in the list has in the place of another.
    #[must_use]
    pub const fn is_as_meant(&self) -> bool {
        match self {
            Self::LeftOut(LeftOut { why, .. }) => matches!(
                why,
                WhyNot::Condition(_) | WhyNot::NamedAgain(_) | WhyNot::InTheMenu
            ),
            Self::Both(_) | Self::NotHere { .. } | Self::SameFile { .. } => true,
            Self::Lacks { .. } => false,
        }
    }
}

impl fmt::Display for OfMods {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LeftOut(LeftOut { piece, why }) => {
                let (of, file, into) = (&piece.of, &piece.file, piece.goes_into());
                write!(f, "{of}: the piece {file} is not in {into}: {why}")
            }
            Self::Both(Both {
                tile,
                of_trait,
                mods,
            }) => {
                write!(f, "the {of_trait} of the tile {tile} is set by ")?;
                all_of(mods, f)
            }
            Self::NotHere { of, pieces } => {
                write!(f, "{of}: {pieces} pieces are for mods that are not here")
            }
            Self::SameFile { file, mods } => {
                write!(f, "the file {file} is brought by ")?;
                all_of(mods, f)
            }
            Self::Lacks {
                of,
                by,
                file,
                why: (kind, line),
            } => {
                write!(
                    f,
                    "{of}: the file {by} puts in {file}, which is left out: {kind}"
                )?;
                if *line > 0 {
                    write!(f, ", line {line}")?;
                }
                Ok(())
            }
        }
    }
}

fn all_of<T: fmt::Display>(mods: &[T], f: &mut fmt::Formatter<'_>) -> fmt::Result {
    for (place, of) in mods.iter().enumerate() {
        match place {
            0 => {}
            _ if place + 1 == mods.len() => f.write_str(" and ")?,
            _ => f.write_str(", ")?,
        }
        of.fmt(f)?;
    }
    mods.last()
        .map_or(Ok(()), |last| write!(f, "; that of {last} counts"))
}

/// What is to be said of the pieces that no menu gets, whichever is opened: those that the plan leaves out, and those for a menu
/// that this engine does not draw out of its file. `drawn` are the files that it draws.
pub fn of_the_plan(joined: &Joined, files: &dyn MenuFiles, drawn: &[&str]) -> Vec<OfMods> {
    let menus: Vec<_> = drawn.iter().map(|file| menu_of(file)).collect();
    let out = joined.left_out().iter().cloned();
    let nowhere = joined.pieces().iter().filter_map(|piece| {
        let into = piece.goes_into();
        let why = if piece.is_for_a_file() {
            (!files.is_there(into)).then_some(WhyNot::NoFile)
        } else {
            (!menus.iter().any(|menu| menu == into)).then_some(WhyNot::NotDrawn)
        };
        Some(LeftOut {
            piece: piece.clone(),
            why: why?,
        })
    });
    let not_here = joined
        .not_here()
        .iter()
        .map(|(of, pieces)| OfMods::NotHere {
            of: of.to_string(),
            pieces: *pieces,
        });
    let out = out.chain(nowhere).map(OfMods::LeftOut);
    not_here.chain(out).collect()
}

/// What is to be said of the pieces that go into a file that menus put in, once every menu of this engine was read: `went_in` are
/// the pieces that one of them has.
pub fn of_all_menus(
    joined: &Joined,
    files: &dyn MenuFiles,
    went_in: &BTreeSet<usize>,
) -> Vec<OfMods> {
    let pieces = joined.pieces().iter().enumerate();
    let nowhere = pieces.filter(|(number, piece)| {
        let is_there = || files.is_there(piece.goes_into());
        piece.is_for_a_file() && !went_in.contains(number) && is_there()
    });
    nowhere
        .map(|(_, piece)| {
            OfMods::LeftOut(LeftOut {
                piece: piece.clone(),
                why: WhyNot::NotPutIn,
            })
        })
        .collect()
}

/// The name of the menu in one of the files of the games, in lower case: it is that of the file without its lines
/// `[observed]` (C69).
pub fn menu_of(file: &str) -> String {
    let name = file.rsplit('/').next().unwrap_or(file);
    let name = name.split('.').next().unwrap_or(name);
    name.to_lowercase().replace('_', "")
}

/// The files of these that several mods bring whole.
pub fn same_files<'a>(
    files: &dyn MenuFiles,
    opened: impl Iterator<Item = &'a String>,
) -> Vec<OfMods> {
    let with = |file: &String| (file.clone(), files.mods_with(file));
    let same = opened.map(with).filter(|(_, mods)| mods.len() > 1);
    same.map(|(file, mods)| OfMods::SameFile { file, mods })
        .collect()
}

/// The files of mods that a menu lacks because they are not there or damaged. `path` is where a file was found, by its name in the menu.
pub fn lacks(
    files: &dyn MenuFiles,
    doc: &MenuDoc,
    path: impl Fn(&str) -> Option<String>,
) -> Vec<OfMods> {
    let mut all = Vec::new();
    for note in doc.notes() {
        let Fault::LeftOut(problem) = &note.what else {
            continue;
        };
        let by = doc.files().get(note.file).map_or("", |by| &by.name);
        let by = path(by).unwrap_or_else(|| by.to_owned());
        let whose = [path(&problem.file), Some(by.clone())];
        let mut whose = whose.into_iter().flatten();
        // What only the files of the game name is no fault of a mod.
        let Some(of) = whose.find_map(|file| files.mods_with(&file).pop()) else {
            continue;
        };
        let one = OfMods::Lacks {
            of,
            by,
            file: problem.file.clone(),
            why: (problem.why.kind(), problem.line),
        };
        if !all.contains(&one) {
            all.push(one);
        }
    }
    all
}

/// What is to be said of the pieces for a menu that was read.
pub fn of_a_menu(joined: &Joined, joining: &Joining<'_>, doc: &MenuDoc) -> Vec<OfMods> {
    let out = joining.left_out(doc).into_iter().map(OfMods::LeftOut);
    let both = joined.both(doc).into_iter().map(OfMods::Both);
    out.chain(both).collect()
}
