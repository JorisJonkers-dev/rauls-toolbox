// SPDX-License-Identifier: GPL-3.0-only

//! a texture and what a mesh names.

use std::path::Path;

use nvbase_files::MemFs;
use nvdev_synth::picks::{CRISP, CROSS_MESH, ODD, SHARED_TEXTURE, WEATHERED, files};
use nvmod_conflicts::groups::{read_file_facts, read_mesh_textures, read_mod_files};

fn mod_fs(name: &str) -> MemFs {
    let mut fs = MemFs::new();
    for (path, bytes) in files(name, 5) {
        fs = fs.file_bytes(format!("/mods/{name}/{path}"), bytes);
    }
    fs
}

#[test]
fn the_loose_files_and_the_archive_of_a_synthetic_mod_are_listed() {
    let fs = mod_fs(WEATHERED);
    let listed = read_mod_files(&fs, &Path::new("/mods").join(WEATHERED), &|_| false).unwrap();
    assert!(listed.loose.iter().any(|f| f.path == SHARED_TEXTURE));
    assert_eq!(listed.archives.len(), 1);
    assert_eq!(listed.archives[0].files.len(), 2);
    assert_eq!(listed.archives[0].problem, None);
}

#[test]
fn a_texture_reports_its_dimensions_and_format() {
    let fs = mod_fs(CRISP);
    let path = Path::new("/mods").join(CRISP).join(SHARED_TEXTURE);
    let facts = read_file_facts(&fs, &path).unwrap();
    let texture = facts.texture.unwrap();
    assert_eq!((texture.width, texture.height), (256, 256));
    assert_eq!(texture.format, "BC1");
    assert!(facts.size > 0);
}

#[test]
fn the_mesh_of_the_odd_mod_names_the_texture_of_the_crisp_mod() {
    let fs = mod_fs(ODD);
    let path = Path::new("/mods").join(ODD).join(CROSS_MESH);
    assert_eq!(
        read_mesh_textures(&fs, &path),
        ["textures/landscape/rocks/synth_rock_a.dds"]
    );
}
