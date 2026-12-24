// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-gen
//! Reading game assets by path: loose files over archives, as the game finds them.

use nvbase_files::{CaseFold, Links, OsFs, Walk, Want, resolve_ci};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use nvdata_bsa::lod_reader::{Archive, Entry};
use nvdata_vfs::lod_resolve::{
    ArchiveListing, ConflictRule, Listing, Location, MARKER_READER, Resolver, marker_name,
};

/// Something that can hand over a file by its game path (relative to the data folder).
pub trait Assets: Sync {
    /// The bytes of `path` (case-insensitive, either separator), or `None` when no source has it.
    fn read(&self, path: &str) -> Option<Vec<u8>>;
}

/// Why a texture could not be loaded: no source has the file, or a source has it and it cannot be decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextureFault {
    /// No loose file or archive holds the path.
    Missing,
    /// The file exists, the decoder refused it (the text says why).
    Unreadable(String),
}

/// Read and decode the largest level of the texture at `path` (block-compressed, or uncompressed 16, 24 or 32 bit).
///
/// # Errors
/// [`TextureFault::Missing`] when no source has the file, [`TextureFault::Unreadable`] when it does not decode.
pub fn read_texture(assets: &dyn Assets, path: &str) -> Result<nvdata_dds::Image, TextureFault> {
    let bytes = assets.read(path).ok_or(TextureFault::Missing)?;
    nvdata_dds::decode_image(&bytes).map_err(|e| TextureFault::Unreadable(e.to_string()))
}

/// The warning for a texture that could not be loaded; `what` names its use, `tail` what happens instead.
#[must_use]
pub fn texture_warning(what: &str, path: &str, fault: &TextureFault, tail: &str) -> String {
    match fault {
        TextureFault::Missing => format!("{what} {path} not found{tail}"),
        TextureFault::Unreadable(why) => {
            format!("{what} {path} found but not readable ({why}){tail}")
        }
    }
}

/// Largest single asset read: a texture or model larger than this is treated as missing.
const MAX_ASSET: u64 = 256 * 1024 * 1024;

/// The data folder: loose files under `meshes` and `textures`, and the archives next to the plugins.
pub struct FolderAssets {
    root: PathBuf,
    resolver: Resolver,
    archives: Vec<(PathBuf, Archive)>,
    loose: HashMap<String, PathBuf>,
}

impl FolderAssets {
    /// Index `data`: every `.bsa` in it and every file below its `meshes` and `textures` folders. `plugins` are
    /// the plugin names in load order (archives load with the plugin that shares their name). When the folder has
    /// the script extender plugin JIP LN, an archive with an empty `.override` file next to it replaces the archives
    /// loaded before it; without that plugin the file changes nothing.
    ///
    /// # Errors
    /// A message when the folder cannot be read.
    pub fn open(data: &Path, plugins: &[String]) -> Result<Self, String> {
        let mut listing = Listing::default();
        let mut archives = Vec::new();
        let mut names: Vec<_> = std::fs::read_dir(data)
            .map_err(|e| format!("cannot read the data folder: {e}"))?
            .flatten()
            .collect();
        let files: HashSet<String> = names
            .iter()
            .map(|e| e.file_name().to_string_lossy().to_lowercase())
            .collect();
        names.retain(|e| {
            e.path()
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("bsa"))
        });
        names.sort_by_key(std::fs::DirEntry::file_name);
        for entry in names {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let Ok(file) = File::open(&path) else {
                continue;
            };
            let Ok(archive) = Archive::open(&mut BufReader::new(file)) else {
                continue;
            };
            let marker = files.contains(&marker_name(&name).to_lowercase());
            listing
                .archives
                .push(ArchiveListing::from_archive(&name, &archive, marker));
            archives.push((path, archive));
        }
        let mut loose = HashMap::new();
        for top in ["meshes", "textures"] {
            let Some(dir) = find_dir(data, top) else {
                continue;
            };
            let walked = Walk::new().links(Links::Follow).run(&OsFs, &dir);
            for file in walked.into_iter().flat_map(|w| w.files) {
                let rel = format!("{top}/{}", file.rel);
                loose.insert(rel.clone(), file.path);
                listing.loose.push(rel);
            }
        }
        let reader = Path::new(MARKER_READER);
        let rule = match resolve_ci(&OsFs, data, reader, Want::File, CaseFold::Ascii) {
            Some(_) => ConflictRule::OverrideMarker,
            None => ConflictRule::FirstWins,
        };
        let resolver = Resolver::new(&listing, plugins, rule);
        Ok(Self {
            root: data.to_path_buf(),
            resolver,
            archives,
            loose,
        })
    }
}

