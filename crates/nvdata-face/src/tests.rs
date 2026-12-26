// SPDX-License-Identifier: GPL-3.0-only
//! Made-up files come back as they were, and damaged ones say what is wrong and where.

mod damaged;
#[allow(clippy::redundant_pub_crate)]
mod made;

use made::{colours, controls, mesh, of_corners, of_vertices, shapes};
use nvdata_testkit::{covers, ids};

use crate::ctl::{Controls, Layout};
use crate::egm::Shapes;
use crate::egt::Colours;
use crate::tri::{FaceMesh, NamedVertex, Texture};

fn words(bytes: &[u8]) -> Vec<u32> {
    let words = bytes.as_chunks::<4>().0.iter();
    words.map(|word| u32::from_le_bytes(*word)).collect()
}

#[test]
fn a_mesh_comes_back_with_its_expressions_and_every_form_of_texture() {
    covers(&[ids::formats::faces::FACE_MESH]);
    for texture in [Texture::None, of_vertices(), of_corners()] {
        let mesh = mesh(texture);
        assert_eq!(FaceMesh::read(&mesh.write().unwrap()), Ok(mesh));
    }
}

/// The header as the maker of the format describes it, written out by hand (C7).
#[test]
fn the_header_of_a_mesh_is_as_it_is_described() {
    let file = mesh(of_corners()).write().unwrap();
    assert_eq!(&file[..8], b"FRTRI003");
    let header = words(&file[8..64]);
    assert_eq!(header, [6, 2, 1, 1, 1, 4, 1, 2, 3, 3, 0, 0, 0, 0]);
    // Vertices of the mesh, those that expressions go to, then the triangles.
    assert_eq!(words(&file[64..68]), [0]);
    let triangles = 64 + 12 * (6 + 3);
    assert_eq!(words(&file[triangles..triangles + 12]), [0, 1, 2]);
}

#[test]
fn the_names_of_places_may_have_letters_of_two_bytes() {
    let mut face = mesh(Texture::None);
    face.named_vertices.clear();
    face.targets.clear();
    face.expressions.clear();
    let mut file = face.write().unwrap();
    // The last bytes are the length and the letters of the one name that is left.
    file.truncate(file.len() - 12);
    file[8 + 4 * 6] = 2;
    file.extend_from_slice(&[3, 0, 0, 0, b'E', 0, 0xe9, 0, 0, 0]);
    let read = FaceMesh::read(&file).unwrap();
    assert_eq!(read.named_places[0].name, "E\u{e9}");
    assert_eq!(read.trailing, 0);
    // Written again they still have two bytes, only the zero at the end is gone.
    let again = read.write().unwrap();
    assert_eq!(again[8 + 4 * 6], 2);
    assert!(again.ends_with(&[2, 0, 0, 0, b'E', 0, 0xe9, 0]));
    assert_eq!(FaceMesh::read(&again), Ok(read));
}

#[test]
fn shapes_come_back_and_say_how_far_a_vertex_moves() {
    covers(&[ids::formats::faces::FACE_SHAPES]);
    let shapes = shapes();
    let file = shapes.write().unwrap();
    assert_eq!(&file[..8], b"FREGM002");
    assert_eq!(words(&file[8..24]), [6, 3, 2, 77]);
    assert_eq!(file.len(), 64 + 5 * (4 + 6 * 6));
    assert_eq!(Shapes::read(&file).as_ref(), Ok(&shapes));
    let mode = &shapes.symmetric[1];
    assert_eq!(mode.of(4), Some([50.0, 1.0, -50.0]));
    assert_eq!(mode.of(6), None);
}

#[test]
fn colours_come_back_row_by_row_and_say_how_a_pixel_changes() {
    covers(&[ids::formats::faces::FACE_COLOURS]);
    let colours = colours();
    let file = colours.write().unwrap();
    assert_eq!(&file[..8], b"FREGT003");
    assert_eq!(words(&file[8..28]), [2, 3, 2, 1, 78]);
    assert_eq!(file.len(), 64 + 3 * (4 + 3 * 6));
    assert_eq!(Colours::read(&file).as_ref(), Ok(&colours));
    let mode = &colours.symmetric[0];
    assert_eq!(mode.of(5), Some([3.0, -64.0, 63.5]));
    assert_eq!(mode.of(6), None);
}

#[test]
fn controls_come_back_with_and_without_the_newer_part() {
    covers(&[ids::formats::faces::FACE_CONTROLS]);
    for newer in [false, true] {
        let controls = controls(newer);
        assert_eq!(Controls::read(&controls.write().unwrap()), Ok(controls));
    }
}

/// Nothing in the file says which layout it has, so the guess may be wrong. What is left over shows it.
#[test]
fn a_wrong_guess_of_the_layout_of_the_controls_can_be_seen() {
    let read = |newer, behind: usize| {
        let mut file = controls(newer).write().unwrap();
        file.resize(file.len() + behind, 0);
        let read = Controls::read(&file).unwrap();
        (matches!(read.layout, Layout::Newer(_)), read.trailing)
    };
    let newer_part = 2 * 4 * (5 + 5 * 5);
    assert_eq!(read(false, 0), (false, 0));
    assert_eq!(read(true, 0), (true, 0));
    // A newer file with something behind its end is taken for an older one, and all of its last part is left over.
    assert_eq!(read(true, 5), (false, newer_part + 5));
    assert_eq!(read(false, newer_part - 1), (false, newer_part - 1));
    assert_eq!(read(false, newer_part + 1), (false, newer_part + 1));
}

#[test]
fn a_vertex_with_a_name_is_found_only_when_it_is_there() {
    let mut mesh = mesh(Texture::None);
    mesh.named_vertices.push(NamedVertex::new(6, "MadeBehind"));
    let read = FaceMesh::read(&mesh.write().unwrap()).unwrap();
    let places = read.named_vertices.iter().map(|named| read.place_of(named));
    assert_eq!(places.collect::<Vec<_>>(), [Some([4.0, 0.5, -1.0]), None]);
}

#[test]
fn files_without_anything_in_them_are_read() {
    let mesh = FaceMesh::default();
    assert_eq!(FaceMesh::read(&mesh.write().unwrap()), Ok(mesh));
    let shapes = Shapes::default();
    assert_eq!(Shapes::read(&shapes.write().unwrap()), Ok(shapes));
    let colours = Colours::default();
    assert_eq!(Colours::read(&colours.write().unwrap()), Ok(colours));
}

/// What follows the last thing that is described is no reason to be without a face, but somebody should know of it.
#[test]
fn bytes_behind_the_end_are_counted_and_not_written_again() {
    let end = |mut file: Vec<u8>| {
        file.extend_from_slice(&[9; 5]);
        file
    };
    let mesh = FaceMesh::read(&end(mesh(Texture::None).write().unwrap())).unwrap();
    let shapes = Shapes::read(&end(shapes().write().unwrap())).unwrap();
    let colours = Colours::read(&end(colours().write().unwrap())).unwrap();
    let controls = Controls::read(&end(controls(false).write().unwrap())).unwrap();
    let trailing = [
        mesh.trailing,
        shapes.trailing,
        colours.trailing,
        controls.trailing,
    ];
    assert_eq!(trailing, [5; 4]);
    assert!(mesh.write().is_err() && shapes.write().is_err());
    assert!(colours.write().is_err() && controls.write().is_err());
}
