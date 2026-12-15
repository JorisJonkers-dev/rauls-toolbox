// SPDX-License-Identifier: GPL-3.0-only
//! The declarative description of a synthetic world: plain data, no bytes. The writers in [`crate::render`] and
//! [`crate::write`] turn it into files, and a test compares what a reader finds in those files with this model.

use lodwright_testkit::land::Heights;

use crate::spec::{Game, Spec};

/// A record's identity across the load order: the load-order index of the plugin that defines it and the low 24 bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AbsId {
    /// Load-order index of the defining plugin.
    pub plugin: usize,
    /// The 24 low bits of the form id.
    pub low: u32,
}

impl AbsId {
    /// The form id as the loaded game sees it: the plugin index in the top byte.
    #[must_use]
    pub fn absolute(self) -> u32 {
        (u32::try_from(self.plugin).unwrap_or(0xFF) << 24) | self.low
    }
}

/// What a base object is, which decides its meshes and flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A static with a LOD mesh, marked visible from far.
    StaticLod,
    /// A tree: marked has-tree-LOD, with a billboard texture.
    Tree,
    /// A large object (a building): LOD mesh, visible from far, high priority.
    Large,
    /// A small object (clutter): no far flag.
    Small,
    /// A static with no LOD mesh at all.
    Plain,
}

/// A base object: a static or a tree.
#[derive(Debug, Clone, PartialEq)]
pub struct BaseModel {
    /// Its identity.
    pub id: AbsId,
    /// The kind.
    pub kind: Kind,
    /// Editor id.
    pub editor_id: String,
    /// The model path relative to `meshes`, with backslashes (`synth\\name.nif`).
    pub model: String,
    /// Record flags.
    pub flags: u32,
    /// Object bounds (`OBND`).
    pub bounds: [i16; 6],
}

/// A land texture.
#[derive(Debug, Clone, PartialEq)]
pub struct LandTexture {
    /// The `LTEX` record.
    pub ltex: AbsId,
    /// The `TXST` record.
    pub set: AbsId,
    /// Editor id.
    pub editor_id: String,
    /// Diffuse path relative to `textures`.
    pub diffuse: String,
}

/// A placed reference.
#[derive(Debug, Clone, PartialEq)]
pub struct RefModel {
    /// The reference's identity (an override carries the id of the reference it overrides).
    pub id: AbsId,
    /// The base object.
    pub base: AbsId,
    /// Position.
    pub pos: [f32; 3],
    /// Rotation in radians.
    pub rot: [f32; 3],
    /// Scale (1 for none written).
    pub scale: f32,
    /// Record flags (bit 11 initially disabled, bit 5 deleted).
    pub flags: u32,
}

/// The flag of a reference that is not in the world when it starts.
pub const INITIALLY_DISABLED: u32 = 0x800;
/// The flag of a deleted record.
pub const DELETED: u32 = 0x20;

/// One exterior cell as one plugin writes it.
#[derive(Debug, Clone, PartialEq)]
pub struct CellModel {
    /// The `CELL` record's identity.
    pub id: AbsId,
    /// Grid x.
    pub x: i32,
    /// Grid y.
    pub y: i32,
    /// The land, when this plugin writes a `LAND` record.
    pub heights: Option<Heights>,
    /// The cell has water (some vertex below the water level).
    pub water: bool,
    /// Land textures of the four quadrants (`BTXT`), and the texture of one blended layer.
    pub textures: Option<([AbsId; 4], AbsId)>,
    /// The references this plugin writes in the cell.
    pub refs: Vec<RefModel>,
}

/// A worldspace as one plugin writes it.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldModel {
    /// The `WRLD` record's identity.
    pub id: AbsId,
    /// Editor id.
    pub name: String,
    /// Whether the plugin writes the record itself (`true`) or only cells of a world another plugin defines.
    pub defines: bool,
    /// Default land and water height.
    pub heights: (f32, f32),
    /// The cells.
    pub cells: Vec<CellModel>,
}

/// An interior cell.
#[derive(Debug, Clone, PartialEq)]
pub struct InteriorModel {
    /// Identity.
    pub id: AbsId,
    /// Editor id.
    pub name: String,
    /// What stands in it.
    pub refs: Vec<RefModel>,
}

