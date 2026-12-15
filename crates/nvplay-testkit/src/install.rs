// SPDX-License-Identifier: GPL-3.0-only

//! A synthetic install on disk.

use std::fs;
use std::path::{Path, PathBuf};

use nvdata_testkit::PeBuilder;
use nvplay_install::{Game, Install, StoreKind};

/// Builds a synthetic install: a root folder with a `Data` folder and the files a test names.
#[derive(Debug, Clone)]
pub struct InstallTree {
    root: PathBuf,
    files: Vec<(PathBuf, Vec<u8>)>,
    executable: Option<(Game, [u16; 4])>,
}

/// The file version of the executable that [`InstallTree::write`] makes unless the test says otherwise. Made up.
pub const DEFAULT_VERSION: [u16; 4] = [1, 0, 0, 1];

impl InstallTree {
    /// An install at `root`, which should lie inside a temporary folder.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            files: Vec::new(),
            executable: Some((Game::NewVegas, DEFAULT_VERSION)),
        }
    }

    /// Makes the executable of `game` with `version` as its file version. Without this call the install has the
    /// executable of New Vegas at [`DEFAULT_VERSION`]. The file is a made-up program file with a version resource.
    #[must_use]
    pub fn executable(mut self, game: Game, version: [u16; 4]) -> Self {
        self.executable = Some((game, version));
        self
    }

    /// Writes no executable: the folder has a `Data` folder and is not an install.
    #[must_use]
    pub fn without_executable(mut self) -> Self {
        self.executable = None;
        self
    }

    /// Adds a file below the root. `path` uses `/` between its parts.
    #[must_use]
    pub fn root_file(mut self, path: &str, bytes: &[u8]) -> Self {
        self.files.push((PathBuf::from(path), bytes.to_vec()));
        self
    }

    /// Adds a file below the `Data` folder. `path` uses `/` between its parts.
    #[must_use]
    pub fn data_file(mut self, path: &str, bytes: &[u8]) -> Self {
        self.files
            .push((Path::new("Data").join(path), bytes.to_vec()));
        self
    }

    /// Writes the install and returns its description.
    ///
    /// # Panics
    ///
    /// Panics when a folder or a file cannot be written. A test cannot go on without them.
    #[must_use]
    pub fn write(self) -> Install {
        let data_folder = self.root.join("Data");
        fs::create_dir_all(&data_folder).expect("create the data folder");
        for (path, bytes) in &self.files {
            let path = self.root.join(path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("create a folder of the install");
            }
            fs::write(&path, bytes).expect("write a file of the install");
        }
        let (game, version) = self.executable.unwrap_or((Game::NewVegas, DEFAULT_VERSION));
        let executable = self.root.join(game.executable_name());
        if self.executable.is_some() {
            let bytes = PeBuilder::exe().versions(version, version).build();
            fs::write(&executable, bytes).expect("write the executable of the install");
        }
        Install {
            store: StoreKind::Folder,
            root: self.root,
            data_folder,
            game,
            executable,
            version: self.executable.map(|_| {
                let [a, b, c, d] = version;
                format!("{a}.{b}.{c}.{d}")
            }),
        }
    }
}
