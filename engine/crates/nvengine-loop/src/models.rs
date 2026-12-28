// SPDX-License-Identifier: GPL-3.0-only

//! [`ModelFiles`]: the model files of a game, for what holds a body in the simulation, and its animations, for the way
//! that a body goes in one. [`read_places`] reads those of the furniture before anybody sits down.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufReader, Read as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};
use std::thread::Builder;

use nvdata_bsa::lod_error::Error as ArchiveError;
use nvdata_bsa::lod_reader::Archive;
use nvdata_vfs::{ArchiveListing, SourceKind, VPath, Vfs};
use nvsim_game::{Models, Simulation, files_of_places};

/// The most bytes of one model. The largest ones of a game have a few million; a file above this is a mistake.
const MOST: u64 = 256 * 1024 * 1024;

/// An archive of the plan whose index was read.
#[derive(Debug)]
pub struct Opened {
    /// Its path as the plan has it, by which `nvdata-vfs` knows it.
    name: String,
    index: Archive,
}

impl Opened {
    /// The archives of these paths, in their order. One that cannot be read is left out, and the log names it.
    pub fn all(paths: &[String]) -> Vec<Self> {
        let opened = paths.iter().filter_map(|name| {
            let index = File::open(name)
                .map_err(|error| error.to_string())
                .and_then(|file| {
                    let index = Archive::open(&mut BufReader::new(file));
                    index.map_err(|error| error.to_string())
                });
            match index {
                Ok(index) => Some(Self {
                    name: name.clone(),
                    index,
                }),
                Err(reason) => {
                    let archive = Path::new(name).file_name().unwrap_or_default();
                    tracing::warn!(
                        archive = %archive.display(),
                        reason,
                        "an archive cannot be read, so nothing in it holds a body"
                    );
                    None
                }
            }
        });
        opened.collect()
    }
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

/// Where the copy of a file is that wins.
#[derive(Debug)]
enum Place {
    /// On the disk.
    Loose(PathBuf),
    /// In the archive with this number, under this name.
    Packed(usize, String),
}

/// Where every model and every animation of a game is.
///
/// It exists because the simulation reads a file of the game by its path, and the crate with the files for the picture,
/// `nvengine-assets`, builds on this one. Which copy wins says `nvdata-vfs` for both.
#[derive(Debug, Default)]
pub struct ModelFiles {
    places: BTreeMap<VPath, Place>,
    archives: Vec<Opened>,
}

impl ModelFiles {
    /// The models and the animations among all files of the game. `archives` are those that `files` was made with.
    pub fn of(files: Vfs, archives: Vec<Opened>) -> Self {
        let is_model = |path: &VPath| {
            let path = Path::new(path.as_str());
            path.extension()
                .is_some_and(|extension| extension == "nif" || extension == "kf")
        };
        let models = files.into_paths().filter(|(path, _)| is_model(path));
        let places = models.filter_map(|(path, mut copies)| {
            let winner = copies.pop()?;
            let place = match (winner.disk_path, winner.kind) {
                (Some(file), _) => Place::Loose(file),
                (None, SourceKind::Archive(_)) => {
                    let mut names = archives.iter().map(|archive| &archive.name);
                    let archive = names.position(|name| *name == winner.source)?;
                    Place::Packed(archive, winner.spelling)
                }
                (None, _) => return None,
            };
            Some((path, place))
        });
        Self {
            places: places.collect(),
            archives,
        }
    }

    /// The bytes of the model or the animation with this path, in any case and with either separator.
    ///
    /// # Errors
    ///
    /// Returns the I/O error when nobody has the file, when it is too large, or when it cannot be read.
    pub fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        let path = VPath::new(path).map_err(|error| io::Error::other(error.to_string()))?;
        match self.places.get(&path).ok_or(io::ErrorKind::NotFound)? {
            Place::Loose(file) => {
                let mut bytes = Vec::new();
                File::open(file)?.take(MOST + 1).read_to_end(&mut bytes)?;
                if bytes.len() as u64 > MOST {
                    return Err(io::ErrorKind::FileTooLarge.into());
                }
                Ok(bytes)
            }
            Place::Packed(archive, name) => {
                let Opened { name: file, index } = &self.archives[*archive];
                let entry = index.find(name).ok_or(io::ErrorKind::NotFound)?;
                let read = index.extract(&mut File::open(file)?, entry, MOST);
                read.map_err(|error| match error {
                    ArchiveError::Io(kind) => kind.into(),
                    error => io::Error::other(error.to_string()),
                })
            }
        }
    }
}

/// Reads what people have to know of the furniture of a game and of its animations, on a thread of its own, while the rest of
/// the game is made. Then no tick waits for one of these files.
///
/// A tick that comes earlier reads what it needs itself, so no result depends on the thread. It ends with the game.
pub fn read_places(simulation: &Simulation) {
    let files = files_of_places(simulation.sim().world().stores().forms());
    let models = Arc::downgrade(simulation.models());
    let thread = Builder::new().name("places".to_owned());
    let reads = thread.spawn(move || {
        let count = files.len();
        let read = read_while_there(&files, &models);
        tracing::debug!(read, count, "the files of the places of people are read");
    });
    if let Err(error) = reads {
        tracing::warn!(%error, "the places of people are read when somebody needs them");
    }
}

/// Reads these files until nobody has the models any more, and gives how many it has read.
fn read_while_there(files: &[Arc<str>], models: &Weak<Models>) -> usize {
    let read = files.iter().map_while(|file| {
        models.upgrade()?.warm_place(file);
        Some(())
    });
    read.count()
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;
    use nvdata_testkit::tempdir::write_file;
    use nvdata_vfs::VfsBuilder;

    use super::*;

    #[test]
    fn the_simulation_gets_the_models_and_the_animations_and_nothing_else() {
        let root = TempDir::new("engine-model-files");
        for name in ["Sits.KF", "Chair.nif", "Chair.dds"] {
            write_file(root.path(), &format!("Meshes/Made/{name}"), name.as_bytes());
        }
        let files = VfsBuilder::new().loose_folder("game", root.path()).build();
        let models = ModelFiles::of(files, Vec::new());
        let read = |name: &str| models.read(&format!("meshes\\made\\{name}")).ok();
        assert_eq!(read("sits.kf"), Some(b"Sits.KF".to_vec()));
        assert_eq!(read("chair.nif"), Some(b"Chair.nif".to_vec()));
        assert_eq!(read("chair.dds"), None);
    }

    #[test]
    fn nobody_reads_on_for_a_game_that_is_gone() {
        let models = Arc::new(Models::default());
        let files = ["meshes\\made\\chair.nif", "meshes\\made\\sits.kf"].map(Arc::from);
        assert_eq!(read_while_there(&files, &Arc::downgrade(&models)), 2);
        let gone = Arc::downgrade(&models);
        drop(models);
        assert_eq!(read_while_there(&files, &gone), 0);
    }
}
