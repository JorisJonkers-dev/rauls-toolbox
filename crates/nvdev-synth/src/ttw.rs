// SPDX-License-Identifier: GPL-3.0-only
//! A synthetic installer package (an MPI) for the Tale of Two Wastelands installer, made against a synthetic
//! Fallout 3-like install and a synthetic New Vegas-like install.
//!
//! The writer mirrors the reader here: the package format is the one `ttwright-api` reads (an archive whose
//! `_package/index.json` is the manifest, plus the package's own files, with `.xd3` binary patches in the VCDIFF
//! delta format), written with the archive and patch writers of `ttwright-testkit`. The manifest uses every operation
//! kind the installer supports (0 copy, 1 new, 2 patch, 5 audio encode; operation 4 and others it names as
//! unsupported), three location kinds, the three checks, a rename command and a file time. Every name, byte and
//! checksum is made up from the two worlds; nothing is taken from the real package of any project.

use std::collections::BTreeMap;

use serde_json::json;
use ttwright_testkit::{Manifest, crc32_hex, mpi_package, vcdiff};

use crate::model::{Asset, World};

/// Location indices of the manifest this module writes.
pub mod loc {
    /// The Fallout 3-like `Data` folder.
    pub const FO3_DATA: usize = 0;
    /// An archive of that install.
    pub const FO3_ARCHIVE: usize = 1;
    /// The New Vegas-like `Data` folder.
    pub const FNV_DATA: usize = 2;
    /// The destination folder.
    pub const DEST: usize = 3;
    /// An archive written into the destination.
    pub const DEST_ARCHIVE: usize = 4;
}

/// How a package is damaged, to see that the installer refuses it with its documented code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Damage {
    /// A whole package.
    None,
    /// The checksum a check states is not that of the file.
    WrongChecksum,
    /// An asset names a source file that is not in the install.
    MissingSourceFile,
    /// The package has no manifest.
    MissingManifest,
    /// An asset uses operation 3, which the installer does not support.
    UnsupportedOperation,
    /// An asset's target path climbs out of the destination.
    PathTraversal,
    /// An asset copies a file from the destination that a later asset creates.
    OutOfOrder,
    /// The bytes are not an archive at all.
    NotAnArchive,
}

/// What a file of the destination must be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expect {
    /// These bytes.
    Exact(Vec<u8>),
    /// A file that starts with the Ogg capture pattern (an audio file encoded by the installer).
    Ogg,
}

/// A package and what a whole install of it must leave behind.
#[derive(Debug, Clone)]
pub struct Package {
    /// The bytes of the `.mpi` file.
    pub mpi: Vec<u8>,
    /// Files of the destination by path (forward slashes), after the install.
    pub files: BTreeMap<String, Expect>,
    /// Files inside the archive the install writes (`Out.bsa`): path and bytes.
    pub archived: BTreeMap<String, Vec<u8>>,
    /// The number of assets the manifest holds.
    pub assets: usize,
}

const SAND: &str = "textures/landscape/synth/sand.dds";
const GRASS: &str = "textures/landscape/synth/grass.dds";
const ROCK: &str = "textures/landscape/synth/rock.dds";
const NEW_TEXT: &[u8] = b"a file that only the package holds";

fn loose<'a>(world: &'a World, path: &str) -> &'a Asset {
    &world
        .install
        .loose
        .iter()
        .find(|(p, _)| p == path)
        .unwrap_or_else(|| panic!("the install has no loose file {path}"))
        .1
}

fn backslash(path: &str) -> String {
    path.replace('/', "\\")
}

