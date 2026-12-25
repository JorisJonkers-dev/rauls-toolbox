// SPDX-License-Identifier: GPL-3.0-only

//! The files of a generated LOD folder: those that lie in it, and those inside the archives that a packed run puts at
//! its top. A file inside an archive is read where it is, one at a time, so LOD of any size is checked without room
//! for a copy of it.

use std::collections::HashSet;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvdata_bsa::lod_reader::Archive;

use crate::verify::Finding;

/// The most bytes that are in memory for one file of LOD, of which one is read at a time. A file that claims more is
/// one that cannot be read.
const MAX_FILE: u64 = 256 * 1024 * 1024;

/// An archive with its table read.
#[derive(Debug)]
pub(crate) struct Opened {
    file: PathBuf,
    archive: Archive,
}

/// Where the bytes of a file of the folder are.
#[derive(Debug, Clone)]
pub(crate) enum LodFile {
    /// In a file of its own.
    Loose(PathBuf),
    /// In an archive, under this path.
    Packed(Arc<Opened>, String),
}

impl LodFile {
    /// The bytes; none when they cannot be read.
    pub(crate) fn read(&self) -> Option<Vec<u8>> {
        match self {
            Self::Loose(path) => {
                let small = std::fs::metadata(path).ok()?.len() <= MAX_FILE;
                small.then(|| std::fs::read(path).ok())?
            }
            Self::Packed(opened, path) => {
                let entry = opened.archive.find(path)?;
                let mut reader = BufReader::new(File::open(&opened.file).ok()?);
                opened.archive.extract(&mut reader, entry, MAX_FILE).ok()
            }
        }
    }
}

/// The files of a folder.
#[derive(Debug, Default)]
pub(crate) struct LodFiles {
    /// Each file by its path relative to the folder, with forward slashes. The path of a file in an archive is in lower
    /// case. Of two files with one path, the loose one is here, which is the one the game reads.
    pub(crate) files: Vec<(String, LodFile)>,
    /// The archives that cannot be read, with the reason.
    pub(crate) damaged: Vec<Finding>,
}

/// The name without the extension, and the extension, both in lower case, of a file at the top of the folder.
fn top_level(rel: &str) -> Option<(String, String)> {
    let lower = rel.to_ascii_lowercase();
    let (stem, extension) = lower.rsplit_once('.')?;
    (!stem.contains('/')).then(|| (stem.to_owned(), extension.to_owned()))
}

impl LodFiles {
    /// The files below `root`, in name order, and those of the archives in `root` itself. An archive, and the plugin and
    /// the marker that go with it, are how the LOD is packed and no part of it, so they are not in the list.
    pub(crate) fn below(root: &Path) -> Self {
        let walked = nvbase_files::Walk::new()
            .links(nvbase_files::Links::Follow)
            .run(&nvbase_files::OsFs, root);
        let found: Vec<_> = walked.into_iter().flat_map(|w| w.files).collect();
        let packed: HashSet<String> = found
            .iter()
            .filter_map(|f| top_level(&f.rel))
            .filter(|(_, extension)| extension == "bsa")
            .map(|(stem, _)| stem)
            .collect();
        let mut out = Self::default();
        let mut archives = Vec::new();
        for file in found {
            match top_level(&file.rel) {
                Some((_, extension)) if extension == "bsa" => archives.push((file.rel, file.path)),
                Some((stem, extension))
                    if packed.contains(&stem)
                        && ["esp", "override"].contains(&extension.as_str()) => {}
                _ => out.files.push((file.rel, LodFile::Loose(file.path))),
            }
        }
        let mut seen: HashSet<String> = out
            .files
            .iter()
            .map(|(rel, _)| rel.to_ascii_lowercase())
            .collect();
        for (rel, file) in archives {
            let opened = File::open(&file)
                .map_err(|e| e.to_string())
                .and_then(|f| Archive::open(&mut BufReader::new(f)).map_err(|e| e.to_string()));
            let archive = match opened {
                Ok(archive) => Arc::new(Opened { file, archive }),
                Err(why) => {
                    out.damaged.push(Finding {
                        path: rel,
                        problem: format!("not a readable archive: {why}"),
                    });
                    continue;
                }
            };
            for entry in archive.archive.entries() {
                let path = entry.path().replace('\\', "/").to_ascii_lowercase();
                if seen.insert(path.clone()) {
                    let inside = LodFile::Packed(Arc::clone(&archive), entry.path().to_owned());
                    out.files.push((path, inside));
                }
            }
        }
        out
    }

