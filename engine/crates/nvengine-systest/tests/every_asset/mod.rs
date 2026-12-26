// SPDX-License-Identifier: GPL-3.0-only

//! Starts a game from the plugins of a player and makes what the engine makes of every file, without a window, and counts
//! how far it gets. It is a module of its own so that the tests on made-up files (`every_asset_synthetic.rs`) run the same
//! code that the lane runs on the player's files (`game_data_table_engine.rs`).
//!
//! What goes into the [`Table`] are texts of this program and numbers. So the type of a record and every reason are looked
//! up in a list, and no name of a file and nothing from inside one can get there.
//!
//! What it cannot say: whether a picture is right, and whether a sound has a gap, because the engine hears a damaged
//! piece of a sound as silence and tells nobody.

mod convert;
mod start;

use std::collections::BTreeMap;
use std::path::PathBuf;

use convert::{Contexts, Looked, Refused};
use nvdata_testkit::game_data::{Findings, RootKind, Roots, Source, Table, guarded, par_map};
use nvdata_vfs::VPath;
use nvengine_assets::{AssetError, AssetSource, Layers};

/// The sections of the table.
pub const MADE_ROWS: &str = "engine";
pub const UNUSED_ROWS: &str = "engine left out";
pub const REFUSED_ROWS: &str = "engine refused";
pub const START_ROWS: &str = "start";
pub const RECORD_ROWS: &str = "start records";
pub const PROBLEM_ROWS: &str = "start problems";

/// So many files are one piece of work. The pieces run side by side.
const PIECE_FILES: usize = 64;
/// After so many pieces the numbers are given out.
const BATCH_PIECES: usize = 64;

/// A folder of files as the engine finds them: a game, or one mod.
pub struct Part {
    root: RootKind,
    folder: PathBuf,
    /// The plugins right in the folder, masters first and then by name, as a game without any mod has them.
    plugins: Vec<String>,
    source: AssetSource,
}

/// For each model the number of things in the world that are seen as it.
type Placed = BTreeMap<VPath, u64>;

/// What came out.
#[derive(Default)]
pub struct Seen {
    pub findings: Findings,
    pub table: Table,
}

impl Seen {
    fn number(&mut self, root: RootKind, what: &'static str, number: u64) {
        let row = [START_ROWS, what, "", ""];
        self.table.add(root, row, "number", number);
    }

    fn merge(&mut self, other: Self) {
        self.findings.merge(other.findings);
        self.table.merge(other.table);
    }
}

impl Part {
    /// The games and every mod by itself, so that no mod hides a file of another one. Of a file that is loose and in an
    /// archive, the loose one counts, as the engine has it.
    pub fn all(roots: &Roots, findings: &mut Findings) -> Vec<Self> {
        let parts = roots.parts().into_iter();
        let parts = parts.filter_map(|(root, folder, found)| {
            let mut top: Vec<&Source> = found
                .files
                .iter()
                .filter(|file| file.path.parent() == Some(&folder))
                .collect();
            top.sort_by_key(|file| (file.extension() != "esm", file.name().to_lowercase()));
            let with = |extensions: &'static [&str]| {
                let some = top.iter();
                some.filter(move |file| extensions.contains(&file.extension().as_str()))
            };
            let archives = with(&["bsa"]).map(|file| file.path.clone()).collect();
            let plugins = with(&["esm", "esp"]).map(|file| file.name()).collect();
            let layers = Layers {
                folders: vec![(root.label().to_owned(), folder.clone())],
                archives,
                overwrite: None,
            };
            let mut mounted = None;
            let whole = Source {
                root,
                path: folder.clone(),
            };
            guarded(findings, "engine_mount", &whole, |_| {
                mounted = Some(AssetSource::mount(&layers));
            });
            Some(Self {
                root,
                source: mounted?,
                plugins,
                folder,
            })
        });
        parts.collect()
    }

    /// The files that a converter of the engine reads.
    fn files(&self) -> Vec<&VPath> {
        let files = self.source.paths();
        files
            .filter(|path| convert::kind_of(path).is_some())
            .collect()
    }

    /// Something of this part, for a failure: the file itself, or the archive that has it.
    fn source_of(&self, path: &VPath) -> Source {
        let provider = self.source.provider(path.as_str());
        let archive = provider.and_then(|provider| provider.archive);
        Source {
            root: self.root,
            path: self
                .folder
                .join(archive.as_deref().unwrap_or(path.as_str())),
        }
    }
}