/// A package for `fo3` (a Fallout 3-like world) and `fnv` (a New Vegas-like one), damaged as asked.
///
/// # Panics
/// When a world lacks the files the manifest names (a built world has them).
#[must_use]
pub fn package(fo3: &World, fnv: &World, damage: Damage) -> Package {
    let sand = loose(fo3, SAND).render();
    let grass = loose(fo3, GRASS).render();
    let rock = loose(fnv, ROCK).render();
    let wav = loose(fo3, "sound/synth/loose.wav").render();
    let patched = crate::assets::texture_bytes(3, 32, 0x00C0_FFEE);
    let mesh_stem = fo3
        .install
        .plugins
        .iter()
        .flat_map(|p| &p.bases)
        .find(|b| b.kind == crate::model::Kind::StaticLod)
        .map(crate::builder::model_stem)
        .expect("a static with a mesh");
    let mesh_path = format!("meshes/synth/{mesh_stem}.nif");
    let mesh_bytes = fo3.install.archives[0]
        .files
        .iter()
        .find(|(p, _)| *p == mesh_path)
        .expect("the mesh is in the archive")
        .1
        .render();
    let meshes_archive = fo3.install.game.archive_names()[0];

    let mut m = Manifest::new("Synthetic Wastelands", "1.0.0");
    m.variable(
        "FO3ROOT",
        4,
        Some("HKLM\\Software\\Synthetic\\Installed Path"),
    );
    m.location("FO3 Data", 0, "%FO3DATA%");
    m.location("FO3 Meshes", 1, &format!("%FO3DATA%\\{meshes_archive}"));
    m.location("FNV Data", 0, "%FNVDATA%");
    m.location("Destination", 0, "%DESTINATION%");
    m.archive_target("Out.bsa", "%DESTINATION%\\Out.bsa");
    if damage == Damage::OutOfOrder {
        m.asset(0, "", loc::DEST, loc::DEST, "new.txt", Some("early.txt"));
    }
    m.asset(0, "", loc::FO3_DATA, loc::DEST, &backslash(SAND), None)
        .asset(
            0,
            "",
            loc::FO3_ARCHIVE,
            loc::DEST,
            &backslash(&mesh_path),
            None,
        )
        .asset(
            0,
            "",
            loc::FNV_DATA,
            loc::DEST,
            &backslash(ROCK),
            Some("fnv\\rock.dds"),
        )
        .asset(1, "", loc::DEST, loc::DEST, "new.txt", None)
        .asset(
            2,
            "",
            loc::FO3_DATA,
            loc::DEST,
            &backslash(GRASS),
            Some("textures\\grass_patched.dds"),
        )
        .asset(
            5,
            "-f:22050 -q:5",
            loc::FO3_DATA,
            loc::DEST,
            "sound\\synth\\loose.wav",
            Some("sound\\synth\\loose.ogg"),
        )
        .asset(
            0,
            "",
            loc::FO3_DATA,
            loc::DEST_ARCHIVE,
            &backslash(SAND),
            Some("textures\\in-archive.dds"),
        );
    match damage {
        Damage::MissingSourceFile => {
            m.asset(
                0,
                "",
                loc::FO3_DATA,
                loc::DEST,
                "textures\\absent.dds",
                None,
            );
        }
        Damage::UnsupportedOperation => {
            m.asset(
                3,
                "",
                loc::FO3_DATA,
                loc::DEST,
                "sound\\synth\\loose.wav",
                Some("sound\\x.fuz"),
            );
        }
        Damage::PathTraversal => {
            m.asset(
                1,
                "",
                loc::DEST,
                loc::DEST,
                "new.txt",
                Some("..\\..\\escaped.txt"),
            );
        }
        _ => {}
    }
    let checksum = if damage == Damage::WrongChecksum {
        crc32_hex(b"not the file")
    } else {
        crc32_hex(&sand)
    };
    m.check(json!({
        "Type": 0, "Inverted": false, "Loc": loc::FO3_DATA, "File": backslash(SAND),
        "Checksums": checksum, "CustomMessage": "the Fallout 3 copy is not the expected one",
    }))
    .check(json!({"Type": 1, "Inverted": false, "Loc": loc::DEST, "FreeSize": 1}))
    .check(json!({"Type": 2, "Inverted": false, "Loc": loc::DEST}))
    .post_command("cmd.exe /C ren \"%DESTINATION%\\new.txt\" \"renamed.txt\"")
    .file_attr("%DESTINATION%\\Out.bsa", "2008-10-01T12:00:00+00:00");
    let manifest = m.build();
    let assets = manifest["Assets"].as_array().map_or(0, Vec::len);

    let patch = vcdiff(&grass, &patched);
    let files: Vec<(&str, &[u8])> = vec![
        ("new.txt", NEW_TEXT),
        ("textures/grass_patched.dds.xd3", &patch),
    ];
    let mpi = match damage {
        Damage::MissingManifest => ttwright_testkit::archive(&files),
        Damage::NotAnArchive => b"this is not an archive, only text".to_vec(),
        _ => mpi_package(&manifest, &files),
    };

    let mut expected = BTreeMap::new();
    expected.insert(SAND.to_owned(), Expect::Exact(sand.clone()));
    expected.insert(mesh_path, Expect::Exact(mesh_bytes));
    expected.insert("fnv/rock.dds".to_owned(), Expect::Exact(rock));
    expected.insert("renamed.txt".to_owned(), Expect::Exact(NEW_TEXT.to_vec()));
    expected.insert(
        "textures/grass_patched.dds".to_owned(),
        Expect::Exact(patched),
    );
    expected.insert("sound/synth/loose.ogg".to_owned(), Expect::Ogg);
    let _ = wav;
    let mut archived = BTreeMap::new();
    archived.insert("textures/in-archive.dds".to_owned(), sand);
    Package {
        mpi,
        files: expected,
        archived,
        assets,
    }
}

