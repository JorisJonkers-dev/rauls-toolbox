// SPDX-License-Identifier: GPL-3.0-only
//! Damaged files.

use super::made::{colours, controls, mesh, of_corners, of_vertices, shapes};
use super::*;
use crate::ctl::{Modes, PEOPLES, Usual, WAYS, Way};
use crate::{FaceError, MAX_SIDE};

/// Puts one word into a file.
fn with(mut file: Vec<u8>, at: usize, word: u32) -> Vec<u8> {
    file[at..at + 4].copy_from_slice(&word.to_le_bytes());
    file
}

fn why<T: std::fmt::Debug>(read: crate::Result<T>) -> String {
    read.unwrap_err().to_string()
}

/// What a reader says of a file that it refuses.
type Said = fn(&[u8]) -> Option<String>;

fn every_kind() -> [(Vec<u8>, Said); 5] {
    fn said<T>(read: crate::Result<T>) -> Option<String> {
        read.err().map(|error| error.to_string())
    }
    [
        (mesh(of_corners()).write().unwrap(), |file| {
            said(FaceMesh::read(file))
        }),
        (mesh(of_vertices()).write().unwrap(), |file| {
            said(FaceMesh::read(file))
        }),
        (shapes().write().unwrap(), |file| said(Shapes::read(file))),
        (colours().write().unwrap(), |file| said(Colours::read(file))),
        (controls(true).write().unwrap(), |file| {
            said(Controls::read(file))
        }),
    ]
}

#[test]
fn a_file_that_ends_too_early_is_refused_wherever_it_ends() {
    covers(&[ids::formats::faces::FACE_HOSTILE_INPUT]);
    // The older form of the controls is a whole file: it ends before the part that only newer ones have.
    let older = controls(false).write().unwrap().len();
    for (file, read) in every_kind() {
        assert_eq!(read(&file), None);
        for end in 0..file.len() {
            let is_older = file.starts_with(b"FRCTL") && end >= older;
            assert_eq!(read(&file[..end]).is_none(), is_older, "{end}");
        }
    }
}

#[test]
fn a_file_of_another_kind_is_refused_by_the_letters_at_its_start() {
    for (mut file, read) in every_kind() {
        file[7] ^= 1;
        let said = read(&file).unwrap();
        assert!(
            said.starts_with("the file does not start with FR"),
            "{said}"
        );
    }
}

/// No word of a file can make a reader panic or take much memory, whatever stands in it.
#[test]
fn every_word_of_a_file_may_be_wrong() {
    for (file, read) in every_kind() {
        for at in 8..file.len() - 4 {
            for word in [u32::MAX, 0x7fff_ffff, 0, 1 << 20, f32::NAN.to_bits()] {
                read(&with(file.clone(), at, word));
            }
        }
    }
}

#[test]
fn a_count_that_the_file_has_no_room_for_is_refused_before_memory_is_taken() {
    let mesh_file = || mesh(of_corners()).write().unwrap();
    let cases = [
        // The words of the header of a mesh, one after the other.
        (
            8,
            1 << 20,
            "1048576 vertices should follow at offset 64, but there is room for",
        ),
        (
            8,
            1 << 21,
            "the file has 2097152 vertices, more than the limit of 1048576",
        ),
        (
            12,
            1 << 30,
            "1073741824 triangles should follow at offset 172, but",
        ),
        (
            16,
            1 << 30,
            "1073741824 quads should follow at offset 196, but",
        ),
        (
            20,
            60_000,
            "60000 named vertices should follow at offset 212, but",
        ),
        (
            20,
            1 << 17,
            "the file has 131072 named vertices, more than the limit of 65536",
        ),
        (
            28,
            1 << 30,
            "1073741824 points of the picture should follow at",
        ),
        (36, 60_000, "60000 expressions should follow at"),
        (
            40,
            60_000,
            "60000 expressions with a target should follow at",
        ),
        (
            44,
            1 << 20,
            "1048576 vertices that expressions go to should follow at offset 136",
        ),
    ];
    for (at, count, expected) in cases {
        let said = why(FaceMesh::read(&with(mesh_file(), at, count)));
        assert!(said.starts_with(expected), "{said}");
    }
    let said = why(Shapes::read(&with(shapes().write().unwrap(), 12, 1000)));
    assert_eq!(
        said,
        "1000 symmetric modes should follow at offset 64, but there is room for 5 at most"
    );
    let said = why(Colours::read(&with(colours().write().unwrap(), 8, 10_000)));
    assert_eq!(
        said,
        "the file has 10000 rows of pixels, more than the limit of 8192"
    );
    let said = why(Controls::read(&with(
        controls(false).write().unwrap(),
        32,
        60_000,
    )));
    assert!(said.starts_with("60000 controls should follow at offset 36"));
}