/// How many files [`everything`] goes through.
pub fn files(parts: &[Part]) -> u64 {
    parts.iter().map(|part| part.files().len() as u64).sum()
}

/// Starts each game, and makes everything of every file. `done` hears of each file, and `sofar` gets the numbers whenever
/// a game was started and after every batch of files, so that they are not lost when a file ends the program.
pub fn everything(parts: &[Part], done: impl Fn(u64) + Sync, sofar: impl Fn(&Table)) -> Seen {
    let mut seen = Seen::default();
    let mut placed = Vec::new();
    for part in parts {
        let mut models = Placed::new();
        // The folder with the mods has no order for their plugins.
        if part.root != RootKind::Mods {
            let folder = Source {
                root: part.root,
                path: part.folder.clone(),
            };
            let table = &mut seen.table;
            guarded(&mut seen.findings, "engine_start", &folder, |_| {
                models = start::start(part, table);
            });
            sofar(&seen.table);
        }
        placed.push(models);
    }
    let contexts = Contexts::get();
    let files: Vec<_> = parts.iter().map(Part::files).collect();
    let pieces: Vec<_> = parts
        .iter()
        .zip(&placed)
        .zip(&files)
        .flat_map(|((part, placed), files)| {
            let pieces = files.chunks(PIECE_FILES);
            pieces.map(move |piece| (part, placed, piece))
        })
        .collect();
    for part in parts {
        let unreadable = part.source.refused().len() as u64;
        if unreadable > 0 {
            let row = [REFUSED_ROWS, "an archive", "its files are missing", ""];
            seen.table.add(part.root, row, "files", unreadable);
        }
    }
    for batch in pieces.chunks(BATCH_PIECES) {
        let looked = par_map(batch, |(part, placed, piece)| {
            let mut seen = Seen::default();
            for path in *piece {
                look(&mut seen, part, placed, path, contexts);
                done(1);
            }
            seen
        });
        for one in looked {
            seen.merge(one);
        }
        sofar(&seen.table);
    }
    seen
}

/// Makes everything of one file that the engine makes of it.
fn look(seen: &mut Seen, part: &Part, placed: &Placed, path: &VPath, contexts: Contexts) {
    let Some(kind) = convert::kind_of(path) else {
        return;
    };
    seen.findings.checked(part.root);
    // A converter that panics leaves this behind.
    let mut looked = Looked::refused(kind, "the engine panicked");
    let source = part.source_of(path);
    guarded(&mut seen.findings, "engine", &source, |_| {
        looked = match part.source.open(path.as_str()) {
            Ok(bytes) => convert::look(kind, path, &bytes, contexts),
            Err(error) => Looked::refused(kind, open_class(&error)),
        };
    });
    if let Some(times) = placed.get(path) {
        let what = match looked.made.first() {
            Some((_, Ok(()))) => "things placed whose model the engine makes",
            _ => "things placed whose model the engine refuses",
        };
        seen.number(part.root, what, *times);
    }
    let table = &mut seen.table;
    for (what, made) in looked.made {
        let row = [MADE_ROWS, what, kind.extension, ""];
        table.add(part.root, row, "made", made.is_ok().into());
        table.add(part.root, row, "refused", made.is_err().into());
        if let Err(why) = made {
            table.add(part.root, [REFUSED_ROWS, what, why, ""], "files", 1);
        }
    }
    let mut unused = looked.unused;
    // The textures of a mod can be those of the game, which is not in this part.
    if part.root != RootKind::Mods {
        let missing = |path: &&String| part.source.provider(path.as_str()).is_none();
        let missing = looked.textures.iter().filter(missing).count() as u64;
        let row = ("the texture of a part", "no file of the game has it");
        unused.insert(row, missing);
    }
    for ((what, why), times) in unused {
        if times > 0 {
            let row = [UNUSED_ROWS, what, why, kind.extension];
            table.add(part.root, row, "files", 1);
            table.add(part.root, row, "times", times);
        }
    }
}

/// Why the bytes of a file are not there.
const fn open_class(error: &AssetError) -> Refused {
    match error {
        AssetError::Read(_) => "it cannot be read from the disk",
        AssetError::TooLarge => "it is larger than any file that is read",
        AssetError::Archive(_) => "it does not come out of its archive",
        _ => "it is not found again",
    }
}
