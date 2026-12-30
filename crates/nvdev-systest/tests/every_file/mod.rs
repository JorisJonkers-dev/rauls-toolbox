// SPDX-License-Identifier: GPL-3.0-only
//! Looks at every file of the roots, loose or in an archive, and counts how far the readers of `nvdata` get with each.
//! It is a module of its own so that the tests on a made-up install (`every_file_synthetic.rs`) run the same code that
//! the lane runs on the player's files (`game_data_table_files.rs`).
//!
//! What goes into the [`Table`] are texts of this program and numbers. So the extension of a file, the type of a block
//! and every reason are looked up in a list, and no name of a file and nothing from inside one can get there.

mod blocks;
mod bones;
mod kinds;
mod menus_faces_trees;
mod moving;
mod particles;
mod readers;

use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use nvdata_bsa::lod_error::Error as ArchiveError;
use nvdata_bsa::lod_reader::{Archive, Entry};
use nvdata_testkit::game_data::{
    Findings, Found, RootKind, Roots, Source, Table, guarded, par_map,
};

pub use kinds::Kind;
use readers::Outcome;

/// The sections of the table.
pub const KIND_ROWS: &str = "kinds";
pub const REFUSED_ROWS: &str = "refused";
pub const LEFT_OUT_ROWS: &str = "left out";
pub const PART_ROWS: &str = "parts";
pub const TEXTURE_ROWS: &str = "textures";
pub const WALK_ROWS: &str = "walk";
pub const TIME_ROWS: &str = "time";

/// The most bytes that are read of one file, as in the engine. A plugin can be larger than any other file.
const MOST_BYTES: u64 = 512 * 1024 * 1024;

/// So many files are one piece of work, and so many bytes. The pieces run side by side.
const PIECE_FILES: usize = 256;
const PIECE_BYTES: u64 = 64 * 1024 * 1024;
/// After so many pieces the numbers are given out.
const BATCH_PIECES: usize = 64;

/// The files of the roots, with the index of every archive.
pub struct Files {
    parts: Vec<(RootKind, PathBuf, Found)>,
    /// The archives of every part, by the place of the part.
    archives: Vec<(usize, Source, Archive)>,
    /// The archives whose index does not read.
    refused: Vec<(RootKind, &'static str)>,
    /// Those on which the reader panicked.
    findings: Findings,
}

/// Files that are read one after the other.
enum Piece<'a> {
    /// The folder that they were found in, and the files.
    Loose(&'a Path, &'a [Source]),
    Packed(&'a Source, &'a Archive, &'a [Entry]),
}

/// What was read of the files of a piece.
type Seen = (Findings, Table);

impl Files {
    /// Walks the roots and reads the index of every archive.
    pub fn find(roots: &Roots) -> Self {
        let parts = roots.parts();
        let sources: Vec<(usize, Source)> = parts
            .iter()
            .enumerate()
            .flat_map(|(at, (_, _, found))| {
                found
                    .with_extension("bsa")
                    .map(move |one| (at, one.clone()))
            })
            .collect();
        let read = par_map(&sources, |(_, source)| {
            let mut findings = Findings::new();
            let mut read = None;
            guarded(&mut findings, "every_file.archive", source, |_| {
                let file = File::open(&source.path);
                let file = file.map_err(|error| ArchiveError::Io(error.kind()));
                let open = |file| Archive::open(&mut std::io::BufReader::new(file));
                read = Some(file.and_then(open));
            });
            (findings, read)
        });
        let (mut archives, mut refused) = (Vec::new(), Vec::new());
        let mut findings = Findings::new();
        for ((at, source), (found, read)) in sources.into_iter().zip(read) {
            findings.merge(found);
            match read {
                Some(Ok(archive)) => archives.push((at, source, archive)),
                Some(Err(_)) if source.is_empty() => refused.push((source.root, readers::EMPTY)),
                Some(Err(error)) => refused.push((source.root, readers::archive_class(&error))),
                None => refused.push((source.root, readers::PANICKED)),
            }
        }
        Self {
            parts,
            archives,
            refused,
            findings,
        }
    }

