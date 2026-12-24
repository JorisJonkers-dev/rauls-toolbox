// SPDX-License-Identifier: GPL-3.0-only

//! The readers: the file list of a mod folder and of its archives, the facts of its textures and
//! the texture paths of its meshes, through [`FileSystem`]. An edge file: it
//! reads and hands plain values to the pure functions. No decision is made here.

use std::fmt;
use std::io::Cursor;
use std::path::Path;

use nvbase_files::{FileSystem, OnError, Walk, WalkError};

use nvdata_bsa::Directory;
use nvmod_assets::{FileFacts, mesh_texture_paths, texture_facts};

/// The largest file read whole for its facts, in bytes. A bigger file has its size and no facts.
pub const MAX_FACTS_BYTES: u64 = 256 << 20;

/// A file of a mod: its path as the mod spells it (relative, `/` separated) and its size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModFile {
    /// The path relative to the mod folder, or inside the archive.
    pub path: String,
    /// The size in bytes (the stored size for a file in an archive).
    pub size: u64,
}

/// The files of one archive of a mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveFiles {
    /// The archive's path relative to the mod folder.
    pub archive: String,
    /// What its directory lists; empty when `problem` is set.
    pub files: Vec<ModFile>,
    /// Why the directory could not be read.
    pub problem: Option<String>,
}

/// Every file of a mod folder: the loose ones and those inside its archives.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModFiles {
    /// Loose files, in path order, archives themselves left out.
    pub loose: Vec<ModFile>,
    /// The archives at the top of the folder, in name order.
    pub archives: Vec<ArchiveFiles>,
}

/// Why a folder could not be listed.
#[derive(Debug)]
pub struct ReadError(pub String);

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ReadError {}

impl From<WalkError> for ReadError {
    fn from(error: WalkError) -> Self {
        Self(error.to_string())
    }
}

fn is_archive(rel: &str) -> bool {
    !rel.contains('/')
        && Path::new(rel)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("bsa"))
}

/// The directory of the archive at `path`, which has `size` bytes. The directory stands at the start of an archive, so
/// an archive of some gigabytes is not read whole: a part that is too short is read again, four times as long.
fn directory_of(fs: &dyn FileSystem, path: &Path, size: u64) -> Result<Directory, String> {
    let mut most = 1 << 20;
    loop {
        let start = fs
            .read_prefix(path, most)
            .map_err(|error| error.to_string())?;
        match nvdata_bsa::read_directory(&mut Cursor::new(&start), size) {
            Err(_) if most < size.min(MAX_FACTS_BYTES) => most *= 4,
            read => return read.map_err(|error| error.to_string()),
        }
    }
}

/// The files of the mod folder `root`: loose files (those `skip` names are left out, for the
/// metadata of a mod manager) and the directory of every `.bsa` archive at the top of the folder.
/// An archive that cannot be read is listed with its problem; the rest is still listed.
///
/// # Errors
///
/// [`ReadError`] when the folder itself cannot be walked.
pub fn read_mod_files(
    fs: &dyn FileSystem,
    root: &Path,
    skip: &dyn Fn(&str) -> bool,
) -> Result<ModFiles, ReadError> {
    let walked = Walk::new().on_error(OnError::Fail).run(fs, root)?;
    let mut result = ModFiles::default();
    for found in walked.files {
        if skip(&found.rel) {
            continue;
        }
        if is_archive(&found.rel) {
            result
                .archives
                .push(match directory_of(fs, &found.path, found.size) {
                    Ok(directory) => ArchiveFiles {
                        archive: found.rel,
                        files: directory
                            .files
                            .into_iter()
                            .map(|entry| ModFile {
                                path: entry.path,
                                size: u64::from(entry.size),
                            })
                            .collect(),
                        problem: None,
                    },
                    Err(problem) => ArchiveFiles {
                        archive: found.rel,
                        files: Vec::new(),
                        problem: Some(problem),
                    },
                });
        } else {
            result.loose.push(ModFile {
                path: found.rel,
                size: found.size,
            });
        }
    }
    Ok(result)
}

/// The facts of one loose file: its size and, for a texture the reader accepts, its dimensions
/// and format. A file that cannot be read has no facts at all (`None`).
#[must_use]
pub fn read_file_facts(fs: &dyn FileSystem, path: &Path) -> Option<FileFacts> {
    let size = fs.stat(path).ok()?.len;
    let texture = if size <= MAX_FACTS_BYTES {
        fs.read(path).ok().and_then(|bytes| texture_facts(&bytes))
    } else {
        None
    };
    Some(FileFacts { size, texture })
}

