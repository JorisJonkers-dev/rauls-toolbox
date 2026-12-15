// SPDX-License-Identifier: GPL-3.0-only
//! Named presets: a folder of worlds to try the programs on by hand. `cargo xtask synth <preset>` writes one.
//!
//! Layout under the output folder: `fnv/` and `fo3/` are installs (an executable, `Data/` with plugins, archives
//! and loose files), `mods/` holds mod archives, `package/` an installer package and `destination/` an empty
//! folder to install it into; `.synth-world` names the preset and the seed and marks the folder as made here.

use std::io;
use std::path::Path;

use crate::mods::{Kind, archive, stress};
use crate::ttw::{Damage, package};
use crate::write::{Store, write_install, write_store_markers};
use crate::{Game, Size, Spec, build};

/// The name of the marker file in a world folder.
pub const MARKER: &str = ".synth-world";

/// A preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// A 3 by 3 cell New Vegas-like install: the smallest that runs every program.
    Tiny,
    /// An 8 by 8 cell install.
    Small,
    /// A 24 by 24 cell install, for generating distant land.
    LodDemo,
    /// A tiny install of each game and an installer package between them.
    TtwDemo,
    /// A tiny install and 160 mod archives: one of each of eight odd kinds, a pair that conflict and 150 filler mods.
    ModStress,
    /// A tiny install and three texture mods that overlap on roads, rocks and architecture, for asset groups and picks.
    PicksDemo,
}

impl Preset {
    /// Every preset.
    pub const ALL: [Preset; 6] = [
        Preset::Tiny,
        Preset::Small,
        Preset::LodDemo,
        Preset::TtwDemo,
        Preset::ModStress,
        Preset::PicksDemo,
    ];

    /// The name on the command line.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Preset::Tiny => "tiny",
            Preset::Small => "small",
            Preset::LodDemo => "lod-demo",
            Preset::TtwDemo => "ttw-demo",
            Preset::ModStress => "mod-stress",
            Preset::PicksDemo => "picks-demo",
        }
    }

    /// The preset called `name`.
    #[must_use]
    pub fn parse(name: &str) -> Option<Preset> {
        Preset::ALL.into_iter().find(|p| p.name() == name)
    }
}

/// What a preset wrote.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    /// Lines to print, `name: value`.
    pub lines: Vec<String>,
}

fn install(
    out: &Path,
    folder: &str,
    game: Game,
    size: Size,
    seed: u64,
    store: Store,
    lines: &mut Vec<String>,
) -> io::Result<crate::model::World> {
    let world = build(Spec::new(game, size, seed));
    let counts = write_install(&world, &out.join(folder))?;
    write_store_markers(&out.join(folder), store)?;
    lines.push(format!(
        "{folder}: {} plugins, {} archives holding {} files, {} loose files, {} bytes",
        counts.plugins, counts.archives, counts.archived_files, counts.loose_files, counts.bytes
    ));
    Ok(world)
}

