// SPDX-License-Identifier: GPL-3.0-only

//! The one place where the engine gets a file of the game.

use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io::{self, BufReader, Read as _};
use std::path::{Path, PathBuf};

use nvdata_bsa::lod_error::Error as ArchiveError;
use nvdata_bsa::lod_reader::Archive;
use nvdata_vfs::{
    ArchiveListing, ArchiveTier, PathRefused, Problem, Provider, SourceKind, VPath, Vfs, VfsBuilder,
};

/// The most bytes of one file. The largest texture that `nvdata-dds` reads, with a byte for each
/// pixel and all its levels, fits; a file above it is a mistake.
pub const MAX_FILE: u64 = 512 * 1024 * 1024;

/// Where the files of the game are. Which copy of a file wins is not decided here: `nvdata-vfs`
/// decides it from this order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Layers {
    /// Folders of loose files with the name of their mod, the lowest priority first. The first one
    /// is the folder of the game.
    pub folders: Vec<(String, PathBuf)>,
    /// Archives in the order in which the game loads them.
    pub archives: Vec<PathBuf>,
    /// The folder of the files that the game or a mod wrote at run time.
    pub overwrite: Option<PathBuf>,
}

/// Who provides a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceName {
    /// The mod, by the name that [`Layers::folders`] gives it.
    pub mod_name: String,
    /// The archive that holds the file, when it is not a loose one.
    pub archive: Option<String>,
}

impl fmt::Display for SourceName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.mod_name)?;
        match &self.archive {
            Some(archive) => write!(f, " ({archive})"),
            None => Ok(()),
        }
    }
}

/// Why a file of the game cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetError {
    /// No mod has the file.
    Missing,
    /// The text is not the path of a file of the game.
    Path(PathRefused),
    /// The file cannot be read from the disk.
    Read(io::ErrorKind),
    /// The file is larger than [`MAX_FILE`].
    TooLarge,
    /// The archive is damaged, or the file in it is.
    Archive(ArchiveError),
    /// No converter reads files with this extension.
    NoConverter(String),
    /// The converter refused the file.
    Format(String),
    /// The converter stopped with a panic, which is a mistake in the engine.
    Crashed,
}

impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => f.write_str("no mod has the file"),
            Self::Path(reason) => reason.fmt(f),
            Self::Read(kind) => write!(f, "the file cannot be read: {kind}"),
            Self::TooLarge => write!(f, "the file is larger than {MAX_FILE} bytes"),
            Self::Archive(error) => write!(f, "the archive: {error}"),
            Self::NoConverter(extension) => {
                write!(f, "the engine does not read `{extension}` files here")
            }
            Self::Format(reason) => f.write_str(reason),
            Self::Crashed => f.write_str("the engine failed on the file"),
        }
    }
}

impl std::error::Error for AssetError {}

/// A file of the game that cannot be used, and whose it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetProblem {
    /// The path of the file, in the one spelling of `nvdata-vfs` when it is a path.
    pub path: String,
    /// Who provides it, when somebody does.
    pub from: Option<SourceName>,
    /// What is wrong.
    pub reason: AssetError,
}

/// An archive whose index was read.
#[derive(Debug)]
struct Opened {
    /// Its path as text. `nvdata-vfs` knows it by this name, because two mods may have an archive
    /// of the same file name.
    name: String,
    path: PathBuf,
    from: SourceName,
    index: Archive,
}

impl ArchiveListing for Opened {
    fn name(&self) -> &str {
        &self.name
    }

    fn files(&self) -> Vec<String> {
        let entries = self.index.entries().iter();
        entries.map(|entry| entry.path().to_owned()).collect()
    }
}

/// Opens files of the game by their path, and names the mod that provides each.
///
/// Every method takes `&self`, so many threads can read at the same time.
#[derive(Debug, Default)]
pub struct AssetSource {
    vfs: Vfs,
    /// The folder of the game itself.
    game: Option<PathBuf>,
    /// The names of the folders, the lowest priority first.
    mods: Vec<String>,
    archives: HashMap<String, Opened>,
    refused: Vec<AssetProblem>,
}

fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// The mod of an archive is the one whose folder it is in.
fn owner(path: &Path, folders: &[(String, PathBuf)]) -> SourceName {
    let folder = path.parent().unwrap_or(path);
    let known = folders.iter().find(|(_, root)| root == folder);
    SourceName {
        mod_name: known.map_or_else(|| file_name(folder), |(name, _)| name.clone()),
        archive: Some(file_name(path)),
    }
}

fn read_index(path: &Path) -> Result<Archive, AssetError> {
    let file = File::open(path).map_err(|error| AssetError::Read(error.kind()))?;
    Archive::open(&mut BufReader::new(file)).map_err(AssetError::Archive)
}

fn read_loose(path: &Path) -> Result<Vec<u8>, AssetError> {
    let read = || {
        let mut bytes = Vec::new();
        let file = File::open(path)?;
        file.take(MAX_FILE + 1).read_to_end(&mut bytes)?;
        io::Result::Ok(bytes)
    };
    let bytes = read().map_err(|error| AssetError::Read(error.kind()))?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(AssetError::TooLarge);
    }
    Ok(bytes)
}

fn extract(archive: &Path, index: &Archive, name: &str) -> Result<Vec<u8>, AssetError> {
    let entry = index.find(name).ok_or(AssetError::Missing)?;
    // A file of its own for each read, so that the threads do not wait for each other.
    let mut file = File::open(archive).map_err(|error| AssetError::Read(error.kind()))?;
    let read = index.extract(&mut file, entry, MAX_FILE);
    read.map_err(|error| match error {
        ArchiveError::TooLarge { .. } => AssetError::TooLarge,
        ArchiveError::Io(kind) => AssetError::Read(kind),
        error => AssetError::Archive(error),
    })
}

impl AssetSource {
    /// Looks through the folders and reads the index of every archive. This takes a while for a
    /// large game, so it belongs in the start of the engine and not in a frame.
    ///
    /// An archive that cannot be read is left out whole, and [`AssetSource::refused`] names it.
    #[must_use]
    pub fn mount(layers: &Layers) -> Self {
        let mut builder = VfsBuilder::new();
        for (name, root) in &layers.folders {
            builder = builder.loose_folder(name, root);
        }
        if let Some(root) = &layers.overwrite {
            builder = builder.overwrite_folder(root);
        }
        let mut archives = HashMap::new();
        let mut refused = Vec::new();
        for path in &layers.archives {
            let name = path.to_string_lossy().into_owned();
            let from = owner(path, &layers.folders);
            match read_index(path) {
                Ok(index) => {
                    let opened = Opened {
                        name: name.clone(),
                        path: path.clone(),
                        from,
                        index,
                    };
                    // One tier for all: the order of the layers is already the one of loading.
                    builder = builder.archive(ArchiveTier::Plugin, &opened);
                    archives.insert(name, opened);
                }
                Err(reason) => {
                    tracing::warn!(
                        "mod" = from.mod_name,
                        archive = from.archive,
                        reason = %reason,
                        "an archive cannot be read, so its files are missing"
                    );
                    refused.push(AssetProblem {
                        path: file_name(path),
                        from: Some(from),
                        reason,
                    });
                }
            }
        }
        Self {
            vfs: builder.build(),
            game: layers.folders.first().map(|(_, root)| root.clone()),
            mods: layers
                .folders
                .iter()
                .map(|(name, _)| name.clone())
                .collect(),
            archives,
            refused,
        }
    }

    /// The archives that could not be read.
    #[must_use]
    pub fn refused(&self) -> &[AssetProblem] {
        &self.refused
    }

    /// What was found in the folders and archives and cannot be a file of the game.
    #[must_use]
    pub fn problems(&self) -> &[Problem] {
        self.vfs.problems()
    }

    /// The path of every file of the game, in the order of the paths, for what a record names by its
    /// folder.
    pub fn paths(&self) -> impl Iterator<Item = &VPath> {
        self.vfs.winners().map(|(path, _)| path)
    }

    /// The path of every file in this folder and deeper in it, in the order of the paths. The folder is in lower case, with a
    /// slash at its end.
    pub fn below(&self, folder: &str) -> impl Iterator<Item = &str> {
        self.vfs.below(folder).map(|(path, _)| path.as_str())
    }

