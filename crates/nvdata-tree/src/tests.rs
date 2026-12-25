// SPDX-License-Identifier: GPL-3.0-only
//! A made-up tree comes back as it was, with a meaning, and damaged files say what is wrong and where.

mod damaged;
#[allow(clippy::redundant_pub_crate)]
mod made;

use made::{old_tree, tree};
use nvdata_testkit::{covers, ids};

use crate::curve::Curve;
use crate::section::{self, Section, Value};
use crate::tree::{Solid, Tree};
use crate::{Result, TreeError};

fn file() -> Vec<u8> {
    section::write(&tree()).unwrap()
}

/// The section with this number, however deep, and what `change` makes of it.
fn change(sections: &mut [Section], number: u32, change: &mut dyn FnMut(&mut Section)) -> bool {
    sections.iter_mut().any(|section| {
        if section.number == number {
            change(section);
            return true;
        }
        self::change(&mut section.inside, number, change)
    })
}

/// A curve that stands in a file as section 6000 at offset 100.
fn curve(text: &str) -> Result<Curve> {
    Curve::read(&Section {
        number: 6000,
        value: Value::Text(text.as_bytes().to_vec()),
        inside: Vec::new(),
        at: 100,
    })
}

#[test]
fn a_file_comes_back_byte_for_byte() {
    covers(&[ids::formats::trees::TREE_ROUND_TRIP]);
    for tree in [old_tree(), tree()] {
        let file = section::write(&tree).unwrap();
        let read = section::read(&file).unwrap();
        assert_eq!(section::write(&read).as_ref(), Ok(&file));
        // The same but for the places, which only a file has.
        let places = |mut list: Vec<Section>| {
            fn forget(list: &mut [Section]) {
                for section in list {
                    section.at = 0;
                    forget(&mut section.inside);
                }
            }
            forget(&mut list);
            list
        };
        assert_eq!(places(read), tree);
    }
}

/// The tests of a whole tree say something of every section that the reader knows.
#[test]
fn the_made_up_tree_has_one_of_everything() {
    fn numbers(sections: &[Section], out: &mut Vec<u32>) {
        for section in sections {
            out.push(section.number);
            out.extend(section::end_of(section.number));
            numbers(&section.inside, out);
        }
    }
    let mut known = section::KINDS.map(|(_, numbers)| numbers).concat();
    let mut made = Vec::new();
    numbers(&tree(), &mut made);
    known.sort_unstable();
    made.sort_unstable();
    made.dedup();
    assert_eq!(made, known);
}

/// The first bytes as they are described, written out by hand, and a block with its end (C1 to C4).
#[test]
fn numbers_are_little_endian_and_a_block_ends_with_a_section() {
    let file = file();
    assert_eq!(&file[..8], &[0xe8, 3, 0, 0, 12, 0, 0, 0]);
    assert_eq!(&file[8..20], b"__IdvSpt_02_");
    assert_eq!(&file[20..28], &[0xea, 3, 0, 0, 0xd0, 7, 0, 0]);
    let end = 75001_u32.to_le_bytes();
    assert_eq!(&file[file.len() - 4..], &end);
}

#[test]
fn every_part_of_a_tree_has_a_meaning() {
    covers(&[ids::formats::trees::TREE_PARTS]);
    let Tree { parts, left_out } = Tree::read(&file()).unwrap();
    let wood = &parts.growth.wood;
    assert_eq!((wood.bark.as_str(), wood.seed), ("made-2000", 5));
    assert_eq!((wood.far, wood.near, wood.size), (1.0, 3.0, 6.0));
    let levels = &wood.levels.list;
    assert_eq!(levels.len(), 3);
    assert_eq!((levels[1].length.from, levels[1].length.to), (4.0, 90.5));
    assert_eq!((levels[2].sides, levels[2].next_count), (8, 12.0));
    let kinds = &parts.growth.leaves.kinds.list;
    assert_eq!((kinds.len(), kinds[1].size), (2, [5.0, 6.0, 7.0]));
    assert_eq!(parts.light.leaves[12], 17.0);
    assert_eq!(parts.detail.steps.leaf_steps, 11);
    assert_eq!(parts.shared_picture.fronds.0, [[4.0; 8], [0.5; 8]]);
    assert_eq!(parts.fronds.profile.points.len(), 2);
    assert_eq!(parts.fronds.kinds[0].picture, "made-14002");
    assert_eq!(parts.bark_turns.0.len(), 3);
    assert_eq!(parts.flares.unwrap().0[3].count, 3);
    let surfaces = parts.surfaces.unwrap().list;
    assert!(surfaces[0].alike.is_none() && surfaces[1].alike == Some(true));
    let roots = parts.roots.unwrap();
    assert_eq!((roots.count, roots.growth.level.pieces), (5.0, 9));
    assert_eq!(roots.surface.bark_turn.twist, 3.0);
    assert_eq!(roots.surface.surface.gnarl_along.from, 22.0);
    assert_eq!(parts.picture_places.unwrap().list.len(), 21);
    let mesh = &parts.leaf_meshes.unwrap().list[0];
    assert_eq!(mesh.vertices[3].texture, [10.0, 11.0]);
    assert_eq!(mesh.triangles().unwrap(), [[0, 1, 2], [2, 1, 3]]);
    assert_eq!(parts.leaf_forms.unwrap().list.len(), 2);
    assert_eq!(parts.capsule_turns.unwrap().list[1].z, 6.0);
    assert_eq!(parts.turn.unwrap().angle, 2.0);

    // What is described without a meaning, in the order of the file.
    let numbers: Vec<u32> = left_out.iter().map(|one| one.number).collect();
    let mut expected = vec![2002, 3003, 3004, 3005, 3006, 4006, 4007, 4006, 4007, 1011];
    expected.extend([14003, 18002, 18003, 18004, 19000, 20003, 20004, 20005]);
    expected.extend([23002, 23003]);
    assert_eq!(numbers, expected);
}