/// Writes `preset` for `seed` into `out` (created when missing).
///
/// # Errors
/// The first I/O error.
pub fn materialise(preset: Preset, seed: u64, out: &Path) -> io::Result<Summary> {
    std::fs::create_dir_all(out)?;
    std::fs::write(
        out.join(MARKER),
        format!("preset={} seed={seed}\n", preset.name()),
    )?;
    let mut lines = Vec::new();
    match preset {
        Preset::Tiny => {
            install(
                out,
                "fnv",
                Game::NewVegas,
                Size::Tiny,
                seed,
                Store::Steam,
                &mut lines,
            )?;
        }
        Preset::Small => {
            install(
                out,
                "fnv",
                Game::NewVegas,
                Size::Small,
                seed,
                Store::Steam,
                &mut lines,
            )?;
        }
        Preset::LodDemo => {
            install(
                out,
                "fnv",
                Game::NewVegas,
                Size::Medium,
                seed,
                Store::Steam,
                &mut lines,
            )?;
        }
        Preset::TtwDemo => {
            let fnv = install(
                out,
                "fnv",
                Game::NewVegas,
                Size::Tiny,
                seed,
                Store::Steam,
                &mut lines,
            )?;
            let fo3 = install(
                out,
                "fo3",
                Game::Fallout3,
                Size::Tiny,
                seed + 1,
                Store::Steam,
                &mut lines,
            )?;
            let pkg = package(&fo3, &fnv, Damage::None);
            std::fs::create_dir_all(out.join("package"))?;
            std::fs::create_dir_all(out.join("destination"))?;
            std::fs::write(out.join("package/synth.mpi"), &pkg.mpi)?;
            lines.push(format!(
                "package: {} assets, {} bytes",
                pkg.assets,
                pkg.mpi.len()
            ));
        }
        Preset::ModStress => {
            install(
                out,
                "fnv",
                Game::NewVegas,
                Size::Tiny,
                seed,
                Store::Steam,
                &mut lines,
            )?;
            std::fs::create_dir_all(out.join("mods"))?;
            let mut count = 0;
            let kinds = [
                Kind::Plain,
                Kind::Wrapped,
                Kind::Fomod,
                Kind::WithMasters,
                Kind::ZeroByte,
                Kind::TinyEmptyFolder,
                Kind::CaseCollision,
                Kind::UnsafePath,
            ];
            let mut all: Vec<_> = kinds
                .iter()
                .map(|k| archive(*k, &format!("SynthOdd{k:?}"), seed))
                .collect();
            let (low, high) = crate::mods::conflicting_pair(seed);
            all.push(low);
            all.push(high);
            all.extend(stress(150, seed));
            for a in &all {
                std::fs::write(out.join("mods").join(&a.file_name), &a.bytes)?;
                count += 1;
            }
            lines.push(format!("mods: {count} archives"));
        }
        Preset::PicksDemo => {
            install(
                out,
                "fnv",
                Game::NewVegas,
                Size::Tiny,
                seed,
                Store::Steam,
                &mut lines,
            )?;
            std::fs::create_dir_all(out.join("mods"))?;
            let all = crate::picks::archives(seed);
            for a in &all {
                std::fs::write(out.join("mods").join(&a.file_name), &a.bytes)?;
            }
            lines.push(format!(
                "mods: {} archives, install in this order: {}",
                all.len(),
                crate::picks::INSTALL_ORDER.join(", ")
            ));
        }
    }
    Ok(Summary { lines })
}

#[cfg(test)]
mod tests {
    use super::{MARKER, Preset, materialise};

    #[test]
    fn names_round_trip() {
        for p in Preset::ALL {
            assert_eq!(Preset::parse(p.name()), Some(p));
        }
        assert_eq!(Preset::parse("huge"), None);
    }

    #[test]
    fn the_small_presets_write_what_they_say() {
        let dir = std::env::temp_dir().join(format!("nvdev-synth-preset-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (preset, must) in [
            (Preset::Tiny, vec!["fnv/FalloutNV.exe"]),
            (
                Preset::TtwDemo,
                vec!["fnv/FalloutNV.exe", "fo3/Fallout3.exe", "package/synth.mpi"],
            ),
            (
                Preset::ModStress,
                vec!["mods/SynthMod0149.zip", "mods/SynthOddPlain.zip"],
            ),
            (
                Preset::PicksDemo,
                vec![
                    "fnv/FalloutNV.exe",
                    "mods/SynthCrisp.zip",
                    "mods/SynthOdd.zip",
                ],
            ),
        ] {
            let out = dir.join(preset.name());
            let summary = materialise(preset, 1, &out).unwrap();
            assert_ne!(summary.lines, Vec::<String>::new());
            assert!(out.join(MARKER).is_file());
            for rel in must {
                assert!(out.join(rel).is_file(), "{preset:?}: {rel}");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