    /// The place of a mod in the order of the folders. The files that were written at run time come last.
    #[must_use]
    pub fn place_of(&self, mod_name: &str) -> usize {
        let mut mods = self.mods.iter();
        let place = mods.position(|name| name == mod_name);
        place.unwrap_or(self.mods.len())
    }

    /// The mods that bring this file, in the order in which they count: that of the last one is used. What lies in the folder of
    /// the game is not among them, and neither is an archive that a mod puts in the place of one of the game.
    #[must_use]
    pub fn mods_with(&self, path: &str) -> Vec<String> {
        let game = self.game.as_deref();
        let is_of_the_game = |copy: &Provider| match (self.archive_of(copy), &copy.disk_path) {
            (Some(archive), _) => {
                let name = archive.path.file_name();
                name.zip(game)
                    .is_some_and(|(name, game)| game.join(name).exists())
            }
            (None, Some(file)) => game.is_some_and(|game| file.starts_with(game)),
            (None, None) => false,
        };
        let copies = self.vfs.providers(path).iter();
        copies
            .filter(|copy| !is_of_the_game(copy))
            .map(|copy| {
                let archive = self.archive_of(copy);
                archive.map_or(&copy.source, |archive| &archive.from.mod_name)
            })
            .cloned()
            .collect()
    }

    fn winner(&self, path: &str) -> Result<&Provider, AssetError> {
        VPath::new(path).map_err(AssetError::Path)?;
        self.vfs.winner(path).ok_or(AssetError::Missing)
    }

    fn archive_of(&self, provider: &Provider) -> Option<&Opened> {
        match provider.kind {
            SourceKind::Archive(_) => self.archives.get(&provider.source),
            SourceKind::Loose | SourceKind::Overwrite => None,
        }
    }

    /// Who provides the file at `path`: the owner of the copy that wins. `None` when nobody does.
    #[must_use]
    pub fn provider(&self, path: &str) -> Option<SourceName> {
        let provider = self.winner(path).ok()?;
        Some(self.archive_of(provider).map_or_else(
            || SourceName {
                mod_name: provider.source.clone(),
                archive: None,
            },
            |opened| opened.from.clone(),
        ))
    }

    /// Whether the copy of the file at `path` that wins comes from a mod and not from the game itself. It does not when nobody
    /// has the file.
    ///
    /// What lies in the folder of the game, loose or in an archive, is the game's. But a loose file there that covers one in an
    /// archive there counts as that of a mod, because somebody put it there by hand. The original files of the kind that this is
    /// asked for, such as the menus, lie in archives `[hypothesis]` (C44 of `specs/menus/menu-files.md`), so a loose one that
    /// covers nothing stays the game's.
    ///
    /// A copy with the same bytes as one of the game is the game's too, whoever brings it: Tale of Two Wastelands has larger
    /// archives in the place of those of the game, and the menus in them are the same ones `[observed]`. To compare them this reads
    /// the disk.
    #[must_use]
    pub fn is_of_a_mod(&self, path: &str) -> bool {
        let Ok(winner) = self.winner(path) else {
            return false;
        };
        let game = self.game.as_deref();
        let is_in_the_game = |file: &Path| game.is_some_and(|game| file.starts_with(game));
        let is_packed_by_the_game = |copy| {
            let opened = self.archive_of(copy)?;
            Some(is_in_the_game(&opened.path))
        };
        let copies = self.vfs.providers(path);
        let is_of_the_game = is_packed_by_the_game(winner).unwrap_or_else(|| {
            let is_there = winner.disk_path.as_deref().is_some_and(is_in_the_game);
            let mut copies = copies.iter();
            is_there && !copies.any(|copy| is_packed_by_the_game(copy) == Some(true))
        });
        if is_of_the_game {
            return false;
        }
        let (others, bytes) = (&copies[..copies.len() - 1], self.read(winner));
        let is_the_same = |copy: Result<Vec<u8>, AssetError>| copy.is_ok() && copy == bytes;
        let is_in_another = others.iter().any(|copy| {
            let loose = copy.disk_path.as_deref().is_some_and(is_in_the_game);
            (loose || is_packed_by_the_game(copy) == Some(true)) && is_the_same(self.read(copy))
        });
        !is_in_another && !self.in_what_it_replaces(winner).is_some_and(is_the_same)
    }