    /// How many bytes [`Files::read`] goes through.
    pub fn bytes(&self) -> u64 {
        let loose = self.parts.iter().flat_map(|(_, _, found)| &found.files);
        let loose = loose.filter(|file| file.extension() != "bsa");
        let packed = self.archives.iter().flat_map(|(_, _, one)| one.entries());
        loose.map(Source::len).sum::<u64>()
            + packed
                .map(|entry| u64::from(entry.stored_size()))
                .sum::<u64>()
    }

    /// Reads every file. `done` hears how many bytes more were gone through, and `sofar` gets the numbers after every
    /// batch, so that they are not lost when a file ends the program.
    pub fn read(&self, done: impl Fn(u64) + Sync, sofar: impl Fn(&Table)) -> Seen {
        let mut pieces = Vec::new();
        for (_, folder, found) in &self.parts {
            let files = cut(&found.files, Source::len);
            pieces.extend(files.map(|some| Piece::Loose(folder, some)));
        }
        for (_, source, archive) in &self.archives {
            let size = |entry: &Entry| u64::from(entry.stored_size());
            let entries = cut(archive.entries(), size);
            pieces.extend(entries.map(|some| Piece::Packed(source, archive, some)));
        }
        let mut all = Seen::default();
        all.0.merge(self.findings.clone());
        self.about_the_walk(&mut all);
        for batch in pieces.chunks(BATCH_PIECES) {
            for (findings, table) in par_map(batch, |piece| read_piece(piece, &done)) {
                all.0.merge(findings);
                all.1.merge(table);
            }
            sofar(&all.1);
        }
        all
    }

    /// What the walk left out, and the archives.
    fn about_the_walk(&self, (findings, table): &mut Seen) {
        for (root, _, found) in &self.parts {
            for (what, count) in [
                ("a link to a file or a folder", found.links),
                ("a folder that lies too deep", found.too_deep),
            ] {
                if count > 0 {
                    table.add(*root, [WALK_ROWS, what, "", ""], "files", count as u64);
                }
            }
            if let (true, Some(any)) = (found.capped, found.files.first()) {
                findings.fail(
                    "every_file.walk_capped",
                    any,
                    "more files than are looked at",
                );
            }
        }
        let bsa = kinds::of("bsa", None);
        for (_, source, _) in &self.archives {
            table.add(source.root, row(bsa), "whole", 1);
            table.add(source.root, row(bsa), "refused", 0);
        }
        for (root, why) in &self.refused {
            table.add(*root, row(bsa), "refused", 1);
            table.add(*root, [REFUSED_ROWS, "bsa", why, ""], "files", 1);
        }
    }
}

/// The row of a kind.
pub const fn row(kind: Kind) -> [&'static str; 4] {
    [KIND_ROWS, kind.extension, kind.what, kind.by.word()]
}

/// Cuts a list into pieces of at most so many files, and of about so many bytes.
fn cut<T>(mut list: &[T], size: impl Fn(&T) -> u64) -> impl Iterator<Item = &[T]> {
    std::iter::from_fn(move || {
        let mut bytes = 0;
        let end = list.iter().take(PIECE_FILES).take_while(|one| {
            let room = bytes < PIECE_BYTES;
            bytes += size(one);
            room
        });
        let (piece, rest) = list.split_at(end.count());
        list = rest;
        (!piece.is_empty()).then_some(piece)
    })
}

fn read_piece(piece: &Piece<'_>, done: impl Fn(u64)) -> Seen {
    let mut seen = Seen::default();
    match piece {
        Piece::Loose(folder, files) => {
            for source in *files {
                let bytes = source.len();
                let kind = kinds::of(&source.extension(), outermost(folder, source));
                seen.1.add(source.root, row(kind), "loose", 1);
                seen.1.add(source.root, row(kind), "bytes", bytes);
                let name = source.name();
                look(&mut seen, source, kind, &name, || read_loose(source, kind));
                if kind.extension != "bsa" {
                    done(bytes);
                }
            }
        }
        Piece::Packed(source, archive, entries) => {
            let mut file = File::open(&source.path);
            for entry in *entries {
                let bytes = u64::from(entry.stored_size());
                let folder = entry
                    .path()
                    .split_once(['\\', '/'])
                    .map(|(folder, _)| folder);
                let kind = kinds::of(extension(entry.path()), folder);
                seen.1.add(source.root, row(kind), "packed", 1);
                seen.1.add(source.root, row(kind), "bytes", bytes);
                look(&mut seen, source, kind, entry.path(), || {
                    let file = file.as_mut().map_err(|_| readers::UNREADABLE)?;
                    let bytes = archive.extract(file, entry, MOST_BYTES);
                    bytes.map_err(|error| readers::packed_class(&error))
                });
                done(bytes);
            }
        }
    }
    seen
}

/// The outermost folder below `folder` that a file lies in, when it does not lie right in it.
fn outermost<'a>(folder: &Path, source: &'a Source) -> Option<&'a str> {
    let below = source.path.strip_prefix(folder).ok()?.parent()?;
    below.components().next()?.as_os_str().to_str()
}

