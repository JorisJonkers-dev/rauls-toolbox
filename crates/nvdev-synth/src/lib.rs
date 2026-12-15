// SPDX-License-Identifier: GPL-3.0-only
//! Synthetic test worlds: fake game installs with plugins, worldspaces, meshes, textures and archives, made by code
//! from parameters and a seed, so that every program can be tested end to end without a game file. Every byte is
//! produced here; no name, number table, mesh, texture or layout comes from a game file, a mod or another project's
//! installer. Generated files exist only in temporary folders (or in the ignored folder `cargo xtask synth` writes).
//!
//! `build` describes a world ([`model`]), [`render`] and [`write`] turn the description into files. The model is
//! plain data, so a test compares what a reader finds in a file with what was described.

#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::chunks_exact_to_as_chunks,
    clippy::assigning_clones,
    clippy::explicit_counter_loop
)]

pub mod assets;
pub mod builder;
pub mod loot;
pub mod model;
pub mod mods;
pub mod noise;
pub mod picks;
pub mod preset;
pub mod render;
pub mod spec;
pub mod ttw;
pub mod write;

pub use builder::build;
pub use model::World;
pub use spec::{Game, Size, Spec};

/// Whether the large-size tests run: they are slow, so they run only when `NVDEV_SYNTH_LARGE` is set (the way a
/// game-data test runs only when its folder is set). Prints why when they do not.
#[must_use]
pub fn large_enabled(test: &str) -> bool {
    let on = std::env::var_os("NVDEV_SYNTH_LARGE").is_some();
    if !on {
        eprintln!(
            "{test}: skipped, set NVDEV_SYNTH_LARGE=1 to run the large-size synthetic worlds"
        );
    }
    on
}