    /// The bytes of the file in the archive of the game that has the name of the one with this copy. Only one archive of a name is
    /// ever open, so nobody else has them.
    fn in_what_it_replaces(&self, copy: &Provider) -> Option<Result<Vec<u8>, AssetError>> {
        let archive = self.archive_of(copy)?.path.file_name()?;
        let archive = self.game.as_ref()?.join(archive);
        let index = read_index(&archive).ok()?;
        Some(extract(&archive, &index, &copy.spelling))
    }

    /// The bytes of the file at `path`, in any case and with either separator: the copy that wins.
    ///
    /// This reads the disk. In a frame, ask [`AssetLoader`](crate::AssetLoader) instead.
    ///
    /// # Errors
    ///
    /// Returns [`AssetError`] when nobody has the file, when it is too large, or when it cannot be
    /// read. A copy that loses is never used in its place.
    pub fn open(&self, path: &str) -> Result<Vec<u8>, AssetError> {
        self.read(self.winner(path)?)
    }

    fn read(&self, copy: &Provider) -> Result<Vec<u8>, AssetError> {
        if let Some(path) = &copy.disk_path {
            return read_loose(path);
        }
        let opened = self.archive_of(copy).ok_or(AssetError::Missing)?;
        extract(&opened.path, &opened.index, &copy.spelling)
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;
    use nvdata_testkit::lod_bsa::BsaBuilder;
    use nvdata_testkit::modfolder::ModFolder;

    use super::*;

    const FILE: &str = "textures/made/up.dds";

    fn folder(dir: &TempDir, name: &str, files: &[(&str, &[u8])]) -> (String, PathBuf) {
        let folder = ModFolder::new(dir.path().join(name));
        let add = |folder: ModFolder, file: &(&str, &[u8])| folder.file(file.0, file.1);
        (name.to_owned(), files.iter().fold(folder, add).write())
    }

    /// Writes an archive with one file into the folder of a mod.
    fn archive(root: &Path, name: &str, path: &str, bytes: &[u8]) -> PathBuf {
        let archive = root.join(name);
        std::fs::write(&archive, BsaBuilder::new().file(path, bytes).build()).unwrap();
        archive
    }

    #[test]
    fn a_loose_file_of_the_last_mod_wins_in_any_spelling() {
        let dir = TempDir::new("assets-loose");
        let layers = Layers {
            folders: vec![
                folder(&dir, "Game", &[("Textures/Made/UP.dds", b"game")]),
                folder(&dir, "Low", &[(FILE, b"low")]),
                folder(&dir, "High", &[("textures/MADE/up.DDS", b"high")]),
            ],
            ..Layers::default()
        };
        let source = AssetSource::mount(&layers);
        assert_eq!(source.open("TEXTURES\\made\\Up.dds").unwrap(), b"high");
        assert_eq!(source.provider(FILE).unwrap().to_string(), "High");
    }

    #[test]
    fn every_path_is_there_once_and_in_order() {
        let dir = TempDir::new("assets-paths");
        let layers = Layers {
            folders: vec![
                folder(&dir, "Low", &[("Sound/B.wav", b"low"), (FILE, b"low")]),
                folder(&dir, "Mid", &[("sound/a.wav", b"mid")]),
                folder(&dir, "High", &[("SOUND/b.WAV", b"high")]),
            ],
            ..Layers::default()
        };
        let source = AssetSource::mount(&layers);
        let paths: Vec<_> = source.paths().map(VPath::as_str).collect();
        assert_eq!(paths, ["sound/a.wav", "sound/b.wav", FILE]);
    }

    #[test]
    fn a_file_in_an_archive_is_read_and_named_with_the_mod_of_the_archive() {
        let dir = TempDir::new("assets-archive");
        let game = folder(&dir, "Game", &[]);
        let roads = folder(&dir, "Better Roads", &[]);
        let bytes: Vec<u8> = (0..=255).cycle().take(5000).collect();
        let packed = BsaBuilder::new().compressed().file(FILE, &bytes).build();
        let archive = roads.1.join("Roads.bsa");
        std::fs::write(&archive, packed).unwrap();
        let source = AssetSource::mount(&Layers {
            folders: vec![game, roads],
            archives: vec![archive],
            ..Layers::default()
        });
        assert_eq!(source.open(FILE).unwrap(), bytes);
        let provider = source.provider(FILE).unwrap();
        assert_eq!(provider.to_string(), "Better Roads (Roads.bsa)");
    }

    #[test]
    fn a_file_is_that_of_a_mod_when_somebody_put_it_over_the_one_of_the_game() {
        let dir = TempDir::new("assets-of-a-mod");
        let (packed, loose, by_hand) = ("menus/packed.xml", "menus/loose.xml", "menus/by hand.xml");
        let game = folder(&dir, "Game", &[(loose, b"game"), (by_hand, b"by hand")]);
        let bells = folder(&dir, "Bells", &[("menus/bells.xml", b"bells")]);
        let covers = folder(&dir, "Covers", &[("Menus\\Covered.xml", b"covers")]);
        let mut archives = Vec::new();
        // An archive of a mod below a loose file of the game does not make that one the mod's.
        archives.push(archive(&bells.1, "loose.bsa", loose, b"bells"));
        for (name, file) in [("a", packed), ("b", by_hand), ("c", "menus/covered.xml")] {
            archives.push(archive(&game.1, &format!("{name}.bsa"), file, b"game"));
        }
        let of_bells = archive(&bells.1, "bells.bsa", "menus/in bells.xml", b"bells");
        archives.push(of_bells);
        let (_, written) = folder(&dir, "Written", &[("menus/written.xml", b"written")]);
        let source = AssetSource::mount(&Layers {
            folders: vec![game, bells, covers],
            archives,
            overwrite: Some(written),
        });
        for file in [packed, loose, "menus/nobody.xml"] {
            assert!(!source.is_of_a_mod(file), "{file}");
        }
        for file in [
            by_hand,
            "MENUS\\By Hand.xml",
            "menus/bells.xml",
            "menus/covered.xml",
            "menus/in bells.xml",
            "menus/written.xml",
        ] {
            assert!(source.is_of_a_mod(file), "{file}");
        }
    }

    #[test]
    fn the_mods_that_bring_a_file_are_named_with_the_one_that_counts_last() {
        let dir = TempDir::new("assets-all-mods");
        let menu = "menus/all.xml";
        let game = folder(&dir, "Game", &[(menu, b"game")]);
        let bells = folder(&dir, "Bells", &[("Menus/ALL.xml", b"bells")]);
        let (packs, pots) = (folder(&dir, "Packs", &[]), folder(&dir, "Pots", &[]));
        let written = folder(&dir, "Written", &[("menus/sub/own.xml", b"own")]).1;
        archive(&game.1, "Misc.bsa", menu, b"game");
        let archives = vec![
            archive(&packs.1, "Packs.bsa", "menus/other.xml", b"packs"),
            // It stands in the place of an archive of the game, as those of a game in another one do.
            archive(&pots.1, "Misc.bsa", "menus/other.xml", b"pots"),
        ];
        let source = AssetSource::mount(&Layers {
            folders: vec![game, bells, packs, pots],
            archives,
            overwrite: Some(written),
        });
        assert_eq!(source.mods_with(menu), ["Bells"]);
        assert_eq!(source.mods_with("menus/other.xml"), ["Packs"]);
        assert_eq!(source.mods_with("menus/nobody.xml"), [""; 0]);
        let below: Vec<_> = source.below("menus/").collect();
        assert_eq!(below, [menu, "menus/other.xml", "menus/sub/own.xml"]);
        assert_eq!(source.below("menus/sub/").count(), 1);
        assert_eq!(source.below("menu/").count(), 0);
        let places = ["Bells", "Pots", "overwrite"].map(|of| source.place_of(of));
        assert_eq!(places, [1, 3, 4]);
    }

    #[test]
    fn a_file_that_a_mod_brings_as_the_game_has_it_is_that_of_the_game() {
        let dir = TempDir::new("assets-the-same");
        let [same, other, new] = ["menus/same.xml", "menus/other.xml", "menus/new.xml"];
        let game = folder(&dir, "Game", &[]);
        let loose: [(&str, &[u8]); 2] = [("menus/a.xml", b"game"), ("menus/b.xml", b"bells")];
        let bells = folder(&dir, "Bells", &loose);
        let pack = |root: &Path, name: &str, files: &[(&str, &str)]| {
            let add = |all: BsaBuilder, file: &(&str, &str)| all.file(file.0, file.1.as_bytes());
            let packed = files.iter().fold(BsaBuilder::new(), add).build();
            std::fs::write(root.join(name), packed).unwrap();
            root.join(name)
        };
        // Of two archives with one name, only that of the mod is open. It brings more than that of the game.
        pack(&game.1, "Misc.bsa", &[(same, "game"), (other, "game")]);
        let misc = [(same, "game"), (other, "bells"), (new, "game")];
        let misc = pack(&bells.1, "Misc.bsa", &misc);
        let both = [("menus/a.xml", "game"), ("menus/b.xml", "game")];
        let both = pack(&game.1, "Both.bsa", &both);
        let source = AssetSource::mount(&Layers {
            folders: vec![game, bells],
            archives: vec![both, misc],
            ..Layers::default()
        });
        for file in [same, "menus/a.xml"] {
            assert!(!source.is_of_a_mod(file), "{file}");
        }
        for file in [other, new, "menus/b.xml"] {
            assert!(source.is_of_a_mod(file), "{file}");
        }
    }

    #[test]
    fn archives_of_one_name_in_two_mods_are_kept_apart() {
        let dir = TempDir::new("assets-names");
        let (a, b) = (folder(&dir, "A", &[]), folder(&dir, "B", &[]));
        let archives = vec![
            archive(&a.1, "Main.bsa", "meshes/a.nif", b"of a"),
            archive(&b.1, "Main.bsa", "meshes/b.nif", b"of b"),
        ];
        let source = AssetSource::mount(&Layers {
            folders: vec![a, b],
            archives,
            ..Layers::default()
        });
        assert_eq!(source.open("meshes/a.nif").unwrap(), b"of a");
        assert_eq!(source.open("meshes/b.nif").unwrap(), b"of b");
        let provider = source.provider("meshes/a.nif").unwrap();
        assert_eq!(provider.mod_name, "A");
    }

    #[test]
    fn of_two_archives_the_one_that_nvdata_vfs_names_is_read() {
        struct Names(&'static str);
        impl ArchiveListing for Names {
            fn name(&self) -> &str {
                self.0
            }
            fn files(&self) -> Vec<String> {
                vec![FILE.to_owned()]
            }
        }
        // The rule may change there; here only the answer counts.
        let rule = VfsBuilder::new()
            .archive(ArchiveTier::Plugin, &Names("first"))
            .archive(ArchiveTier::Plugin, &Names("second"))
            .build();
        let expected = &rule.winner(FILE).unwrap().source;

        let dir = TempDir::new("assets-two");
        let game = folder(&dir, "Game", &[]);
        let archives = ["first", "second"]
            .map(|name| archive(&game.1, &format!("{name}.bsa"), FILE, name.as_bytes()));
        let source = AssetSource::mount(&Layers {
            folders: vec![game],
            archives: archives.to_vec(),
            ..Layers::default()
        });
        assert_eq!(source.open(FILE).unwrap(), expected.as_bytes());
    }

    #[test]
    fn a_loose_file_wins_over_an_archive_and_a_file_of_the_overwrite_folder_over_both() {
        let dir = TempDir::new("assets-kinds");
        let game = folder(&dir, "Game", &[(FILE, b"loose")]);
        let mut layers = Layers {
            archives: vec![archive(&game.1, "Game.bsa", FILE, b"packed")],
            folders: vec![game],
            overwrite: None,
        };
        assert_eq!(AssetSource::mount(&layers).open(FILE).unwrap(), b"loose");
        layers.overwrite = Some(folder(&dir, "written", &[(FILE, b"written")]).1);
        let source = AssetSource::mount(&layers);
        assert_eq!(source.open(FILE).unwrap(), b"written");
        assert_eq!(source.provider(FILE).unwrap().mod_name, "overwrite");
    }

    #[test]
    fn a_damaged_archive_is_left_out_and_named_with_its_mod() {
        let dir = TempDir::new("assets-damaged");
        let good = folder(&dir, "Good", &[]);
        let bad = folder(&dir, "Bad", &[]);
        let whole = BsaBuilder::new().file("meshes/b.nif", b"b").build();
        let cut = bad.1.join("Cut.bsa");
        std::fs::write(&cut, &whole[..whole.len() - 8]).unwrap();
        let gone = bad.1.join("Gone.bsa");
        let source = AssetSource::mount(&Layers {
            archives: vec![cut, gone, archive(&good.1, "Good.bsa", FILE, b"good")],
            folders: vec![good, bad],
            ..Layers::default()
        });
        assert_eq!(source.open(FILE).unwrap(), b"good");
        assert_eq!(source.open("meshes/b.nif"), Err(AssetError::Missing));
        let refused: Vec<_> = source.refused().iter().collect();
        assert!(matches!(refused[0].reason, AssetError::Archive(_)));
        assert_eq!(refused[1].reason, AssetError::Read(io::ErrorKind::NotFound));
        let named = refused[0].from.as_ref().unwrap().to_string();
        assert_eq!(named, "Bad (Cut.bsa)");
    }

    #[test]
    fn a_file_that_nobody_has_or_that_is_no_path_is_an_error() {
        let source = AssetSource::default();
        assert_eq!(source.open(FILE), Err(AssetError::Missing));
        let outside = source.open("../secret").unwrap_err();
        assert_eq!(outside, AssetError::Path(PathRefused::ParentPart));
        assert_eq!(source.provider("../secret"), None);
    }

    #[test]
    fn a_file_that_went_away_is_an_error_and_not_the_copy_of_another_mod() {
        let dir = TempDir::new("assets-gone");
        let low = folder(&dir, "Low", &[(FILE, b"low")]);
        let high = folder(&dir, "High", &[(FILE, b"high")]);
        let file = high.1.join(FILE);
        let source = AssetSource::mount(&Layers {
            folders: vec![low, high],
            ..Layers::default()
        });
        std::fs::remove_file(file).unwrap();
        let error = source.open(FILE).unwrap_err();
        assert_eq!(error, AssetError::Read(io::ErrorKind::NotFound));
    }

    #[test]
    fn an_archive_in_a_folder_of_no_mod_is_named_by_that_folder() {
        let from = owner(Path::new("/made/up/Data/A.bsa"), &[]);
        assert_eq!(from.to_string(), "Data (A.bsa)");
    }

    #[test]
    fn an_archive_with_an_override_file_beside_it_wins_in_both_orders() {
        for (tag, order) in [("ab", ["Alpha", "Beta"]), ("ba", ["Beta", "Alpha"])] {
            let dir = TempDir::new(&format!("assets-override-{tag}"));
            let folders = order.map(|name| folder(&dir, name, &[]));
            let archives = folders
                .clone()
                .map(|(name, root)| archive(&root, &format!("{name}.bsa"), FILE, name.as_bytes()));
            let mut layers = Layers {
                folders: folders.to_vec(),
                archives: archives.to_vec(),
                ..Layers::default()
            };
            let winner = |layers: &Layers| {
                let source = AssetSource::mount(layers);
                let bytes = source.open(FILE).unwrap();
                (
                    String::from_utf8(bytes).unwrap(),
                    source.provider(FILE).unwrap().mod_name,
                )
            };
            let of = |name: &str| (name.to_owned(), name.to_owned());
            assert_eq!(winner(&layers), of(order[0]));
            let marker = format!("{}.override", order[1].to_uppercase());
            std::fs::write(folders[1].1.join(marker), b"").unwrap();
            assert_eq!(winner(&layers), of(order[1]));
            // The rule is that of `nvdata-vfs`: a loose file is above every archive.
            layers
                .folders
                .push(folder(&dir, "Loose", &[(FILE, b"Loose")]));
            assert_eq!(winner(&layers), of("Loose"));
        }
    }
}
