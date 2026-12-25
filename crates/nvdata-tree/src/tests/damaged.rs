// SPDX-License-Identifier: GPL-3.0-only
//! Damaged files.

use super::made::block;
use super::*;

fn why(sections: &[Section]) -> String {
    let read = Tree::read(&section::write(sections).unwrap());
    read.unwrap_err().to_string()
}

fn changed(number: u32, mut what: impl FnMut(&mut Section)) -> String {
    let mut tree = tree();
    assert!(change(&mut tree, number, &mut what));
    why(&tree)
}

#[test]
fn a_file_that_ends_too_early_is_refused_wherever_it_ends_inside_a_section() {
    covers(&[ids::formats::trees::TREE_HOSTILE_INPUT]);
    let file = file();
    // A file may end between two of the outer sections: it is an older one then.
    let outer: Vec<usize> = section::read(&file).unwrap()[1..]
        .iter()
        .map(|section| section.at)
        .collect();
    for end in 0..file.len() {
        let read = section::read(&file[..end]);
        assert_eq!(read.is_ok(), outer.contains(&end), "{end}");
    }
}

/// No word of a file can make the reader panic or take much memory, whatever stands in it.
#[test]
fn every_word_of_a_file_may_be_wrong() {
    // The whole tree is long, so only every seventh place of it is damaged.
    for (tree, step) in [(old_tree(), 1), (tree(), 7)] {
        let file = section::write(&tree).unwrap();
        for at in (0..=file.len() - 4).step_by(step) {
            for word in [u32::MAX, 0x7fff_ffff, 0, 1002, f32::NAN.to_bits()] {
                let mut file = file.clone();
                file[at..at + 4].copy_from_slice(&word.to_le_bytes());
                let _ = Tree::read(&file);
            }
        }
    }
}

#[test]
fn a_file_of_another_kind_or_version_is_refused() {
    let expected = "the file does not start with section 1000 and the text __IdvSpt_02_, the only version read";
    for bytes in [&b""[..], b"MADE UP FILE", &file()[1..]] {
        assert_eq!(section::read(bytes).unwrap_err().to_string(), expected);
    }
    let mut file = file();
    file[18] = b'3';
    assert_eq!(section::read(&file), Err(TreeError::BadMagic));
}

#[test]
fn a_section_that_is_not_described_ends_the_reading_and_is_named() {
    let mut file = file();
    let end = file.len();
    file.extend_from_slice(&[0x0f, 0x27, 0, 0, 1, 2, 3]);
    let said = section::read(&file).unwrap_err().to_string();
    assert_eq!(
        said,
        format!(
            "section 9999 at offset {end}, after section 75001, is not known, so nothing behind it can be read"
        )
    );
}

#[test]
fn blocks_must_fit_into_each_other() {
    let read = |more: &[u32]| {
        let mut file = section::write(&old_tree()).unwrap();
        let end = file.len();
        file.extend(more.iter().flat_map(|number| number.to_le_bytes()));
        (end, section::read(&file).map(|_| ()))
    };
    let (at, said) = read(&[8001]);
    let (number, open) = (8001, None);
    assert_eq!(said, Err(TreeError::WrongEnd { number, at, open }));
    let (end, said) = read(&[8000, 9000, 8001]);
    let (at, open) = (end + 8, Some(9000));
    assert_eq!(said, Err(TreeError::WrongEnd { number, at, open }));
    let (end, said) = read(&[8000, 9000]);
    let (number, at) = (9000, end + 4);
    assert_eq!(said, Err(TreeError::NotClosed { number, at }));
    let (end, said) = read(&[8000; 100]);
    assert_eq!(said, Err(TreeError::TooDeep { at: end + 4 * 8 }));
}

#[test]
fn more_sections_than_the_limit_are_refused() {
    let first = section::write(&[Section {
        value: Value::Text(b"__IdvSpt_02_".to_vec()),
        ..block(1000, Vec::new())
    }])
    .unwrap();
    let marks = 60002_u32.to_le_bytes().repeat(crate::MAX_SECTIONS);
    let at = first.len() + marks.len() - 8;
    let file = [first, marks].concat();
    assert_eq!(section::read(&file), Err(TreeError::TooManySections { at }));
}

#[test]
fn counts_that_do_not_agree_are_refused() {
    for (number, found) in [
        (1014, 3),
        (1006, 2),
        (13008, 1),
        (71001, 1),
        (71004, 4),
        (71012, 6),
        (60007, 2),
        (60008, 1),
    ] {
        let mut at = 0;
        let mut sections = section::read(&file()).unwrap();
        change(&mut sections, number, &mut |section| {
            section.value = Value::Int(9);
            at = section.at;
        });
        let mut file = file();
        file[at + 4] = 9;
        let said = Tree::read(&file).unwrap_err().to_string();
        // The pictures are counted when the sections get a meaning, all others also before they are written.
        if ![60007, 60008].contains(&number) {
            assert_eq!(section::write(&sections).unwrap_err().to_string(), said);
        }
        let expected = format!("says that there are 9, but there are {found}");
        assert!(said.starts_with(&format!("section {number} at")), "{said}");
        assert!(said.ends_with(&expected), "{said}");
    }
}

/// A block with very many of both. Comparing each with all of the others would take this test from milliseconds to many
/// seconds.
#[test]
fn a_block_may_say_very_often_how_many_there_are_of_very_many() {
    let many = crate::MAX_SECTIONS / 4;
    let mut inside = vec![block(1007, Vec::new()); many];
    let mut count = block(1006, Vec::new());
    count.value = Value::Int(i32::try_from(many).unwrap());
    inside.extend(vec![count; many]);
    let first = Section {
        value: Value::Text(b"__IdvSpt_02_".to_vec()),
        ..block(1000, inside)
    };
    let read = section::read(&section::write(&[first]).unwrap()).unwrap();
    assert_eq!(read[0].inside.len(), 2 * many);
}

