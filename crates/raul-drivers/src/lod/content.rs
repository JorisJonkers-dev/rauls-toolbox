// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-drivers
//! How much LOD the current Load order and enabled Mods will give lodwright to make, counted without a build and
//! without unpacking anything: file names and sizes of the enabled Mods' folders, the file tables of the archives the
//! enabled plugins load (only the index is read, never the data), and the references of the plugins. The estimate
//! scales each step of a recorded build by the ratio of these counts now to the counts of that build
//! ([`super::history`]).
//!
//! Counted:
//! * LOD meshes: files under `meshes/lod/` and `*_lod_*.nif` meshes, with their bytes;
//! * object LOD references: references whose base has a model and is visible when distant (the ones lodwright's object
//!   step takes), and tree LOD references (bases with the tree LOD flag);
//! * LOD textures: `.dds` files under a `lod` folder or named `*_lod*`, which the run packs into atlases, with bytes;
//! * the worlds covered, and the enabled plugins.
//!
//! A BSA is read for its table only (`nvdata_bsa::lod_reader::Archive::open`); an archive that cannot be read counts as
//! nothing. Fallout: New Vegas has no BA2 archives.

use std::collections::HashSet;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use lodwright_core::objects::{HAS_TREE_LOD, references_where, references_with_model};
use lodwright_core::plugin::Plugin;
use lodwright_core::worldspace::Worldspace;
use serde::{Deserialize, Serialize};

/// What a run has to make LOD from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentCounts {
    /// Enabled plugins.
    pub plugins: u64,
    /// Worlds the run covers.
    pub worlds: u64,
    /// LOD mesh files of the enabled Mods and their archives.
    pub lod_meshes: u64,
    /// Bytes of those meshes (stored size for a file in an archive).
    pub lod_mesh_bytes: u64,
    /// References that carry object LOD.
    pub lod_refs: u64,
    /// References that carry tree LOD.
    pub tree_refs: u64,
    /// LOD and diffuse textures packed into atlases.
    pub atlas_textures: u64,
    /// Bytes of those textures.
    pub atlas_bytes: u64,
}

/// The counts from files alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FileCounts {
    /// LOD meshes.
    pub lod_meshes: u64,
    /// Their bytes.
    pub lod_mesh_bytes: u64,
    /// LOD textures.
    pub atlas_textures: u64,
    /// Their bytes.
    pub atlas_bytes: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Mesh,
    Texture,
}

/// What a file at `path` (relative, any case, either separator) is to the LOD run.
#[allow(clippy::case_sensitive_file_extension_comparisons)] // `p` is lower-cased
fn kind_of(path: &str) -> Option<Kind> {
    let p = path.to_ascii_lowercase().replace('\\', "/");
    let name = p.rsplit('/').next().unwrap_or(&p);
    if p.ends_with(".nif") && (p.starts_with("meshes/lod/") || name.contains("_lod_")) {
        Some(Kind::Mesh)
    } else if p.ends_with(".dds")
        && p.starts_with("textures/")
        && (p.contains("/lod/") || name.contains("_lod"))
    {
        Some(Kind::Texture)
    } else {
        None
    }
}

impl FileCounts {
    fn add(&mut self, path: &str, bytes: u64) {
        match kind_of(path) {
            Some(Kind::Mesh) => {
                self.lod_meshes += 1;
                self.lod_mesh_bytes += bytes;
            }
            Some(Kind::Texture) => {
                self.atlas_textures += 1;
                self.atlas_bytes += bytes;
            }
            None => {}
        }
    }
}

/// Whether the archive `file` is loaded by one of `plugins` (`Name.bsa` or `Name - Part.bsa` for `Name.esp`).
fn loaded_by(file: &str, plugins: &HashSet<String>) -> bool {
    let lower = file.to_ascii_lowercase();
    let Some(stem) = lower.strip_suffix(".bsa") else {
        return false;
    };
    plugins.contains(stem)
        || stem
            .split_once(" - ")
            .is_some_and(|(plugin, _)| plugins.contains(plugin))
}

fn walk(
    dir: &Path,
    root: &Path,
    seen: &mut HashSet<String>,
    out: &mut FileCounts,
    bsas: &mut Vec<PathBuf>,
) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            walk(&path, root, seen, out, bsas);
        } else if let Ok(rel) = path.strip_prefix(root) {
            let rel = rel.to_string_lossy().replace('\\', "/");
            if rel.to_ascii_lowercase().ends_with(".bsa") && !rel.contains('/') {
                bsas.push(path);
            } else if kind_of(&rel).is_some() && seen.insert(rel.to_ascii_lowercase()) {
                let bytes = entry.metadata().map_or(0, |m| m.len());
                out.add(&rel, bytes);
            }
        }
    }
}

