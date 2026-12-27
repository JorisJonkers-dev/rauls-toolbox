// SPDX-License-Identifier: GPL-3.0-only

//! Generators for synthetic game-format files, for tests.
//!
//! Every file is written from code, with made-up names and values. Nothing here is copied from
//! the game or from a mod, and generated files are never committed.

#![forbid(unsafe_code)]

pub mod archive;
pub mod bsa;
pub mod case;
pub mod dds;
pub mod font;
pub mod game_data;
pub mod golden;
pub mod image;
pub mod loadorder;
pub mod lod_bsa;
pub mod menu;
pub mod modfolder;
pub mod nif;
pub mod particle;
pub mod pe;
pub mod plugin;
pub mod plugin_builder;
pub mod plugin_file;
pub mod record_order;
pub mod rng;
pub mod save;
pub mod script_blob;
pub mod synthetic_order;
pub mod tempdir;

// The ids of the feature catalogue of this family (catalogue/nvdata, ADR 0033), written by build.rs: a test says which
// promises it proves with `covers(&[ids::area::group::ITEM])`, and an id the catalogue lacks does not compile.
#[allow(missing_docs, clippy::all, clippy::pedantic)]
mod tally {
    include!(concat!(env!("OUT_DIR"), "/tally_ids.rs"));
}
pub use tally::{Id, covers, ids};

pub use bsa::BsaBuilder;
pub use case::case_sensitive;
pub use font::FontMaker;
pub use pe::{ExportSpec, PeBuilder};
pub use save::SaveBuilder;
pub use tempdir::{TempDir, write_file};
