// SPDX-License-Identifier: GPL-3.0-only

//! Where the files of films come from.

use std::fmt;
use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::PathBuf;
use std::sync::Arc;

use nvengine_assets::AssetSource;

/// The bytes of a file, to read them from any place. A long film is read piece by piece.
pub trait FilmBytes: Read + Seek + Send {}

impl<T: Read + Seek + Send> FilmBytes for T {}

/// Gives the files of films and of what belongs to them.
///
/// It exists so that a film does not know whether it is one of the game, of a mod or of the engine, and so that a test needs
/// no file. A path has `/` between its folders and is read in any case.
pub trait FilmFiles: Send + Sync + 'static {
    /// Whether there is such a file. It is asked in a frame, so it does not read the file.
    fn has(&self, path: &str) -> bool;

    /// Opens a file. This is asked on the thread of the film.
    ///
    /// # Errors
    ///
    /// Returns why it cannot be read.
    fn open(&self, path: &str) -> Result<Box<dyn FilmBytes>, String>;
}

/// The files of the game with its mods: the mod that wins has the file, as for every other one. It takes the whole file into
/// memory.
impl FilmFiles for AssetSource {
    fn has(&self, path: &str) -> bool {
        self.provider(path).is_some()
    }

    fn open(&self, path: &str) -> Result<Box<dyn FilmBytes>, String> {
        let bytes = Self::open(self, path).map_err(|error| error.to_string())?;
        Ok(Box::new(Cursor::new(bytes)))
    }
}

/// The files of the engine itself, in folders of the disk. A file is found by its exact name, and by that in lower case.
#[derive(Debug, Clone, Default)]
pub struct Folders(Vec<(String, PathBuf)>);

impl Folders {
    /// Adds a folder, whose files have this name before them, such as `pictures`.
    #[must_use]
    pub fn with(mut self, name: &str, folder: impl Into<PathBuf>) -> Self {
        self.0.push((name.to_lowercase(), folder.into()));
        self
    }

    fn find(&self, path: &str) -> Option<PathBuf> {
        let path = clean(path)?;
        let (name, rest) = path.split_once('/')?;
        let name = name.to_lowercase();
        let (_, folder) = self.0.iter().find(|(known, _)| *known == name)?;
        let file = |rest: &str| {
            rest.split('/')
                .fold(folder.clone(), |at, part| at.join(part))
        };
        let mut files = [file(rest), file(&rest.to_lowercase())].into_iter();
        files.find(|file| file.is_file())
    }
}

impl FilmFiles for Folders {
    fn has(&self, path: &str) -> bool {
        self.find(path).is_some()
    }

    fn open(&self, path: &str) -> Result<Box<dyn FilmBytes>, String> {
        let file = self.find(path).ok_or("there is no such file")?;
        let file = File::open(file).map_err(|error| error.to_string())?;
        Ok(Box::new(file))
    }
}

/// The path with `/` between its parts, when it stays below the folder where it begins and names a file there.
fn clean(path: &str) -> Option<String> {
    let path = path.replace('\\', "/");
    let is_name =
        |part: &str| !part.is_empty() && part != "." && part != ".." && !part.contains(':');
    path.split('/').all(is_name).then_some(path)
}

/// The file of a film, and those that belong to it.
#[derive(Clone)]
pub struct FilmFile {
    path: String,
    files: Arc<dyn FilmFiles>,
    less_motion: bool,
}

