// SPDX-License-Identifier: GPL-3.0-only
//! What to build: the game flavour, the size class and the seed.

/// The game a synthetic install stands in for. The names of the executable and of the base master are the ones the
/// tools look for (a fact of how they detect a copy); everything else in an install is made up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Game {
    /// A New Vegas-like install.
    NewVegas,
    /// A Fallout 3-like install.
    Fallout3,
}

impl Game {
    /// The file name of the executable.
    #[must_use]
    pub fn exe_name(self) -> &'static str {
        match self {
            Game::NewVegas => "FalloutNV.exe",
            Game::Fallout3 => "Fallout3.exe",
        }
    }

    /// The file name of the base master.
    #[must_use]
    pub fn master_name(self) -> &'static str {
        match self {
            Game::NewVegas => "FalloutNV.esm",
            Game::Fallout3 => "Fallout3.esm",
        }
    }

    /// The file version of the executable the tools accept (the one `raul` calls supported for New Vegas).
    #[must_use]
    pub fn exe_version(self) -> [u16; 4] {
        match self {
            Game::NewVegas => [1, 4, 0, 525],
            Game::Fallout3 => [1, 7, 0, 3],
        }
    }

    /// The archive names the installers check for when they decide a folder is this game (meshes, textures,
    /// voices). They are file names the tools look for; the archives hold generated stand-ins.
    #[must_use]
    pub fn archive_names(self) -> [&'static str; 3] {
        match self {
            Game::NewVegas => [
                "Fallout - Meshes.bsa",
                "Fallout - Textures.bsa",
                "Fallout - Voices1.bsa",
            ],
            Game::Fallout3 => [
                "Fallout - Meshes.bsa",
                "Fallout - Textures.bsa",
                "Fallout - Voices.bsa",
            ],
        }
    }

    /// The made-up add-on masters of this flavour, in load order after the base master.
    #[must_use]
    pub fn addon_names(self) -> [&'static str; 2] {
        match self {
            Game::NewVegas => ["SynthAddonNV1.esm", "SynthAddonNV2.esm"],
            Game::Fallout3 => ["SynthAddonF31.esm", "SynthAddonF32.esm"],
        }
    }

    /// The name of the main worldspace (made up).
    #[must_use]
    pub fn world_name(self) -> &'static str {
        match self {
            Game::NewVegas => "SynthLandNV",
            Game::Fallout3 => "SynthLandF3",
        }
    }

    /// The name of the made-up folder an install sits in (a store library folder holds it).
    #[must_use]
    pub fn folder_name(self) -> &'static str {
        match self {
            Game::NewVegas => "Synth Vault NV",
            Game::Fallout3 => "Synth Vault F3",
        }
    }
}

/// How big a world is, from a unit test (milliseconds) to a stress run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Size {
    /// 3 by 3 cells, one mod: a unit test.
    Tiny,
    /// 8 by 8 cells, three mods.
    Small,
    /// 24 by 24 cells, twelve mods.
    Medium,
    /// 64 by 64 cells (4 096), 150 mods and 150 small plugins on top, an archive of 32 MiB: for the slow group.
    Large,
}

/// The numbers a [`Size`] stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Params {
    /// Exterior cells along x.
    pub cells_w: i32,
    /// Exterior cells along y.
    pub cells_h: i32,
    /// Placed references per exterior cell, on average.
    pub refs_per_cell: u32,
    /// Interior cells in the base master.
    pub interiors: u32,
    /// Mod plugins that edit the main world.
    pub mods: u32,
    /// Further small plugins that only add a few records (load order bulk).
    pub filler_plugins: u32,
    /// Bytes of one archive entry of generated data (0 for none), for archives past the size where streaming
    /// matters.
    pub filler_bytes: usize,
}

impl Size {
    /// The numbers of this size class.
    #[must_use]
    pub fn params(self) -> Params {
        let (w, refs, interiors, mods, filler, bytes) = match self {
            Size::Tiny => (3, 6, 1, 1, 0, 0),
            Size::Small => (8, 12, 3, 3, 0, 0),
            Size::Medium => (24, 20, 8, 12, 0, 0),
            Size::Large => (64, 24, 40, 150, 150, 32 << 20),
        };
        Params {
            cells_w: w,
            cells_h: w,
            refs_per_cell: refs,
            interiors,
            mods,
            filler_plugins: filler,
            filler_bytes: bytes,
        }
    }
}

/// One world to build: deterministic per seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spec {
    /// The seed every random choice comes from.
    pub seed: u64,
    /// The game flavour.
    pub game: Game,
    /// The size class.
    pub size: Size,
}

impl Spec {
    /// A spec with the given parts.
    #[must_use]
    pub fn new(game: Game, size: Size, seed: u64) -> Self {
        Self { seed, game, size }
    }
}