/// The texture paths a loose mesh names; none when it cannot be read or is too big.
#[must_use]
pub fn read_mesh_textures(fs: &dyn FileSystem, path: &Path) -> Vec<String> {
    match fs.stat(path) {
        Ok(meta) if meta.len <= MAX_FACTS_BYTES => fs
            .read(path)
            .map_or_else(|_| Vec::new(), |bytes| mesh_texture_paths(&bytes)),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::assert_is_empty)]
    use super::*;
    use nvbase_files::MemFs;
    use nvdata_testkit::BsaBuilder;

    fn names(files: &[ModFile]) -> Vec<&str> {
        files.iter().map(|file| file.path.as_str()).collect()
    }

    fn skip_none(_: &str) -> bool {
        false
    }

    #[test]
    fn loose_files_come_in_path_order_with_their_sizes() {
        let fs = MemFs::new()
            .file("/m/textures/b.dds", 5)
            .file("/m/Meshes/a.nif", 7);
        let files = read_mod_files(&fs, Path::new("/m"), &skip_none).unwrap();
        assert_eq!(names(&files.loose), ["Meshes/a.nif", "textures/b.dds"]);
        assert_eq!(files.loose[0].size, 7);
        assert!(files.archives.is_empty());
    }

    #[test]
    fn the_skip_function_leaves_metadata_out() {
        let fs = MemFs::new().file("/m/meta.ini", 1).file("/m/a.dds", 2);
        let files = read_mod_files(&fs, Path::new("/m"), &|rel: &str| rel == "meta.ini").unwrap();
        assert_eq!(names(&files.loose), ["a.dds"]);
    }

    #[test]
    fn an_archive_at_the_top_is_listed_by_its_directory_and_not_as_a_loose_file() {
        let bsa = BsaBuilder::new().file("textures\\roads\\a.dds", 4).bytes();
        let fs = MemFs::new()
            .file_bytes("/m/Pack.BSA", bsa)
            .file("/m/loose.dds", 3);
        let files = read_mod_files(&fs, Path::new("/m"), &skip_none).unwrap();
        assert_eq!(names(&files.loose), ["loose.dds"]);
        assert_eq!(files.archives.len(), 1);
        assert_eq!(files.archives[0].archive, "Pack.BSA");
        assert_eq!(names(&files.archives[0].files), ["textures/roads/a.dds"]);
        assert_eq!(files.archives[0].problem, None);
    }

    #[test]
    fn a_directory_longer_than_the_first_part_is_read_whole() {
        let name = |at: usize| format!("textures\\{at:05}{}.dds", "x".repeat(200));
        let bsa = (0..8000).fold(BsaBuilder::new(), |bsa, at| bsa.file(&name(at), 4));
        let bytes = bsa.bytes();
        assert!(bytes.len() > 1 << 20);
        let fs = MemFs::new().file_bytes("/m/Pack.bsa", bytes);
        let files = read_mod_files(&fs, Path::new("/m"), &skip_none).unwrap();
        assert_eq!(files.archives[0].problem, None);
        assert_eq!(files.archives[0].files.len(), 8000);
    }

    #[test]
    fn an_archive_that_is_not_one_is_a_problem_and_the_rest_is_still_listed() {
        let fs = MemFs::new()
            .file_bytes("/m/bad.bsa", b"not an archive".to_vec())
            .file("/m/a.dds", 2);
        let files = read_mod_files(&fs, Path::new("/m"), &skip_none).unwrap();
        assert_eq!(names(&files.loose), ["a.dds"]);
        assert!(files.archives[0].files.is_empty());
        assert!(files.archives[0].problem.is_some());
    }

    #[test]
    fn a_bsa_in_a_subfolder_is_a_loose_file_not_an_archive_of_the_mod() {
        let fs = MemFs::new().file("/m/sub/x.bsa", 9);
        let files = read_mod_files(&fs, Path::new("/m"), &skip_none).unwrap();
        assert_eq!(names(&files.loose), ["sub/x.bsa"]);
        assert!(files.archives.is_empty());
    }

    #[test]
    fn a_folder_that_cannot_be_walked_is_an_error_and_so_is_one_that_is_missing() {
        let locked = MemFs::new().unreadable("/m");
        assert!(read_mod_files(&locked, Path::new("/m"), &skip_none).is_err());
        let missing = MemFs::new();
        let error = read_mod_files(&missing, Path::new("/gone"), &skip_none).unwrap_err();
        assert!(error.to_string().contains("gone"), "{error}");
    }

    #[test]
    fn an_empty_folder_has_no_files() {
        let fs = MemFs::new().dir("/m");
        assert_eq!(
            read_mod_files(&fs, Path::new("/m"), &skip_none).unwrap(),
            ModFiles::default()
        );
    }

    #[test]
    fn facts_of_a_missing_file_are_none_and_of_a_non_texture_are_the_size_only() {
        let fs = MemFs::new().file_bytes("/m/a.txt", b"hello".to_vec());
        assert_eq!(read_file_facts(&fs, Path::new("/m/none.dds")), None);
        assert_eq!(
            read_file_facts(&fs, Path::new("/m/a.txt")),
            Some(FileFacts {
                size: 5,
                texture: None
            })
        );
    }

    #[test]
    fn a_mesh_that_cannot_be_read_names_no_texture() {
        let fs = MemFs::new().file_bytes("/m/a.nif", b"junk".to_vec());
        assert!(read_mesh_textures(&fs, Path::new("/m/a.nif")).is_empty());
        assert!(read_mesh_textures(&fs, Path::new("/m/none.nif")).is_empty());
    }
}