impl fmt::Debug for FilmFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilmFile")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl FilmFile {
    /// The file at this path.
    #[must_use]
    pub fn new(path: impl Into<String>, files: Arc<dyn FilmFiles>) -> Self {
        Self {
            path: path.into(),
            files,
            less_motion: false,
        }
    }

    /// The same file for a player who wants less motion on the screen.
    #[must_use]
    pub const fn with_less_motion(mut self, less_motion: bool) -> Self {
        self.less_motion = less_motion;
        self
    }

    /// Whether the player wants less motion on the screen. A film that is made up of pictures changes them without a fade then.
    #[must_use]
    pub const fn less_motion(&self) -> bool {
        self.less_motion
    }

    /// Its path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Its bytes.
    ///
    /// # Errors
    ///
    /// Returns why it cannot be read.
    pub fn open(&self) -> Result<Box<dyn FilmBytes>, String> {
        self.files.open(&self.path)
    }

    /// All bytes of a file that belongs to the film, which has at most `most` of them. Its name is counted from the folder of the
    /// film, or from the top of all files when it begins with `/`.
    ///
    /// # Errors
    ///
    /// Returns why it cannot be read, with its name.
    pub fn read(&self, name: &str, most: u64) -> Result<Vec<u8>, String> {
        let named = |reason: &str| format!("{name}: {reason}");
        let path = match (name.strip_prefix('/'), self.path.rsplit_once('/')) {
            (Some(name), _) => clean(name),
            (None, Some((folder, _))) => clean(name).map(|name| format!("{folder}/{name}")),
            (None, None) => clean(name),
        };
        let path = path.ok_or_else(|| named("this is no name of a file"))?;
        let file = self.files.open(&path).map_err(|reason| named(&reason))?;
        all(file, most).map_err(|reason| named(&reason))
    }
}

/// All bytes of a file, of which it has at most `most`.
pub fn all(file: Box<dyn FilmBytes>, most: u64) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let read = file.take(most + 1).read_to_end(&mut bytes);
    read.map_err(|error| error.to_string())?;
    if bytes.len() as u64 > most {
        return Err(format!("the file has more than {most} bytes"));
    }
    Ok(bytes)
}

#[cfg(test)]
pub mod tests {
    use std::collections::BTreeMap;

    use nvdata_testkit::TempDir;

    use super::*;

    /// Files in memory.
    #[derive(Debug, Default)]
    pub struct Made(pub BTreeMap<String, Vec<u8>>);

    impl Made {
        pub fn with(mut self, path: &str, bytes: impl Into<Vec<u8>>) -> Self {
            self.0.insert(path.to_owned(), bytes.into());
            self
        }

        pub fn film(self, path: &str) -> FilmFile {
            FilmFile::new(path, Arc::new(self))
        }
    }

    impl FilmFiles for Made {
        fn has(&self, path: &str) -> bool {
            self.0.contains_key(&path.to_lowercase())
        }

        fn open(&self, path: &str) -> Result<Box<dyn FilmBytes>, String> {
            let bytes = self.0.get(&path.to_lowercase());
            let bytes = bytes.ok_or("there is no such file")?;
            Ok(Box::new(Cursor::new(bytes.clone())))
        }
    }

    #[test]
    fn a_film_finds_what_lies_beside_it_and_from_the_top_and_nothing_outside() {
        let files = Made::default()
            .with("video/mine/one.jpg", *b"beside")
            .with("pictures/two.jpg", *b"top");
        let film = files.film("video/mine/my.film");
        assert_eq!(film.read("one.jpg", 6), Ok(b"beside".to_vec()));
        assert_eq!(film.read("/pictures/two.jpg", 6), Ok(b"top".to_vec()));
        let large = film.read("one.jpg", 5).unwrap_err();
        assert_eq!(large, "one.jpg: the file has more than 5 bytes");
        for name in [
            "../../pictures/two.jpg",
            "..\\one.jpg",
            "",
            "//x",
            "C:/x",
            "a/./b",
        ] {
            let refused = film.read(name, 6).unwrap_err();
            assert!(refused.ends_with("this is no name of a file"), "{refused}");
        }
        assert!(film.read("three.jpg", 6).is_err());
    }

    #[test]
    fn a_folder_of_the_engine_has_its_files_below_its_name() {
        let dir = TempDir::new("film-folders");
        std::fs::create_dir(dir.path().join("deep")).unwrap();
        std::fs::write(dir.path().join("deep").join("a.film"), b"film").unwrap();
        std::fs::write(dir.path().join("Mine.film"), b"film").unwrap();
        let folders = Folders::default().with("films", dir.path());
        assert!(folders.has("films/deep/a.film") && folders.has("Films\\deep\\A.film"));
        assert!(folders.has("films/Mine.film"));
        assert!(!folders.has("films/deep") && !folders.has("films/b.film"));
        assert!(!folders.has("films/../films/deep/a.film") && !folders.has("a.film"));
        let bytes = all(folders.open("films/deep/a.film").unwrap(), 9);
        assert_eq!(bytes, Ok(b"film".to_vec()));
        assert!(folders.open("films/b.film").is_err());
    }
}