/// Where the file the game would read for a path comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Winner {
    /// No loose file and no archive has it.
    Missing,
    /// A loose file in the data folder (it beats every archive).
    Loose,
    /// A file inside the archive of this file name.
    Archive(String),
}

impl FolderAssets {
    /// Which source wins `path` (case-insensitive, either separator) as the game resolves files: loose files over
    /// archives, and of two archives the one `nvdata-vfs` calls the stronger (the one loaded first, unless JIP LN and
    /// a marker change that; not verified in the game).
    #[must_use]
    pub fn winner(&self, path: &str) -> Winner {
        match self.resolver.resolve(path) {
            None => Winner::Missing,
            Some(Location::Loose(_)) => Winner::Loose,
            Some(Location::Archive { archive, .. }) => self
                .archives
                .get(*archive)
                .and_then(|(file, _)| file.file_name())
                .map_or(Winner::Missing, |n| {
                    Winner::Archive(n.to_string_lossy().into_owned())
                }),
        }
    }
}

impl FolderAssets {
    /// Whether an archive that `own` does not skip holds `path`: the files the game ships, as opposed to what a mod
    /// put loose in the data folder or in an archive of its own. `own` is given each archive's file name.
    #[must_use]
    pub fn shipped(&self, path: &str, skip: &dyn Fn(&str) -> bool) -> bool {
        self.shipped_entry(path, skip).is_some()
    }

    /// The bytes of `path` from an archive that `skip` does not name (see [`FolderAssets::shipped`]); of several
    /// the one that wins, as in [`FolderAssets::winner`].
    #[must_use]
    pub fn shipped_read(&self, path: &str, skip: &dyn Fn(&str) -> bool) -> Option<Vec<u8>> {
        let (file, parsed, entry) = self.shipped_entry(path, skip)?;
        let mut reader = BufReader::new(File::open(file).ok()?);
        parsed.extract(&mut reader, entry, MAX_ASSET).ok()
    }

    fn shipped_entry(
        &self,
        path: &str,
        skip: &dyn Fn(&str) -> bool,
    ) -> Option<(&Path, &Archive, &Entry)> {
        let strongest_first = self.resolver.archives_weakest_first().iter().rev();
        strongest_first.copied().find_map(|index| {
            let (file, archive) = self.archives.get(index)?;
            let name = file.file_name()?.to_string_lossy();
            if skip(&name) {
                return None;
            }
            Some((file.as_path(), archive, archive.find(path)?))
        })
    }
}

fn find_dir(parent: &Path, name: &str) -> Option<PathBuf> {
    nvbase_files::find_ci(&OsFs, parent, name, Want::Dir, CaseFold::Ascii)
}

impl Assets for FolderAssets {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        match self.resolver.resolve(path)? {
            Location::Loose(listed) => {
                let file = self.loose.get(listed)?;
                debug_assert!(file.starts_with(&self.root));
                if std::fs::metadata(file).ok()?.len() > MAX_ASSET {
                    return None;
                }
                std::fs::read(file).ok()
            }
            Location::Archive { archive, path } => {
                let (file, parsed) = self.archives.get(*archive)?;
                let entry = parsed.find(path)?;
                let mut reader = BufReader::new(File::open(file).ok()?);
                parsed.extract(&mut reader, entry, MAX_ASSET).ok()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Assets, FolderAssets, Winner};
    use lodwright_testkit::bsa::BsaBuilder;
    use std::path::{Path, PathBuf};

    const SHARED: &str = "textures\\made\\up.dds";