#[cfg(test)]
mod tests {
    use ttwright_api::app::{AssetProblemKind, PathRole, Place, SourceFacts, check_assets};
    use ttwright_api::services::{ManifestLoader, MpiStore};
    use ttwright_core::path_utils::PathFault;
    use ttwright_core::schedule::waves;

    use super::{Damage, package};
    use crate::{Game, Size, Spec, build};

    fn worlds() -> (crate::World, crate::World) {
        (
            build(Spec::new(Game::Fallout3, Size::Tiny, 1)),
            build(Spec::new(Game::NewVegas, Size::Tiny, 2)),
        )
    }

    #[test]
    fn the_package_reads_back_with_its_manifest_and_its_own_files() {
        let (fo3, fnv) = worlds();
        let p = package(&fo3, &fnv, Damage::None);
        let store = MpiStore::from_bytes(&p.mpi).unwrap();
        let manifest: serde_json::Value =
            serde_json::from_slice(store.get_manifest().unwrap()).unwrap();
        assert_eq!(manifest["Assets"].as_array().unwrap().len(), p.assets);
        assert_eq!(store.get("new.txt").unwrap(), super::NEW_TEXT);
        assert!(store.get("textures/grass_patched.dds.xd3").is_some());
    }

    #[test]
    fn the_manifest_uses_every_supported_operation_kind() {
        let (fo3, fnv) = worlds();
        let p = package(&fo3, &fnv, Damage::None);
        let store = MpiStore::from_bytes(&p.mpi).unwrap();
        let manifest: serde_json::Value =
            serde_json::from_slice(store.get_manifest().unwrap()).unwrap();
        let kinds: std::collections::BTreeSet<i64> = manifest["Assets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a[1].as_i64().unwrap())
            .collect();
        assert_eq!(kinds, [0, 1, 2, 5].into());
        let locations: std::collections::BTreeSet<i64> = manifest["Locations"][0]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["Type"].as_i64().unwrap())
            .collect();
        assert_eq!(locations, [0, 1, 2].into());
    }

    #[test]
    fn the_patch_turns_the_source_into_the_target() {
        let (fo3, fnv) = worlds();
        let p = package(&fo3, &fnv, Damage::None);
        let store = MpiStore::from_bytes(&p.mpi).unwrap();
        let patch = store.get("textures/grass_patched.dds.xd3").unwrap();
        let source = fo3
            .install
            .loose
            .iter()
            .find(|(path, _)| path == super::GRASS)
            .unwrap()
            .1
            .render();
        let target = match &p.files["textures/grass_patched.dds"] {
            super::Expect::Exact(bytes) => bytes.clone(),
            super::Expect::Ogg => unreachable!(),
        };
        assert_ne!(source, target);
        let out = oxidelta::compress::decoder::decode_all(&source, patch).unwrap();
        assert_eq!(out, target);
    }

    #[test]
    fn each_damaged_variant_differs_from_the_whole_package_as_it_should() {
        let (fo3, fnv) = worlds();
        let whole = package(&fo3, &fnv, Damage::None);
        assert!(
            MpiStore::from_bytes(&package(&fo3, &fnv, Damage::MissingManifest).mpi)
                .unwrap()
                .get_manifest()
                .is_none()
        );
        assert!(MpiStore::from_bytes(&package(&fo3, &fnv, Damage::NotAnArchive).mpi).is_err());
        for damage in [
            Damage::WrongChecksum,
            Damage::MissingSourceFile,
            Damage::UnsupportedOperation,
            Damage::PathTraversal,
            Damage::OutOfOrder,
        ] {
            let d = package(&fo3, &fnv, damage);
            assert_ne!(d.mpi, whole.mpi, "{damage:?}");
        }
    }