#[test]
fn the_solid_parts_keep_their_order() {
    let tree = Tree::read(&file()).unwrap();
    let solids = tree.parts.solids.unwrap().0;
    let capsule = Solid::Capsule {
        place: [3.0, 4.0, 5.0],
        radius: 6.0,
        length: 7.0,
    };
    let ball = Solid::Ball {
        place: [2.0, 3.0, 4.0],
        radius: 5.0,
    };
    let cuboid = Solid::Cuboid([[4.0, 5.0, 6.0], [7.0, 8.0, 9.0]]);
    assert_eq!(solids, [capsule, ball, cuboid, capsule]);
}

#[test]
fn pictures_are_sorted_by_what_they_are_for() {
    let tree = Tree::read(&file()).unwrap();
    let pictures = tree.parts.pictures.unwrap();
    let lists = [
        &pictures.bark,
        &pictures.leaves,
        &pictures.fronds,
        &pictures.shared,
        &pictures.all_around,
    ];
    assert_eq!(lists.map(Vec::len), [1, 2, 1, 1, 1]);
    assert_eq!(pictures.leaves[1].normals, "made-70004");
    assert_eq!(pictures.own_shadow.as_deref(), Some("made-60006"));
}

/// The bark of the roots comes in the other order than that of the levels, so no order counts.
#[test]
fn what_is_said_of_several_levels_is_split_where_a_section_comes_again() {
    let mut sections = tree();
    let bark = sections.iter_mut().find(|one| one.number == 15000);
    bark.unwrap().inside = made::list("15003f 15002b 15002b 15003f 15003f 15002b");
    let tree = Tree::read(&section::write(&sections).unwrap()).unwrap();
    assert_eq!(tree.parts.bark_turns.0.len(), 3);
}

/// A section that says a second time what can be said only once is named, and changes nothing.
#[test]
fn the_first_of_two_sections_counts_and_the_second_is_left_over() {
    let mut sections = tree();
    let again = |inside: &mut Vec<Section>, first: u32| {
        let first = inside.iter().find(|one| one.number == first).unwrap();
        let mut again = first.clone();
        again.value = match again.value {
            Value::Text(_) => Value::Text(b"again".to_vec()),
            _ => Value::Int(77),
        };
        inside.push(again);
    };
    change(&mut sections, 1002, &mut |wood| {
        again(&mut wood.inside, 2005);
    });
    change(&mut sections, 60000, &mut |pictures| {
        again(&mut pictures.inside, 60006);
    });
    let Tree { parts, left_out } = Tree::read(&section::write(&sections).unwrap()).unwrap();
    assert_eq!(parts.growth.wood.seed, 5);
    let own_shadow = parts.pictures.unwrap().own_shadow;
    assert_eq!(own_shadow.as_deref(), Some("made-60006"));
    let numbers = left_out.iter().map(|one| one.number);
    let again: Vec<u32> = numbers.filter(|n| [2005, 60006].contains(n)).collect();
    assert_eq!(again, [2005, 60006]);
}

/// Numbers in a file that count vertices and meshes are only given out when these are there.
#[test]
fn a_leaf_has_only_vertices_and_a_mesh_that_are_there() {
    let read = |number: u32, said: i32| {
        let mut tree = tree();
        change(&mut tree, number, &mut |one| one.value = Value::Int(said));
        let parts = Tree::read(&section::write(&tree).unwrap()).unwrap().parts;
        (parts.leaf_meshes.unwrap(), parts.leaf_forms.unwrap())
    };
    let first = |corner| read(71013, corner).0.list[0].triangles();
    assert_eq!(first(3), Some(vec![[3, 1, 2], [2, 1, 3]]));
    assert_eq!((first(4), first(-1), first(i32::MAX)), (None, None, None));
    let (mut meshes, mut forms) = read(72003, 0);
    assert_eq!(meshes.of(&forms.list[0]), Some(&meshes.list[0]));
    assert_eq!(meshes.of(&forms.list[1]), None, "it names mesh 3");
    forms.list[0].is_mesh = false;
    assert_eq!(meshes.of(&forms.list[0]), None);
    meshes.list[0].corners.pop();
    assert_eq!(meshes.list[0].triangles(), None);
}

/// Older files end earlier (C5).
#[test]
fn an_old_tree_is_a_tree() {
    let tree = Tree::read(&section::write(&old_tree()).unwrap()).unwrap();
    assert!(tree.parts.flares.is_none() && tree.parts.pictures.is_none());
}

#[test]
fn a_curve_is_read_with_and_without_the_number_of_its_points() {
    covers(&[ids::formats::trees::TREE_CURVES]);
    let with = curve("BezierSpline 20 40 5\n{\n2\n0 1 0.6 -0.8 0.25\n1 0 1 0 0.5\n}\n\0").unwrap();
    assert_eq!((with.from, with.to, with.variance), (20.0, 40.0, 5.0));
    let [first, last] = with.points[..] else {
        panic!("{with:?}")
    };
    assert_eq!((first.place, first.direction), ([0.0, 1.0], [0.6, -0.8]));
    assert_eq!((first.weight, last.place), (0.25, [1.0, 0.0]));
    let without = curve("BezierSpline 20 40 5{0 1 0.6 -0.8 0.25 1 0 1 0 0.5}").unwrap();
    assert_eq!(without, with);
    assert_eq!(curve("BezierSpline 0 0 0 { }").unwrap(), Curve::default());
    assert_eq!(curve("BezierSpline 0 0 0 { 0 }").unwrap(), Curve::default());
}
