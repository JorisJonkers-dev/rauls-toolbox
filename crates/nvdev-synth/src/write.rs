// SPDX-License-Identifier: GPL-3.0-only
//! Writing a world to a folder: the one place that touches the file system. The game folder gets the executable
//! (with the version resource the tools accept), the INI files and a `Data` folder with plugins, archives and loose
//! files.

use std::io;
use std::path::Path;

use lodwright_testkit::bsa::BsaBuilder;
use nvdata_testkit::PeBuilder;

use crate::model::{Install, World};
use crate::render::plugin_bytes;

/// What a write produced.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    /// Plugins written.
    pub plugins: usize,
    /// Archives written.
    pub archives: usize,
    /// Files inside the archives.
    pub archived_files: usize,
    /// Loose files in `Data` (not plugins).
    pub loose_files: usize,
    /// Every file on disk (executable, INI files, plugins, archives, loose files).
    pub files: usize,
    /// Bytes on disk.
    pub bytes: u64,
}

/// The bytes of the executable of an install.
#[must_use]
pub fn exe_bytes(install: &Install) -> Vec<u8> {
    PeBuilder::exe()
        .large_address_aware(true)
        .versions(install.exe_version, install.exe_version)
        .build()
}

fn put(root: &Path, relative: &str, bytes: &[u8], counts: &mut Counts) -> io::Result<()> {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, bytes)?;
    counts.files += 1;
    counts.bytes += bytes.len() as u64;
    Ok(())
}

/// Write the install of `world` into `game_dir` (created when missing).
///
/// # Errors
/// The first I/O error.
pub fn write_install(world: &World, game_dir: &Path) -> io::Result<Counts> {
    let install = &world.install;
    let mut counts = Counts::default();
    put(
        game_dir,
        install.game.exe_name(),
        &exe_bytes(install),
        &mut counts,
    )?;
    for (name, text) in &install.ini {
        put(game_dir, name, text.as_bytes(), &mut counts)?;
    }
    for (index, p) in install.plugins.iter().enumerate() {
        put(
            game_dir,
            &format!("Data/{}", p.name),
            &plugin_bytes(world, index),
            &mut counts,
        )?;
        counts.plugins += 1;
    }
    for archive in &install.archives {
        let mut builder = BsaBuilder::new();
        for (path, asset) in &archive.files {
            builder = builder.file(path, &asset.render());
        }
        put(
            game_dir,
            &format!("Data/{}", archive.name),
            &builder.build(),
            &mut counts,
        )?;
        counts.archives += 1;
        counts.archived_files += archive.files.len();
    }
    for (path, asset) in &install.loose {
        put(
            game_dir,
            &format!("Data/{path}"),
            &asset.render(),
            &mut counts,
        )?;
        counts.loose_files += 1;
    }
    Ok(counts)
}

/// The store a copy came from, as far as the marker files tell (the markers the mod manager looks for).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Store {
    /// A library file next to the executable.
    Steam,
    /// An info file and a log setting file.
    Gog,
    /// A folder with a manifest.
    Epic,
}

/// Writes the marker files of `store` into `game_dir` (made-up bytes; the tools look at the names only).
///
/// # Errors
/// The first I/O error.
pub fn write_store_markers(game_dir: &Path, store: Store) -> io::Result<()> {
    let mut counts = Counts::default();
    let files: &[(&str, &[u8])] = match store {
        Store::Steam => &[("steam_api.dll", b"synthetic store marker")],
        Store::Gog => &[("goggame-1454587428.info", b"{}"), ("goglog.ini", b"[GOG]")],
        Store::Epic => &[(".egstore/manifest.item", b"{}")],
    };
    for (name, bytes) in files {
        put(game_dir, name, bytes, &mut counts)?;
    }
    Ok(())
}