/// The LOD files of the enabled Mod folders `mods` (highest priority first; a path a higher Mod has is not counted
/// twice) and of the archives in them that `plugins` (lower-case names without extension) load.
#[must_use]
pub fn count_files(mods: &[PathBuf], plugins: &[String]) -> FileCounts {
    let names: HashSet<String> = plugins
        .iter()
        .map(|p| {
            let p = p.to_ascii_lowercase();
            p.rsplit_once('.').map_or(p.clone(), |(s, _)| s.to_owned())
        })
        .collect();
    let mut out = FileCounts::default();
    let mut seen = HashSet::new();
    let mut bsas = Vec::new();
    for dir in mods {
        walk(dir, dir, &mut seen, &mut out, &mut bsas);
    }
    for bsa in bsas {
        let name = bsa.file_name().map(|n| n.to_string_lossy().into_owned());
        if !name.is_some_and(|n| loaded_by(&n, &names)) {
            continue;
        }
        let Ok(file) = File::open(&bsa) else {
            continue;
        };
        let Ok(archive) = nvdata_bsa::lod_reader::Archive::open(&mut BufReader::new(file)) else {
            continue;
        };
        for entry in archive.entries() {
            let path = entry.path().to_owned();
            if kind_of(&path).is_some() && seen.insert(path.to_ascii_lowercase().replace('\\', "/"))
            {
                out.add(&path, u64::from(entry.stored_size()));
            }
        }
    }
    out
}

/// The references of `worlds` that carry object LOD and tree LOD.
///
/// # Errors
/// A plugin names a master that is not in the Load order.
pub fn count_references(
    plugins: &[(String, Plugin)],
    worlds: &[&Worldspace],
) -> Result<(u64, u64), String> {
    let (mut objects, mut trees) = (0_u64, 0_u64);
    for world in worlds {
        let id = world.form_id();
        let with_model = references_with_model(plugins, id).map_err(|e| e.to_string())?;
        objects += with_model
            .iter()
            .filter(|c| c.left_out_because().is_none())
            .count() as u64;
        let tree = references_where(plugins, id, &|base| base.flags & HAS_TREE_LOD != 0)
            .map_err(|e| e.to_string())?;
        trees += tree.taken.len() as u64;
    }
    Ok((objects, trees))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{TempDir, write_file};

    #[test]
    fn lod_meshes_and_lod_textures_are_told_from_the_rest_by_path() {
        for (path, kind) in [
            ("meshes/lod/rocks/a.nif", Some(Kind::Mesh)),
            ("Meshes\\LOD\\a.NIF", Some(Kind::Mesh)),
            ("meshes/architecture/house_lod_1.nif", Some(Kind::Mesh)),
            ("textures/lod/a.dds", Some(Kind::Texture)),
            ("textures/landscape/lod/a_lod.dds", Some(Kind::Texture)),
            ("meshes/architecture/house.nif", None),
            ("textures/armor/a.dds", None),
            ("meshes/lod/a.dds", None),
        ] {
            assert!(kind_of(path) == kind, "{path}");
        }
    }

    #[test]
    fn the_enabled_mods_files_are_counted_by_size_and_a_higher_mod_wins_a_shared_path() {
        let dir = TempDir::new("lod-content");
        let (a, b) = (dir.path().join("A"), dir.path().join("B"));
        write_file(&a, "meshes/lod/x.nif", &[0; 100]);
        write_file(&a, "textures/lod/t.dds", &[0; 1000]);
        write_file(&a, "meshes/other.nif", &[0; 50]);
        write_file(&b, "meshes/lod/x.nif", &[0; 7]);
        write_file(&b, "meshes/lod/y.nif", &[0; 20]);
        let c = count_files(&[a, b], &[]);
        assert_eq!(
            c,
            FileCounts {
                lod_meshes: 2,
                lod_mesh_bytes: 120,
                atlas_textures: 1,
                atlas_bytes: 1000
            }
        );
    }

    #[test]
    fn an_archive_is_read_only_when_an_enabled_plugin_loads_it() {
        let names: HashSet<String> = ["fallout".to_owned()].into();
        assert!(loaded_by("Fallout.bsa", &names));
        assert!(loaded_by("Fallout - Meshes.bsa", &names));
        assert!(!loaded_by("Other.bsa", &names));
        assert!(!loaded_by("Fallout.zip", &names));
        // An archive that is not one is skipped without a count.
        let dir = TempDir::new("lod-content-bsa");
        let m = dir.path().join("M");
        write_file(&m, "Fallout.bsa", b"not an archive");
        assert_eq!(
            count_files(&[m], &["Fallout.esm".to_owned()]),
            FileCounts::default()
        );
    }
}
