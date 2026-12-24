// SPDX-License-Identifier: GPL-3.0-only

//! What the mods of a Profile offer to the asset groups: their files, the facts of their textures and the textures
//! their meshes name, read from the mod folders for the groups view. The rules that sort and choose are in
//! `nvmod-assets`.

mod gather;
mod read;

pub use gather::{Listed, Listing, ModDir, list_mods, read_mesh_table, read_offerings};
pub use read::{
    ArchiveFiles, MAX_FACTS_BYTES, ModFile, ModFiles, ReadError, read_file_facts,
    read_mesh_textures, read_mod_files,
};