    /// A data folder of its own for `tag`, with one archive per entry that holds [`SHARED`] with the bytes given.
    fn data_folder(tag: &str, archives: &[(&str, &[u8])]) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("lodwright-assets-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (name, bytes) in archives {
            std::fs::write(
                dir.join(name),
                BsaBuilder::new().file(SHARED, bytes).build(),
            )
            .unwrap();
        }
        dir
    }

    fn open(dir: &Path, plugins: &[&str]) -> FolderAssets {
        let plugins: Vec<String> = plugins.iter().map(|p| (*p).to_owned()).collect();
        FolderAssets::open(dir, &plugins).unwrap()
    }

    #[test]
    fn of_two_plugin_archives_the_one_loaded_first_supplies_the_file() {
        let dir = data_folder("plugins", &[("A.bsa", b"from a"), ("B.bsa", b"from b")]);
        for (order, winner, bytes) in [
            (["A.esp", "B.esp"], "A.bsa", b"from a"),
            (["B.esp", "A.esp"], "B.bsa", b"from b"),
        ] {
            let assets = open(&dir, &order);
            assert_eq!(assets.winner(SHARED), Winner::Archive(winner.to_owned()));
            assert_eq!(assets.read(SHARED).unwrap(), bytes);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_archive_of_the_game_beats_that_of_a_mod_and_a_loose_file_beats_both() {
        let dir = data_folder(
            "game",
            &[("Fallout - Made up.bsa", b"game"), ("Mod.bsa", b"mod")],
        );
        let assets = open(&dir, &["Mod.esp"]);
        assert_eq!(
            assets.winner(SHARED),
            Winner::Archive("Fallout - Made up.bsa".to_owned())
        );
        assert_eq!(assets.read(SHARED).unwrap(), b"game");
        std::fs::create_dir_all(dir.join("textures/made")).unwrap();
        std::fs::write(dir.join("textures/made/up.dds"), b"loose").unwrap();
        let assets = open(&dir, &["Mod.esp"]);
        assert_eq!(assets.winner(SHARED), Winner::Loose);
        assert_eq!(assets.read(SHARED).unwrap(), b"loose");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_marked_archive_replaces_that_of_the_game_only_when_jip_ln_is_there_to_read_the_marker() {
        let dir = data_folder(
            "marker",
            &[("Fallout - Made up.bsa", b"game"), ("Mod.bsa", b"mod")],
        );
        let winner = || open(&dir, &["Mod.esp"]).winner(SHARED);
        let (game, own) = ("Fallout - Made up.bsa".to_owned(), "Mod.bsa".to_owned());
        std::fs::write(dir.join("mod.OVERRIDE"), b"").unwrap();
        assert_eq!(winner(), Winner::Archive(game.clone()), "no JIP LN");
        std::fs::create_dir_all(dir.join("nvse/Plugins")).unwrap();
        std::fs::write(dir.join("nvse/Plugins/JIP_nvse.dll"), b"made up").unwrap();
        assert_eq!(winner(), Winner::Archive(own));
        std::fs::remove_file(dir.join("mod.OVERRIDE")).unwrap();
        std::fs::write(dir.join("Mod.bsa.override"), b"").unwrap();
        assert_eq!(winner(), Winner::Archive(game), "not the marker's name");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_shipped_file_comes_from_the_winning_archive_that_is_not_skipped() {
        let dir = data_folder(
            "shipped",
            &[
                ("Fallout - Made up.bsa", b"first"),
                ("Late.bsa", b"later"),
                ("Own.bsa", b"own"),
            ],
        );
        let assets = open(&dir, &["Own.esm", "Late.esm"]);
        let read = |skip: &[&str]| assets.shipped_read(SHARED, &|name| skip.contains(&name));
        assert_eq!(read(&[]).unwrap(), b"first");
        assert_eq!(
            read(&["Fallout - Made up.bsa"]).unwrap(),
            b"own",
            "loaded before Late"
        );
        assert_eq!(
            read(&["Fallout - Made up.bsa", "Own.bsa"]).unwrap(),
            b"later"
        );
        assert!(!assets.shipped(SHARED, &|_| true));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