#[test]
fn a_corner_that_is_not_there_is_named_with_its_place() {
    let file = || mesh(of_corners()).write().unwrap();
    let said = why(FaceMesh::read(&with(file(), 172, 6)));
    assert_eq!(said, "offset 172 names vertex number 6, but there are 6");
    // The third corner of the first triangle of the picture: behind the corners, the two names and the four points.
    let named = 196 + 16 + (8 + 7) + (20 + 8);
    let said = why(FaceMesh::read(&with(file(), named + 32 + 8, 4)));
    assert_eq!(said, "offset 295 names point number 4, but there are 4");
    // The last word of the file is the one vertex of the last target.
    let last = file().len() - 4;
    let said = why(FaceMesh::read(&with(file(), last, 9)));
    assert_eq!(
        said,
        format!("offset {last} names vertex number 9, but there are 6")
    );
}

#[test]
fn a_number_that_is_none_or_far_too_large_is_refused() {
    for (number, at) in [(f32::NAN, 64), (f32::INFINITY, 68), (-2e9, 72)] {
        let file = with(mesh(Texture::None).write().unwrap(), at, number.to_bits());
        let expected = format!("a vertex at offset {at} is no number, or far too large");
        assert_eq!(why(FaceMesh::read(&file)), expected);
        let file = with(shapes().write().unwrap(), 64, number.to_bits());
        let expected = "the scale of a move at offset 64 is no number, or far too large";
        assert_eq!(why(Shapes::read(&file)), expected);
    }
}

#[test]
fn the_vertices_that_expressions_go_to_must_be_as_many_as_the_header_says() {
    let file = mesh(Texture::None).write().unwrap();
    // The last target has one vertex; its count is the word before the last.
    let more = with(file.clone(), file.len() - 8, 0);
    let said = why(FaceMesh::read(&more));
    let expected =
        "the file starts with 3 vertices that expressions go to, but 2 are used up to offset";
    let end = more.len() - 4;
    assert_eq!(said, format!("{expected} {end}"));
    let mut fewer = file;
    let count = fewer.len() - 8;
    fewer = with(fewer, count, 2);
    fewer.extend_from_slice(&[0; 4]);
    let said = why(FaceMesh::read(&fewer));
    let expected =
        "the file starts with 3 vertices that expressions go to, but 4 are used up to offset";
    assert_eq!(said, format!("{expected} {}", fewer.len()));
}

/// The error of a writer is that of the reader for the file that it would have written.
#[test]
fn what_a_reader_refuses_is_not_written() {
    let mut wrong = mesh(of_corners());
    wrong.triangles[0][2] = 99;
    assert_eq!(
        why(wrong.write()),
        "offset 180 names vertex number 99, but there are 6"
    );
    let mut wrong = mesh(Texture::None);
    wrong.targets[2].vertices[0].0 = 6;
    let said = why(wrong.write());
    assert!(
        said.ends_with("names vertex number 6, but there are 6"),
        "{said}"
    );
    let mut wrong = mesh(of_corners());
    if let Texture::OfCorners { quads, .. } = &mut wrong.texture {
        quads[0][3] = 4;
    }
    let said = why(wrong.write());
    assert!(
        said.ends_with("names point number 4, but there are 4"),
        "{said}"
    );
    let mut wrong = shapes();
    wrong.symmetric[0].scale = f32::NAN;
    let expected = "the scale of a move at offset 64 is no number, or far too large";
    assert_eq!(why(wrong.write()), expected);
    let wrong = Colours {
        rows: MAX_SIDE + 1,
        ..Colours::default()
    };
    let expected = "the file has 8193 rows of pixels, more than the limit of 8192";
    assert_eq!(why(wrong.write()), expected);
}

/// What the reader takes and gives back as something else.
#[test]
fn what_would_not_read_back_as_the_same_is_not_written() {
    let expected = FaceError::CannotWrite("it would not read back as the same");
    let mut wrong = mesh(Texture::None);
    wrong.expressions[0].name.push('\0');
    assert_eq!(wrong.write(), Err(expected.clone()));
    // Without modes the newer part of the controls has no bytes.
    let nothing = Controls {
        modes: Modes::default(),
        layout: Layout::Newer(Default::default()),
        age_and_sex: vec![Default::default(); PEOPLES],
        ways: vec![Way::default(); WAYS],
        usual: vec![Usual::default(); PEOPLES],
        ..Controls::default()
    };
    assert_eq!(nothing.write(), Err(expected));
    let layout = Layout::Older;
    let older = Controls { layout, ..nothing };
    assert!(older.write().is_ok());
}

#[test]
fn values_that_do_not_fit_together_are_not_written() {
    let mut wrong = mesh(of_vertices());
    wrong.vertices.pop();
    assert!(wrong.write().is_err());
    let mut wrong = mesh(Texture::None);
    wrong.expressions[0].moves.steps.pop();
    assert!(wrong.write().is_err());
    let mut wrong = colours();
    wrong.symmetric[1].blue.pop();
    assert!(wrong.write().is_err());
    let mut wrong = controls(false);
    wrong.shape[0].axis.pop();
    assert!(wrong.write().is_err());
    let mut wrong = controls(false);
    wrong.ways.pop();
    assert!(wrong.write().is_err());
}
