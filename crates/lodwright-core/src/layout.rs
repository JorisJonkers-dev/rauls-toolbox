// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-core
//! Where the game expects LOD output. The names are those of `nvdata-lod`, by which the engine finds the same files.

pub use nvdata_lod::names::*;

#[cfg(test)]
mod tests {
    use super::{
        BlockId, check_world_name, diffuse_path, far_lights_texture_paths, mesh_path, normal_path,
        settings_path,
    };
    use lodwright_testkit::{covers, ids};
    use nvdata_lod::Error;

    const ID: BlockId = BlockId {
        level: 4,
        x: -8,
        y: 12,
    };

    #[test]
    fn a_mesh_path_carries_world_level_and_coordinates() {
        covers(&[ids::terrain::mesh::BLOCK_NAMES_AND_PATHS]);
        assert_eq!(
            mesh_path("WastelandNV", ID).unwrap(),
            "meshes/landscape/lod/wastelandnv/wastelandnv.level4.x-8.y12.nif"
        );
    }

    #[test]
    fn texture_paths_sit_in_diffuse_and_normals_folders() {
        assert_eq!(
            diffuse_path("W", ID).unwrap(),
            "textures/landscape/lod/w/diffuse/w.n.level4.x-8.y12.dds"
        );
        assert_eq!(
            normal_path("W", ID).unwrap(),
            "textures/landscape/lod/w/normals/w.n.level4.x-8.y12.dds"
        );
    }

    #[test]
    fn the_paths_inside_a_nif_keep_the_world_case_and_use_backslashes() {
        let [d, n] = super::nif_texture_paths("WastelandNV", ID).unwrap();
        assert_eq!(
            d,
            "Data\\Textures\\Landscape\\LOD\\WastelandNV\\Diffuse\\WastelandNV.n.Level4.X-8.Y12.dds"
        );
        assert!(n.contains("\\Normals\\"));
    }

    #[test]
    fn object_paths_follow_the_games_tree() {
        covers(&[ids::objects::blocks::BLOCK_GRID_AND_PATHS]);
        assert_eq!(
            super::object_mesh_path("W", 24, -12, false).unwrap(),
            "meshes/landscape/lod/w/blocks/w.level4.x24.y-12.nif"
        );
        assert!(
            super::object_mesh_path("W", 4, 4, true)
                .unwrap()
                .contains("level4.high.x4.y4")
        );
        assert_eq!(
            super::atlas_paths("W").unwrap()[1],
            "textures/landscape/lod/w/blocks/w.buildings_n.dds"
        );
        assert_eq!(
            super::nif_atlas_paths("Mojave").unwrap()[0],
            "Data\\Textures\\Landscape\\LOD\\Mojave\\Blocks\\Mojave.Buildings.dds"
        );
    }

    #[test]
    fn a_glow_atlas_sits_beside_its_page_with_a_g_suffix() {
        assert_eq!(
            super::atlas_page_glow_path("W", 0).unwrap(),
            "textures/landscape/lod/w/blocks/w.buildings_g.dds"
        );
        assert_eq!(
            super::nif_atlas_page_glow_path("W", 1).unwrap(),
            "Data\\Textures\\Landscape\\LOD\\W\\Blocks\\W.Buildings01_g.dds"
        );
    }

    #[test]
    fn atlas_pages_after_the_first_are_numbered_with_two_digits() {
        covers(&[ids::objects::blocks::ATLAS_PAGES]);
        assert_eq!(
            super::atlas_page_paths("W", 0).unwrap(),
            super::atlas_paths("W").unwrap()
        );
        assert_eq!(
            super::atlas_page_paths("W", 1).unwrap(),
            [
                "textures/landscape/lod/w/blocks/w.buildings01.dds".to_owned(),
                "textures/landscape/lod/w/blocks/w.buildings01_n.dds".to_owned()
            ]
        );
        assert_eq!(
            super::nif_atlas_page_paths("Mojave", 2).unwrap()[1],
            "Data\\Textures\\Landscape\\LOD\\Mojave\\Blocks\\Mojave.Buildings02_n.dds"
        );
    }

    #[test]
    fn the_settings_path_is_one_file_per_world() {
        covers(&[ids::terrain::textures::SETTINGS_FILE]);
        assert_eq!(settings_path("W").unwrap(), "lodsettings/w.dlodsettings");
    }

    #[test]
    fn names_that_could_escape_the_folder_are_refused() {
        for bad in ["", "..", ".hidden", "a/b", "a\\b", "a\0b", "../x", "ä"] {
            assert_eq!(
                check_world_name(bad),
                Err(Error::WorldName(bad.to_owned())),
                "{bad:?}"
            );
            assert!(mesh_path(bad, ID).is_err());
            assert!(diffuse_path(bad, ID).is_err());
            assert!(normal_path(bad, ID).is_err());
            assert!(settings_path(bad).is_err());
        }
    }

    #[test]
    fn ordinary_editor_ids_are_accepted() {
        for good in [
            "WastelandNV",
            "Lucky38World",
            "zion_01",
            "Dead-Money",
            "A B",
        ] {
            assert_eq!(check_world_name(good), Ok(()));
        }
    }

    #[test]
    fn the_far_lights_texture_is_named_in_the_block_without_the_data_prefix() {
        assert_eq!(
            far_lights_texture_paths("WastelandNV").unwrap(),
            [
                "textures/landscape/lod/wastelandnv/blocks/wastelandnv.farlights.dds".to_owned(),
                "textures\\landscape\\lod\\wastelandnv\\blocks\\wastelandnv.farlights.dds"
                    .to_owned(),
            ]
        );
        assert!(far_lights_texture_paths("bad/name").is_err());
    }
}
