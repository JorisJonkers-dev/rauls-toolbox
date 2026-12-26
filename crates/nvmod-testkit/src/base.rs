// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-testkit
#![allow(clippy::missing_panics_doc, clippy::must_use_candidate)]
//! Builds a fake base copy of the game (a Steam, GOG or Epic folder) and snapshots a folder tree, in code. The
//! storefront markers are the ones `docs/research/nv-rs-build-and-install.md` of NV-Linux-Modding describes for
//! the three stores; the executable is a synthetic PE file, never a real one.

use nvdata_testkit::{PeBuilder, write_file};
use nvplay_contract::game::Game;
use std::collections::BTreeMap;
use std::path::Path;

/// Which storefront the fake base copy looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Store {
    /// `steam_api.dll` next to the executable.
    Steam,
    /// `goggame-<number>.info` and `goglog.ini`.
    Gog,
    /// A `.egstore` folder.
    Epic,
    /// No marker of any store.
    Unknown,
}

/// The files of a fake copy of one game. They are written out here and not read from the tables of the shipped crates,
/// so that a wrong name there does not make a test pass.
struct Names {
    program: &'static str,
    main_file: &'static str,
    version: [u16; 4],
    gog: &'static str,
    /// The loader and the library of the script extender, and the version of the library.
    extender: ([&'static str; 2], [u16; 4]),
    /// What the common patcher leaves beside the program.
    backup: &'static str,
}

const fn names(game: Game) -> Names {
    match game {
        Game::NewVegas => Names {
            program: "FalloutNV.exe",
            main_file: "FalloutNV.esm",
            version: [1, 4, 0, 525],
            gog: "goggame-1454587428.info",
            extender: (["nvse_loader.exe", "nvse_1_4.dll"], [0, 6, 4, 0]),
            backup: "FalloutNV_backup.exe",
        },
        Game::Fallout3 => Names {
            program: "Fallout3.exe",
            main_file: "Fallout3.esm",
            version: [1, 7, 0, 3],
            gog: "goggame-1454315831.info",
            extender: (["fose_loader.exe", "fose_1_7.dll"], [0, 1, 3, 2]),
            backup: "Fallout3_backup.exe",
        },
    }
}

/// A fake base copy to write into a folder.
#[derive(Debug, Clone)]
#[allow(clippy::struct_excessive_bools)] // each is one file that a copy has or lacks
pub struct BaseBuilder {
    game: Game,
    store: Store,
    version: [u16; 4],
    patched_4gb: bool,
    executable: bool,
    data_dir: bool,
    extender: bool,
    backup: bool,
}

impl BaseBuilder {
    fn new(store: Store) -> BaseBuilder {
        BaseBuilder {
            game: Game::NewVegas,
            store,
            version: names(Game::NewVegas).version,
            patched_4gb: false,
            executable: true,
            data_dir: true,
            extender: false,
            backup: false,
        }
    }

    /// A copy of `game`, with its supported executable version, instead of one of New Vegas.
    #[must_use]
    pub fn of(mut self, game: Game) -> BaseBuilder {
        self.game = game;
        self.version = names(game).version;
        self
    }

    /// Put the loader and the library of the script extender beside the executable.
    #[must_use]
    pub fn with_extender(mut self) -> BaseBuilder {
        self.extender = true;
        self
    }

    /// Put the copy beside the executable that a patcher leaves there.
    #[must_use]
    pub fn with_backup(mut self) -> BaseBuilder {
        self.backup = true;
        self
    }

    /// A Steam copy with the supported executable version.
    pub fn steam() -> BaseBuilder {
        Self::new(Store::Steam)
    }

    /// A GOG copy with the supported executable version.
    pub fn gog() -> BaseBuilder {
        Self::new(Store::Gog)
    }

    /// An Epic copy.
    pub fn epic() -> BaseBuilder {
        Self::new(Store::Epic)
    }

    /// A copy that shows no storefront marker.
    pub fn unknown() -> BaseBuilder {
        Self::new(Store::Unknown)
    }

    /// Set the executable's file version.
    #[must_use]
    pub fn exe_version(mut self, version: [u16; 4]) -> BaseBuilder {
        self.version = version;
        self
    }

    /// Make the executable large address aware, as a 4GB-patched one is.
    #[must_use]
    pub fn patched_4gb(mut self) -> BaseBuilder {
        self.patched_4gb = true;
        self
    }

    /// Leave the executable out.
    #[must_use]
    pub fn without_executable(mut self) -> BaseBuilder {
        self.executable = false;
        self
    }

    /// Leave the `Data` folder out.
    #[must_use]
    pub fn without_data(mut self) -> BaseBuilder {
        self.data_dir = false;
        self
    }

    /// Write the copy into `root`.
    pub fn write(&self, root: &Path) {
        let names = names(self.game);
        let program = |version: [u16; 4], patched: bool| {
            PeBuilder::exe()
                .versions(version, version)
                .large_address_aware(patched)
                .build()
        };
        if self.executable {
            let exe = program(self.version, self.patched_4gb);
            write_file(root, names.program, &exe);
        }
        if self.backup {
            write_file(root, names.backup, &program(self.version, false));
        }
        if self.extender {
            let ([loader, library], version) = names.extender;
            write_file(root, loader, &program(version, false));
            let library_bytes = PeBuilder::dll().versions(version, version).build();
            write_file(root, library, &library_bytes);
        }
        if self.data_dir {
            write_file(
                root,
                &format!("Data/{}", names.main_file),
                b"synthetic master",
            );
        }
        match self.store {
            Store::Steam => write_file(root, "steam_api.dll", b"synthetic steam api"),
            Store::Gog => {
                write_file(root, names.gog, b"{}");
                write_file(root, "goglog.ini", b"[GOG]");
            }
            Store::Epic => write_file(root, ".egstore/manifest.item", b"{}"),
            Store::Unknown => {}
        }
    }
}

/// Every file under `root` (relative path with `/`) with its bytes, and every folder as an empty entry ending in
/// `/`. Two snapshots are equal when the trees are byte for byte the same.
pub fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(dir: &Path, prefix: &str, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).expect("read dir").flatten() {
            let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
            let path = entry.path();
            if path.is_dir() {
                out.insert(format!("{name}/"), Vec::new());
                walk(&path, &format!("{name}/"), out);
            } else {
                out.insert(name, std::fs::read(&path).expect("read file"));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, "", &mut out);
    out
}