/// What a mod plugin changes in the main world, for tests that look for exactly those changes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Edits {
    /// References moved: the id and the new position.
    pub moved: Vec<(AbsId, [f32; 3])>,
    /// References made initially disabled.
    pub disabled: Vec<AbsId>,
    /// References deleted.
    pub deleted: Vec<AbsId>,
    /// References added.
    pub added: Vec<AbsId>,
    /// Base objects overridden (their far flag removed).
    pub bases_changed: Vec<AbsId>,
}

/// One plugin.
#[derive(Debug, Clone, PartialEq)]
pub struct PluginModel {
    /// The file name.
    pub name: String,
    /// Its place in the load order.
    pub index: usize,
    /// The master flag of the header.
    pub master_flag: bool,
    /// Load-order indices of the masters, in the order the header lists them.
    pub masters: Vec<usize>,
    /// Land textures defined here.
    pub land_textures: Vec<LandTexture>,
    /// Base objects defined or overridden here.
    pub bases: Vec<BaseModel>,
    /// Worldspaces defined or edited here.
    pub worlds: Vec<WorldModel>,
    /// Interior cells.
    pub interiors: Vec<InteriorModel>,
    /// What this plugin changes in worlds of its masters.
    pub edits: Edits,
}

/// The shape of a generated mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Half the width of the box, in world units.
    pub half: f32,
    /// Height of the box.
    pub height: f32,
}

/// A file's content, made when it is written.
#[derive(Debug, Clone, PartialEq)]
pub enum Asset {
    /// A mesh: a box of `shape` textured with `texture` (a path relative to the data folder).
    Mesh {
        /// The box.
        shape: Shape,
        /// The texture the mesh names.
        texture: String,
    },
    /// A texture.
    Texture {
        /// Compression: 1, 2, 3 or 5 for BC1, BC2, BC3 or BC5.
        bc: u8,
        /// Edge in pixels (a power of two).
        size: u32,
        /// Colour seed.
        seed: u64,
    },
    /// A sound stub: a WAV of silence of this many samples.
    Sound {
        /// Samples.
        samples: u32,
    },
    /// Text (an INI file, a settings file).
    Text(String),
    /// Generated bytes of this length, for entries past the size where streaming matters.
    Filler {
        /// Length.
        bytes: usize,
        /// Seed.
        seed: u64,
    },
}

/// An archive and what it holds, paths relative to the data folder (`meshes\\x.nif`).
#[derive(Debug, Clone, PartialEq)]
pub struct ArchiveModel {
    /// The file name.
    pub name: String,
    /// Entries.
    pub files: Vec<(String, Asset)>,
}

/// One fake install: the game folder with its executable, INI files, plugins and assets.
#[derive(Debug, Clone, PartialEq)]
pub struct Install {
    /// The flavour.
    pub game: Game,
    /// File version of the executable.
    pub exe_version: [u16; 4],
    /// INI files in the game folder, by file name.
    pub ini: Vec<(String, String)>,
    /// Plugins in load order; the first is the base master.
    pub plugins: Vec<PluginModel>,
    /// Archives in the data folder.
    pub archives: Vec<ArchiveModel>,
    /// Loose files in the data folder; paths relative to it.
    pub loose: Vec<(String, Asset)>,
}

/// A whole synthetic world: the install and what built it.
#[derive(Debug, Clone, PartialEq)]
pub struct World {
    /// What was asked for.
    pub spec: Spec,
    /// The install.
    pub install: Install,
}

impl World {
    /// The names of the plugins in load order.
    #[must_use]
    pub fn load_order(&self) -> Vec<String> {
        self.install
            .plugins
            .iter()
            .map(|p| p.name.clone())
            .collect()
    }

    /// The main worldspace as the base master defines it.
    ///
    /// # Panics
    /// When the base master has no world (a built world always has).
    #[must_use]
    pub fn main_world(&self) -> &WorldModel {
        &self.install.plugins[0].worlds[0]
    }

    /// The count of exterior cells of the main world.
    #[must_use]
    pub fn main_cells(&self) -> usize {
        self.main_world().cells.len()
    }
}
