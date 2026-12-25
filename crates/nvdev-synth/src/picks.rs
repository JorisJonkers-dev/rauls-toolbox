// SPDX-License-Identifier: GPL-3.0-only
//! Three texture mods for asset groups and picks: they overlap on roads, rocks and architecture at different
//! resolutions, one keeps part of its files in an archive, one has folders no rule of the shipped rule set knows, and
//! the meshes of one refer to the textures of another.
//!
//! The mods are stored zips made by `nvmod_testkit::ZipBuilder`, so `raul mods install` takes them as it takes any mod.
//! Every name, path and byte is made up here; the folders are the generic ones of the data folder.
//!
//! Install them in the order of [`INSTALL_ORDER`] and the first has the highest priority.

use nvdata_testkit::BsaBuilder;
use nvmod_testkit::ZipBuilder;

use crate::assets::{mesh_bytes, texture_bytes};
use crate::model::Shape;
use crate::mods::{Kind, ModArchive};

/// The sharp mod: 256 pixel textures for roads, rocks and architecture, and a rock mesh.
pub const CRISP: &str = "SynthCrisp";
/// The weathered mod: 128 pixel textures for the same three groups, some of them in an archive.
pub const WEATHERED: &str = "SynthWeathered";
/// The odd mod: 64 pixel textures in a folder no rule knows, a road texture, and a rock mesh that names a texture of
/// [`CRISP`].
pub const ODD: &str = "SynthOdd";

/// The order to install them in, so that the last installed (the highest priority) is [`CRISP`].
pub const INSTALL_ORDER: [&str; 3] = [ODD, WEATHERED, CRISP];

/// The texture [`ODD`]'s rock mesh names, and that [`CRISP`] provides.
pub const SHARED_TEXTURE: &str = "textures/landscape/rocks/synth_rock_a.dds";
/// The mesh of [`ODD`] that names [`SHARED_TEXTURE`].
pub const CROSS_MESH: &str = "meshes/landscape/rocks/synth_rock_b.nif";

fn mesh(texture: &str, seed: u64) -> Vec<u8> {
    mesh_bytes(
        Shape {
            half: 16.0 + (seed % 16) as f32,
            height: 40.0,
        },
        &texture.replace('/', "\\"),
    )
}

/// The archive of [`WEATHERED`]: a directory of two textures (the bytes behind the entries are filler).
#[must_use]
pub fn weathered_archive() -> Vec<u8> {
    BsaBuilder::new()
        .file("textures\\architecture\\synth_wall_b.dds", 64)
        .file("textures\\landscape\\rocks\\synth_rock_c.dds", 64)
        .bytes()
}

/// The files of one mod as (path, bytes), loose and archives alike.
#[must_use]
pub fn files(name: &str, seed: u64) -> Vec<(String, Vec<u8>)> {
    let tex = |bc: u8, size: u32, salt: u64| texture_bytes(bc, size, seed + salt);
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    let mut add = |path: &str, bytes: Vec<u8>| out.push((path.to_owned(), bytes));
    match name {
        CRISP => {
            add("textures/landscape/roads/synth_road_a.dds", tex(1, 256, 1));
            add(
                "textures/landscape/roads/synth_road_a_n.dds",
                tex(5, 256, 2),
            );
            add(SHARED_TEXTURE, tex(1, 256, 3));
            add("textures/architecture/synth_wall_a.dds", tex(1, 256, 4));
            add(
                "meshes/landscape/rocks/synth_rock_a.nif",
                mesh(SHARED_TEXTURE, seed),
            );
        }
        WEATHERED => {
            add("textures/landscape/roads/synth_road_a.dds", tex(1, 128, 5));
            add("textures/landscape/roads/synth_road_b.dds", tex(1, 128, 6));
            add(SHARED_TEXTURE, tex(1, 128, 7));
            add("textures/landscape/rocks/synth_rock_b.dds", tex(3, 128, 8));
            add("textures/architecture/synth_wall_a.dds", tex(1, 128, 9));
            add(
                "meshes/landscape/roads/synth_road_a.nif",
                mesh("textures/landscape/roads/synth_road_a.dds", seed + 1),
            );
            add("synthweathered.bsa", weathered_archive());
        }
        ODD => {
            add("textures/synthodd/tarmac.dds", tex(1, 64, 10));
            add("textures/synthodd/stone.dds", tex(1, 64, 11));
            add("textures/landscape/roads/synth_road_a.dds", tex(1, 64, 12));
            add(CROSS_MESH, mesh(SHARED_TEXTURE, seed + 2));
        }
        other => panic!("no such demo mod: {other}"),
    }
    out
}