#[test]
fn a_length_that_the_file_has_no_room_for_is_refused_before_memory_is_taken() {
    let mut file = file();
    file[28..32].copy_from_slice(&(1_u32 << 30).to_le_bytes());
    let said = section::read(&file).unwrap_err().to_string();
    assert!(said.starts_with("1073741824 letters should follow at offset 32, but there is room"));
}

#[test]
fn a_section_that_every_tree_has_is_missed() {
    let said = changed(1002, |section| drop(section.inside.remove(4)));
    assert_eq!(said, "section 2005 is missing in block 1002 at offset 20");
    let said = changed(16000, |section| section.inside.truncate(12));
    assert!(
        said.starts_with("section 16003 is missing in block 16000 at"),
        "{said}"
    );
}

#[test]
fn a_number_that_is_none_or_far_too_large_is_refused() {
    for number in [f32::NAN, f32::INFINITY, -2e9] {
        let said = changed(75005, |section| section.value = Value::Floats(vec![number]));
        assert!(said.starts_with("section 75005 at offset"), "{said}");
        assert!(said.ends_with("has a number that is none, or far too large"));
        let said = changed(10002, |section| {
            section.value = Value::Quads(vec![[number; 8]]);
        });
        assert!(said.starts_with("section 10002 at offset"), "{said}");
    }
}

/// A text that is no curve, where the reading stops, and what should be there.
#[test]
fn a_curve_that_cannot_be_read_says_where() {
    let start = 108;
    for (text, place, expected) in [
        ("", 0, "BezierSpline"),
        ("Made 1 2 3 { }", 0, "BezierSpline"),
        ("BezierSpline 1 2", 16, "a number"),
        ("BezierSpline 1 two 3 { }", 15, "a number"),
        ("BezierSpline 1 inf 3 { }", 15, "a number"),
        ("BezierSpline 1 2 3 4", 19, "{"),
        ("BezierSpline 1 2 3 { 1 2 3 4 5", 30, "}"),
        (
            "BezierSpline 1 2 3 { 1 2 3 }",
            27,
            "five numbers for each point",
        ),
        (
            "BezierSpline 1 2 3 { 2 1 2 3 4 5 }",
            33,
            "as many points as it says",
        ),
        ("BezierSpline 1 2 3 { } 4", 23, "nothing more"),
    ] {
        let at = start + place;
        let number = 6000;
        let error = TreeError::BadCurve {
            number,
            at,
            expected,
        };
        assert_eq!(curve(text), Err(error), "{text}");
    }
}

/// Only sections that were made in code can hold the wrong thing.
#[test]
fn a_section_with_the_wrong_kind_of_value_is_refused() {
    for number in [2000, 2001, 2005, 4000, 4001, 6000, 10002] {
        let mut tree = tree();
        change(&mut tree, number, &mut |section| {
            section.value = Value::Mark;
        });
        let written = section::write(&tree).unwrap_err();
        assert!(
            matches!(written, TreeError::WrongKind { number: said, at } if said == number && at > 0),
            "{written}"
        );
        let at = 0;
        assert_eq!(Tree::of(tree), Err(TreeError::WrongKind { number, at }));
    }
}

/// What the reader would refuse, or would read as something else, is not written.
#[test]
fn sections_that_make_no_file_are_not_written() {
    let first = |inside| {
        [Section {
            value: Value::Text(b"__IdvSpt_02_".to_vec()),
            ..block(1000, inside)
        }]
    };
    let written = |inside| section::write(&first(inside)).map(|file| file.len());
    let (start, at) = (20, 20);
    let wrong = |number, at| Err(TreeError::WrongKind { number, at });
    assert_eq!(written(Vec::new()), Ok(start + 4));
    let two = Section {
        value: Value::Floats(vec![1.0, 2.0]),
        ..block(2001, Vec::new())
    };
    assert_eq!(written(vec![two]), wrong(2001, at));
    // A mark that ends no block has nothing inside.
    let marks = block(60002, vec![block(60003, Vec::new())]);
    assert_eq!(written(vec![marks]), wrong(60002, at));
    let (number, after) = (9999, 1000);
    let unknown = written(vec![block(number, Vec::new())]);
    assert_eq!(
        unknown,
        Err(TreeError::UnknownSection { number, at, after })
    );
    // 40007 ends 40006, so neither stands alone, and one is not in the other.
    let [before, behind] = [40006, 40007].map(|number| block(number, Vec::new()));
    let end = |number, at, open| Err(TreeError::WrongEnd { number, at, open });
    assert_eq!(
        written(vec![before.clone(), behind.clone()]),
        Ok(start + 16)
    );
    assert_eq!(
        written(vec![before.clone()]),
        end(1001, at + 4, Some(40006))
    );
    assert_eq!(written(vec![behind.clone()]), end(40007, at, Some(1000)));
    let inside = block(40006, vec![behind]);
    assert_eq!(written(vec![inside]), end(40007, at + 4, Some(40006)));
    let mut deep = block(8000, Vec::new());
    for _ in 0..1000 {
        deep = block(8000, vec![deep]);
    }
    let at = start + 4 * (crate::MAX_DEPTH - 1);
    assert_eq!(written(vec![deep]), Err(TreeError::TooDeep { at }));
    assert_eq!(section::write(&[]), Err(TreeError::BadMagic));
}