    /// The files below `root` by their path in lower case, those that `wanted` takes.
    pub(crate) fn by_name(
        root: &Path,
        wanted: impl Fn(&str) -> bool,
    ) -> std::collections::BTreeMap<String, LodFile> {
        Self::below(root).into_by_name(wanted)
    }

    /// The files by their path in lower case, those that `wanted` takes.
    pub(crate) fn into_by_name(
        self,
        wanted: impl Fn(&str) -> bool,
    ) -> std::collections::BTreeMap<String, LodFile> {
        self.files
            .into_iter()
            .map(|(rel, file)| (rel.to_ascii_lowercase(), file))
            .filter(|(rel, _)| wanted(rel))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{LodFile, LodFiles};
    use nvdata_bsa::lod_writer::{PackEntry, write};
    use std::path::PathBuf;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lod-files-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn archive(files: &[(&str, &[u8])]) -> Vec<u8> {
        let entries: Vec<PackEntry> = files
            .iter()
            .map(|(path, data)| PackEntry {
                path: (*path).to_owned(),
                data: data.to_vec(),
                compress: false,
            })
            .collect();
        write(&entries).unwrap()
    }

    fn names(files: &LodFiles) -> Vec<&str> {
        files.files.iter().map(|(name, _)| name.as_str()).collect()
    }

    #[test]
    fn the_loose_files_come_in_name_order_with_slash_paths_and_a_missing_folder_has_none() {
        let dir = temp("loose");
        std::fs::create_dir_all(dir.join("b")).unwrap();
        std::fs::write(dir.join("b/x.nif"), b"x").unwrap();
        std::fs::write(dir.join("a.dds"), b"a").unwrap();
        assert_eq!(names(&LodFiles::below(&dir)), ["a.dds", "b/x.nif"]);
        assert!(LodFiles::below(&dir.join("missing")).files.is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_files_of_every_archive_at_the_top_are_there_and_a_loose_one_goes_before_them() {
        let dir = temp("packed");
        let first = archive(&[
            ("meshes\\w\\one.nif", b"one"),
            ("meshes\\w\\two.nif", b"two"),
        ]);
        std::fs::write(dir.join("Made up.bsa"), first).unwrap();
        std::fs::write(
            dir.join("Made up - 2.bsa"),
            archive(&[("a\\three.dds", b"three")]),
        )
        .unwrap();
        for wrapper in ["Made up.esp", "Made up.override", "Made up - 2.override"] {
            std::fs::write(dir.join(wrapper), b"").unwrap();
        }
        std::fs::create_dir_all(dir.join("Meshes/w")).unwrap();
        std::fs::write(dir.join("Meshes/w/Two.nif"), b"loose").unwrap();
        std::fs::write(dir.join("Other.esp"), b"kept").unwrap();
        // An archive in a folder below is one that nothing reads.
        std::fs::write(dir.join("Meshes/w/deep.bsa"), b"deep").unwrap();
        let found = LodFiles::below(&dir);
        let mut listed = names(&found);
        listed.sort_unstable();
        assert_eq!(
            listed,
            [
                "Meshes/w/Two.nif",
                "Meshes/w/deep.bsa",
                "Other.esp",
                "a/three.dds",
                "meshes/w/one.nif"
            ]
        );
        assert_eq!(found.damaged.len(), 0);
        let by_name = LodFiles::by_name(&dir, |name| name.starts_with("meshes/w/t"));
        assert_eq!(
            by_name["meshes/w/two.nif"].read().as_deref(),
            Some(&b"loose"[..])
        );
        assert_eq!(by_name.len(), 1);
        let (_, one) = found
            .files
            .iter()
            .find(|(name, _)| name == "meshes/w/one.nif")
            .unwrap();
        assert!(matches!(one, LodFile::Packed(..)));
        assert_eq!(one.read().as_deref(), Some(&b"one"[..]));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_archive_that_cannot_be_read_is_named() {
        let dir = temp("damaged");
        std::fs::write(dir.join("Made up.bsa"), b"no archive").unwrap();
        let found = LodFiles::below(&dir);
        assert!(found.files.is_empty());
        assert_eq!(found.damaged[0].path, "Made up.bsa");
        assert!(
            found.damaged[0]
                .problem
                .starts_with("not a readable archive: "),
            "{}",
            found.damaged[0].problem
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
