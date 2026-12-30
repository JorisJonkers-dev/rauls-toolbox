// SPDX-License-Identifier: GPL-3.0-only

//! Reading a menu file with everything that it puts in, out of the files of the player.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use nvdata_menu::{Includes, Limits, MenuDoc, MenuProblem};

/// Why a file of the player gives no bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoFile {
    /// Neither the game nor a mod has it.
    Missing,
    /// It is there, and cannot be read from the disk or out of its archive.
    Unreadable,
}

/// Opens files of the player for a menu, by their path in the data folder. The game's own files and those of mods come the
/// same way, and the one that wins is what is given.
pub trait MenuFiles: fmt::Debug + Send + Sync {
    /// The bytes of a file.
    ///
    /// # Errors
    ///
    /// Why there are none.
    fn open(&self, path: &str) -> Result<Vec<u8>, NoFile>;

    /// Whether the copy of this file that wins comes from a mod, and not from the game itself.
    fn is_of_a_mod(&self, path: &str) -> bool {
        let _ = path;
        false
    }

    /// How wide and how high a texture is, when somebody can say it. A file can ask for the size of its picture.
    fn picture_size(&self, path: &str) -> Option<[u32; 2]> {
        let _ = path;
        None
    }
}

/// Where the name of a file that is put in can count from, below the data folder. No public page says where it does
/// `[hypothesis]` (C23), so these are tried in turn, and then the folder of the file that puts it in.
const FROM: [&str; 3] = ["menus/prefabs/", "menus/", ""];

/// Finds the files that a menu puts in.
struct Pieces<'a> {
    files: &'a dyn MenuFiles,
    /// The folder in which each file was found, by the name under which it was asked for.
    folders: BTreeMap<String, String>,
    /// Whether a mod brings one of them.
    is_of_a_mod: bool,
}

impl Includes for Pieces<'_> {
    fn open(&mut self, name: &str, from: &str, most: usize) -> Option<Vec<u8>> {
        let beside = self.folders.get(from).cloned().unwrap_or_default();
        let name_here = spelled(name);
        let folders = FROM.into_iter().chain([beside.as_str()]);
        for folder in folders {
            let path = format!("{folder}{name_here}");
            match self.files.open(&path) {
                Ok(mut bytes) => {
                    self.folders.insert(name.to_owned(), folder_of(&path));
                    self.is_of_a_mod |= self.files.is_of_a_mod(&path);
                    // The reader says itself that a file is too large, and only needs to see that it is.
                    bytes.truncate(most.saturating_add(1));
                    return Some(bytes);
                }
                Err(NoFile::Missing) => {}
                // The one that wins is there. Another one in its place would be a menu that nobody made.
                Err(NoFile::Unreadable) => return None,
            }
        }
        None
    }
}

/// A path with one kind of slash. How large its letters are does not matter to whoever opens it.
pub fn spelled(path: &str) -> String {
    path.trim().replace('\\', "/")
}

/// The folder that a file lies in, with the slash behind it.
pub fn folder_of(path: &str) -> String {
    let folder = path.rsplit_once('/');
    folder.map_or_else(String::new, |(folder, _)| format!("{folder}/"))
}

/// The file with the values that all menus of a game share. Both games have it `[observed]` (C45 of
/// `specs/menus/menu-files.md`).
pub const SHARED: &str = "menus/globals.xml";

/// Why a menu file gives no menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// There is none.
    NoFile(NoFile),
    /// Its reader refused it, or one that it puts in: the kind of the fault, and the line.
    Damaged(&'static str, u32),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFile(NoFile::Missing) => f.write_str("file missing"),
            Self::NoFile(NoFile::Unreadable) => f.write_str("the file is there and cannot be read"),
            Self::Damaged(kind, line) => write!(f, "the file is damaged: {kind}, line {line}"),
        }
    }
}

/// A menu file that was read.
#[derive(Debug)]
pub struct Read {
    pub doc: Result<Arc<MenuDoc>, Refused>,
    /// Whether a mod brings it, or a file that it puts in: so a mod adds something to a menu without replacing it.
    pub is_of_a_mod: bool,
}

/// Reads the menu file at this path.
pub fn menu(files: &dyn MenuFiles, path: &str) -> Read {
    of(files, path, MenuDoc::read)
}

/// Reads the values that all menus share. Their file holds no menu.
pub fn shared(files: &dyn MenuFiles) -> Read {
    of(files, SHARED, MenuDoc::read_piece)
}

/// How a file is read.
type Reads = fn(&str, &[u8], &mut dyn Includes, &Limits) -> Result<MenuDoc, MenuProblem>;

fn of(files: &dyn MenuFiles, path: &str, reads: Reads) -> Read {
    let mut pieces = Pieces {
        files,
        folders: BTreeMap::from([(path.to_owned(), folder_of(path))]),
        is_of_a_mod: files.is_of_a_mod(path),
    };
    let bytes = files.open(path).map_err(Refused::NoFile);
    let doc = bytes.and_then(|bytes| {
        reads(path, &bytes, &mut pieces, &Limits::default())
            .map_err(|problem| Refused::Damaged(problem.why.kind(), problem.line))
    });
    Read {
        doc: doc.map(Arc::new),
        is_of_a_mod: pieces.is_of_a_mod,
    }
}

/// How many files a menu puts in, and how many of those that it names were left out.
pub fn pieces(doc: &MenuDoc) -> [usize; 2] {
    let put_in = doc.files().iter().skip(1);
    let left_out = put_in.clone().filter(|file| file.left_out).count();
    [put_in.count() - left_out, left_out]
}