    /// What the synthetic installs and the package hold, as the asset check asks for it.
    struct WorldFacts<'a> {
        fo3: &'a crate::World,
        fnv: &'a crate::World,
        store: MpiStore,
    }

    fn norm(path: &str) -> String {
        path.replace('\\', "/").to_lowercase()
    }

    impl SourceFacts for WorldFacts<'_> {
        fn place(&self, location: i32) -> Place {
            match location {
                0 | 2 | 3 => Place::Folder,
                1 => Place::SourceArchive,
                4 => Place::TargetArchive,
                _ => Place::Unknown,
            }
        }

        fn exists(&self, location: i32, path: &str) -> Option<bool> {
            let path = norm(path);
            let loose =
                |world: &crate::World| world.install.loose.iter().any(|(p, _)| norm(p) == path);
            match location {
                0 => Some(loose(self.fo3)),
                1 => Some(
                    self.fo3.install.archives[0]
                        .files
                        .iter()
                        .any(|(p, _)| norm(p) == path),
                ),
                2 => Some(loose(self.fnv)),
                3 => Some(false),
                _ => None,
            }
        }

        fn package_has(&self, path: &str) -> bool {
            self.store.get(&norm(path)).is_some()
        }
    }

    /// The asset problems the check finds in the package made with `damage`; `None` when it has no manifest.
    fn problems(damage: Damage) -> Option<Vec<(usize, AssetProblemKind)>> {
        let (fo3, fnv) = worlds();
        let p = package(&fo3, &fnv, damage);
        let store = MpiStore::from_bytes(&p.mpi).ok()?;
        let manifest = ManifestLoader::load_from_bytes(store.get_manifest()?).unwrap();
        let assets = ManifestLoader::parse_assets(&manifest).unwrap();
        let facts = WorldFacts {
            fo3: &fo3,
            fnv: &fnv,
            store,
        };
        Some(
            check_assets(&assets, &facts)
                .into_iter()
                .map(|problem| (problem.index, problem.kind))
                .collect(),
        )
    }

    #[test]
    fn the_asset_check_finds_what_each_damaged_variant_has_wrong_before_the_first_write() {
        // the whole package, and the two variants that are not an asset fault (a wrong checksum is the manifest
        // checks' to find, and the order of assets is the schedule's)
        for damage in [Damage::None, Damage::WrongChecksum, Damage::OutOfOrder] {
            assert_eq!(problems(damage), Some(vec![]), "{damage:?}");
        }
        let last = {
            let (fo3, fnv) = worlds();
            package(&fo3, &fnv, Damage::None).assets
        };
        assert_eq!(
            problems(Damage::MissingSourceFile),
            Some(vec![(
                last,
                AssetProblemKind::MissingSource {
                    location: 0,
                    path: "textures\\absent.dds".into()
                }
            )])
        );
        assert_eq!(
            problems(Damage::UnsupportedOperation),
            Some(vec![(last, AssetProblemKind::UnknownOperation { op: 3 })])
        );
        assert_eq!(
            problems(Damage::PathTraversal),
            Some(vec![(
                last,
                AssetProblemKind::BadPath {
                    role: PathRole::Target,
                    path: "..\\..\\escaped.txt".into(),
                    fault: PathFault::Traversal
                }
            )])
        );
        // no manifest, no assets to check
        assert_eq!(problems(Damage::MissingManifest), None);
        assert_eq!(problems(Damage::NotAnArchive), None);
    }

    #[test]
    fn the_out_of_order_package_runs_its_reader_after_the_file_it_reads_is_made() {
        let (fo3, fnv) = worlds();
        let p = package(&fo3, &fnv, Damage::OutOfOrder);
        let store = MpiStore::from_bytes(&p.mpi).unwrap();
        let manifest = ManifestLoader::load_from_bytes(store.get_manifest().unwrap()).unwrap();
        let assets = ManifestLoader::parse_assets(&manifest).unwrap();
        let waves = waves(&assets).unwrap();
        // asset 0 copies new.txt, which the asset with operation 1 makes: they cannot share a wave, and the
        // writer comes first
        let wave_of = |index: usize| waves.iter().position(|w| w.contains(&index)).unwrap();
        let writer = assets.iter().position(|a| a.op_type == 1).unwrap();
        assert!(wave_of(writer) < wave_of(0), "{waves:?}");
        // and every other asset of the package is independent of those two: one wave besides the reader's
        assert_eq!(waves.len(), 2, "{waves:?}");
    }

    #[test]
    fn the_same_worlds_give_the_same_package() {
        let (fo3, fnv) = worlds();
        assert_eq!(
            package(&fo3, &fnv, Damage::None).mpi,
            package(&fo3, &fnv, Damage::None).mpi
        );
    }
}