/// The extension of a path in an archive: what is behind the last dot of its file name.
fn extension(path: &str) -> &str {
    let name = path.rsplit('\\').next().unwrap_or(path);
    name.rsplit_once('.').map_or("", |(_, extension)| extension)
}

fn read_loose(source: &Source, kind: Kind) -> Result<Vec<u8>, &'static str> {
    let most = match kind.extension {
        "esm" | "esp" => u64::from(u32::MAX),
        _ => MOST_BYTES,
    };
    let mut bytes = Vec::new();
    let file = File::open(&source.path).map_err(|_| readers::UNREADABLE)?;
    let read = file.take(most + 1).read_to_end(&mut bytes);
    read.map_err(|_| readers::UNREADABLE)?;
    if bytes.len() as u64 > most {
        return Err(readers::TOO_LARGE);
    }
    Ok(bytes)
}

/// Gives a file to the reader of its kind, when `nvdata` has one, and counts what came out. `name` is that of the file.
fn look(
    (findings, table): &mut Seen,
    source: &Source,
    kind: Kind,
    name: &str,
    bytes: impl FnOnce() -> Result<Vec<u8>, &'static str>,
) {
    findings.checked(source.root);
    let Some(reader) = readers::of(kind) else {
        return;
    };
    // A reader that panics leaves this behind.
    let mut outcome = Outcome::refused(readers::PANICKED);
    guarded(findings, "every_file", source, |_| {
        outcome = match bytes() {
            Ok(bytes) if bytes.is_empty() => Outcome::refused(readers::EMPTY),
            Ok(bytes) => reader(&bytes, source.root, name),
            Err(why) => Outcome::refused(why),
        };
    });
    let root = source.root;
    // A kind with a reader has all three numbers, also those that are 0.
    for column in ["whole", "part", "refused"] {
        table.add(root, row(kind), column, 0);
    }
    match outcome {
        Outcome::Refused(why) => {
            table.add(root, row(kind), "refused", 1);
            table.add(root, [REFUSED_ROWS, kind.extension, why, ""], "files", 1);
        }
        Outcome::Read(left, parts) => {
            let whole = if left.keys().all(|(_, why)| readers::is_no_loss(why)) {
                "whole"
            } else {
                "part"
            };
            table.add(root, row(kind), whole, 1);
            for ((what, why), times) in left {
                let row = [LEFT_OUT_ROWS, what, why, kind.extension];
                table.add(root, row, "files", 1);
                table.add(root, row, "times", times);
            }
            for ((what, which), parts) in parts {
                if kind.extension == "dds" {
                    table.add(root, [TEXTURE_ROWS, what, which, ""], "files", 1);
                    continue;
                }
                let row = [PART_ROWS, what, which, ""];
                table.add(root, row, "files", 1);
                table.add(root, row, "parts", parts);
            }
        }
    }
}

/// Notes how long a part of the lane took, for all roots together.
pub fn add_time(table: &mut Table, what: &'static str, took: Duration, bytes: u64) {
    let row = [TIME_ROWS, what, "", ""];
    let took = u64::try_from(took.as_millis()).unwrap_or(u64::MAX);
    table.add(RootKind::Game, row, "milliseconds", took);
    table.add(RootKind::Game, row, "bytes", bytes);
}