/// The zip of one demo mod, `<name>.zip`.
///
/// # Panics
/// For a name that is not one of [`INSTALL_ORDER`].
#[must_use]
pub fn archive(name: &str, seed: u64) -> ModArchive {
    let files = files(name, seed);
    let mut zip = ZipBuilder::new();
    for (path, bytes) in &files {
        zip = zip.file(path, bytes);
    }
    ModArchive {
        file_name: format!("{name}.zip"),
        kind: Kind::Plain,
        bytes: zip.bytes(),
        expected: files,
    }
}

/// The three zips, in [`INSTALL_ORDER`].
#[must_use]
pub fn archives(seed: u64) -> Vec<ModArchive> {
    INSTALL_ORDER
        .iter()
        .map(|name| archive(name, seed))
        .collect()
}

#[cfg(test)]
mod tests {
    use nvdata_dds::read_header;
    use nvdata_nif::{Body, NifFile};

    use super::*;

    fn bytes_of(name: &str, path: &str) -> Vec<u8> {
        files(name, 3)
            .into_iter()
            .find(|(p, _)| p == path)
            .unwrap_or_else(|| panic!("{name} has no {path}"))
            .1
    }

    #[test]
    fn the_mods_overlap_on_roads_rocks_and_architecture_at_different_resolutions() {
        let side = |name: &str, path: &str| read_header(&bytes_of(name, path)).unwrap().width;
        let road = "textures/landscape/roads/synth_road_a.dds";
        assert_eq!(
            [side(CRISP, road), side(WEATHERED, road), side(ODD, road)],
            [256, 128, 64]
        );
        let wall = "textures/architecture/synth_wall_a.dds";
        assert_eq!([side(CRISP, wall), side(WEATHERED, wall)], [256, 128]);
        assert_eq!(
            [side(CRISP, SHARED_TEXTURE), side(WEATHERED, SHARED_TEXTURE)],
            [256, 128]
        );
    }

    #[test]
    fn the_odd_mod_keeps_a_folder_the_shipped_rules_do_not_know() {
        let odd = files(ODD, 3);
        assert!(odd.iter().any(|(p, _)| p.starts_with("textures/synthodd/")));
        assert!(!files(CRISP, 3).iter().any(|(p, _)| p.contains("synthodd")));
    }

    #[test]
    fn the_archive_of_the_weathered_mod_lists_two_textures_the_loose_files_lack() {
        let directory = nvdata_bsa::read_bytes(&weathered_archive()).unwrap();
        let listed: Vec<&str> = directory.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            listed,
            [
                "textures/architecture/synth_wall_b.dds",
                "textures/landscape/rocks/synth_rock_c.dds"
            ]
        );
        assert!(
            !files(WEATHERED, 3)
                .iter()
                .any(|(p, _)| p.contains("wall_b"))
        );
    }

    #[test]
    fn the_mesh_of_the_odd_mod_names_a_texture_of_the_crisp_mod() {
        let file = NifFile::read(&bytes_of(ODD, CROSS_MESH)).unwrap();
        let named = file
            .blocks
            .iter()
            .filter_map(|b| match &b.body {
                Body::Opaque(raw) if raw.len() > 40 => {
                    Some(String::from_utf8_lossy(raw).into_owned())
                }
                _ => None,
            })
            .any(|text| text.contains("textures\\landscape\\rocks\\synth_rock_a.dds"));
        assert!(named);
        assert!(files(CRISP, 3).iter().any(|(p, _)| p == SHARED_TEXTURE));
    }

    #[test]
    fn the_zips_are_the_same_for_the_same_seed_and_differ_between_seeds() {
        assert_eq!(archive(CRISP, 1), archive(CRISP, 1));
        assert_ne!(archive(CRISP, 1).bytes, archive(CRISP, 2).bytes);
        assert_eq!(archives(1).len(), 3);
        assert_eq!(&archive(ODD, 1).bytes[..2], b"PK");
    }
}
