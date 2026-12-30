// SPDX-License-Identifier: GPL-3.0-only
//! Figures that are made here, with made-up names.

use nvdata_testkit::{covers, ids};

use super::*;
use crate::MAX_BYTES;
use crate::block::Body;
use crate::model::{Model, ModelError};

/// A quarter turn about Z: X goes to Y.
const QUARTER: [[f32; 3]; 3] = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];

fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform {
        translation: [x, y, z],
        ..Transform::default()
    }
}

fn node(name: &str, parent: Option<usize>, transform: Transform) -> Node {
    Node {
        name: name.to_owned(),
        parent,
        transform,
        hidden: false,
    }
}

/// Four corners of a square, as two triangles.
fn square() -> ModelPart {
    let plain = ModelPart {
        positions: vec![[0.0; 3], [8.0, 0.0, 0.0], [8.0, 8.0, 0.0], [0.0, 8.0, 0.0]],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        ..ModelPart::default()
    };
    ModelPart {
        // The one that the reader gives for it.
        surface: Some(plain.whole_surface()),
        ..plain
    }
}

/// Two bones that share a square, in two partitions.
fn skin() -> Skin {
    let bone = |node, x, weights: &[(u16, f32)]| Bone {
        node,
        transform: at(x, 0.0, 0.0),
        centre: [1.0, 2.0, 3.0],
        radius: 4.0,
        weights: weights.to_vec(),
    };
    let piece = |number, vertices: [u16; 3], weights: [f32; 6]| Partition {
        body_part: Some(BodyPart { flags: 257, number }),
        bones: vec![1, 0],
        vertices: vertices.to_vec(),
        weights_per_vertex: 2,
        weights: weights.to_vec(),
        weight_bones: vec![1, 0, 1, 0, 1, 0],
        triangles: vec![[0, 1, 2]],
    };
    Skin {
        root: Some(0),
        transform: at(0.0, 0.0, -5.0),
        bones: vec![
            bone(1, -1.0, &[(0, 1.0), (1, 0.25), (2, 0.5)]),
            bone(2, -2.0, &[(1, 0.75), (2, 0.5), (3, 1.0)]),
        ],
        partitions: vec![
            piece(3, [0, 1, 2], [1.0, 0.0, 0.25, 0.75, 0.5, 0.5]),
            piece(103, [0, 2, 3], [1.0, 0.0, 0.5, 0.5, 0.0, 1.0]),
        ],
    }
}

fn figure() -> Figure {
    let turned = Transform {
        rotation: QUARTER,
        scale: 2.0,
        translation: [1.0, 0.0, 0.0],
    };
    Figure {
        nodes: vec![
            node("Made Root", None, at(0.0, 0.0, 10.0)),
            node("Made Arm", Some(0), turned),
            node("Made Hand", Some(1), at(3.0, 0.0, 0.0)),
            Node {
                hidden: true,
                ..node("Made Tail", Some(0), Transform::default())
            },
        ],
        parts: vec![
            FigurePart {
                name: "Made Skin".to_owned(),
                node: Some(0),
                part: ModelPart {
                    transform: at(0.0, 0.0, 5.0),
                    ..square()
                },
                hidden: false,
                skin: Some(skin()),
            },
            FigurePart {
                name: "Made Ring".to_owned(),
                node: Some(2),
                part: square(),
                ..FigurePart::default()
            },
            FigurePart {
                node: Some(3),
                part: square(),
                hidden: true,
                ..FigurePart::default()
            },
        ],
        hangs_from: Some("Made Hook".to_owned()),
        left_out: Vec::new(),
    }
}

const DISMEMBER: &[u8] = b"BSDismemberSkinInstance";

fn kind(file: &NifFile, block: usize) -> &[u8] {
    &file.header.block_types[usize::from(file.blocks[block].type_index)]
}

/// The bytes of the first block of a type.
fn bytes<'a>(file: &'a mut NifFile, of: &[u8]) -> &'a mut Vec<u8> {
    let block = (0..file.blocks.len()).find(|block| kind(file, *block) == of);
    let Body::Opaque(bytes) = &mut file.blocks[block.unwrap()].body else {
        panic!("a block without a type of its own")
    };
    bytes
}

fn said(file: &NifFile) -> String {
    Figure::of(file).unwrap_err().to_string()
}

/// What is said of the figure whose skin block or one of its data has these bytes at a place.
fn said_of(of: &[u8], place: usize, new: &[u8]) -> String {
    let mut file = figure().to_file().unwrap();
    bytes(&mut file, of)[place..place + new.len()].copy_from_slice(new);
    let said = said(&file);
    let (_, said) = said.split_once(' ').unwrap();
    said.split_once(' ').unwrap().1.to_owned()
}

#[test]
fn a_figure_comes_back_from_its_file_with_all_that_it_had() {
    covers(&[ids::formats::meshes_and_images::NIF_SKELETON_AND_SKIN]);
    let made = figure();
    let file = made.to_file().unwrap();
    let read = Figure::read(&file.write().unwrap()).unwrap();
    assert_eq!(read, made);
    // And once more, to the byte.
    assert_eq!(read.to_file().unwrap(), file);

    let mut plain = made;
    let skin = plain.parts[0].skin.as_mut().unwrap();
    skin.partitions.clear();
    skin.root = None;
    let file = plain.to_file().unwrap();
    assert!((0..file.blocks.len()).any(|block| kind(&file, block) == b"NiSkinInstance"));
    assert_eq!(Figure::of(&file).unwrap(), plain);
}

/// Parts of robots have such a node at the root, and hang from the bone that it names.
#[test]
fn a_figure_whose_nodes_are_of_another_type_is_the_same_figure() {
    let made = figure();
    let mut file = made.to_file().unwrap().write().unwrap();
    // The writer has no such nodes. In the header a type is its length and its name.
    let [before, after] = [&b"\x06\0\0\0NiNode"[..], b"\x0a\0\0\0BSFadeNode"];
    let place = file.windows(before.len()).position(|part| part == before);
    let place = place.unwrap();
    file.splice(place..place + before.len(), after.iter().copied());
    let read = Figure::read(&file).unwrap();
    assert_eq!(read.hangs_from, made.hangs_from);
    assert_eq!(read, made);
}

#[test]
fn a_skeleton_is_a_figure_without_parts_and_the_order_is_that_of_the_tree() {
    let made = Figure {
        nodes: vec![
            node("a", None, Transform::default()),
            node("b", Some(0), Transform::default()),
            node("c", Some(1), Transform::default()),
            node("d", Some(0), Transform::default()),
            node("", None, Transform::default()),
        ],
        ..Figure::default()
    };
    assert_eq!(Figure::of(&made.to_file().unwrap()).unwrap(), made);
}

#[test]
fn the_place_of_a_node_is_that_of_all_above_it_and_its_own() {
    covers(&[ids::formats::meshes_and_images::NIF_SKELETON_AND_SKIN]);
    let figure = figure();
    let rest = figure.places(|_, node| node.transform);
    // The arm turns X to Y and doubles, so the hand is 6 along Y from it.
    assert_eq!(rest[2].translation, [1.0, 6.0, 10.0]);
    assert_eq!(rest[2].point([1.0, 0.0, 0.0]), [1.0, 8.0, 10.0]);
    // One moved node takes along what hangs from it.
    let moved = figure.places(|number, node| match number {
        1 => at(0.0, 0.0, 1.0),
        _ => node.transform,
    });
    assert_eq!(moved[2].translation, [3.0, 0.0, 11.0]);
    assert_eq!(moved[3], rest[3]);
}

#[test]
fn the_bones_of_a_vertex_come_from_the_bones_or_else_from_the_partitions() {
    covers(&[ids::formats::meshes_and_images::NIF_SKELETON_AND_SKIN]);
    let mut skin = skin();
    let expected = [
        vec![(0, 1.0)],
        vec![(0, 0.25), (1, 0.75)],
        vec![(0, 0.5), (1, 0.5)],
        vec![(1, 1.0)],
        vec![],
    ];
    assert_eq!(skin.influences(5), expected);
    // Vertex 2 is in both partitions and counts once. Weights that are all 0 are none.
    for none in [vec![(0, 0.0)], vec![]] {
        for bone in &mut skin.bones {
            bone.weights.clone_from(&none);
        }
        assert_eq!(skin.influences(5), expected);
    }
    // Each vertex for itself: one that a bone names has only what the bones say.
    skin.bones[0].weights = vec![(1, 1.0)];
    let mut mixed = expected.clone();
    mixed[1] = vec![(0, 1.0)];
    assert_eq!(skin.influences(5), mixed);
    // A skin that was made in code can name what is not there.
    assert_eq!(skin.influences(1), expected[..1]);
}

/// The bytes of a file that this crate did not write, by the claims C2, C3, C7 and C11 of the spec.
#[test]
fn a_skin_is_read_from_the_fields_that_the_spec_gives() {
    covers(&[ids::formats::meshes_and_images::NIF_SKELETON_AND_SKIN]);
    let int = |n: i32| n.to_le_bytes().to_vec();
    let short = |n: u16| n.to_le_bytes().to_vec();
    let floats = |all: &[f32]| all.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>();
    let turn = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

    let mut file = figure().to_file().unwrap();
    *bytes(&mut file, b"NiSkinData") = [
        floats(&turn),
        floats(&[1.0, 2.0, 3.0, 4.0]),
        int(2),
        vec![0], // no weights here
        floats(&turn),
        floats(&[5.0, 6.0, 7.0, 8.0]),
        floats(&[0.5, 1.5, 2.5, 3.5]),
        short(9), // the number stands there even so
        floats(&turn),
        floats(&[0.0; 4]),
        floats(&[0.0; 4]),
        short(0),
    ]
    .concat();
    *bytes(&mut file, b"NiSkinPartition") = [
        int(2),
        // Four vertices as they are, a strip of all four, one bone and no weights.
        [4, 2, 1, 1, 1].map(short).concat(),
        short(1),
        vec![0, 0],
        short(5),
        vec![1],
        [0, 1, 2, 2, 3].map(short).concat(),
        vec![1, 0, 0, 0, 0],
        // Three with a list and no triangles.
        [3, 0, 2, 0, 2].map(short).concat(),
        [0, 1].map(short).concat(),
        vec![1],
        [3, 2, 0].map(short).concat(),
        vec![1],
        floats(&[1.0, 0.0, 0.5, 0.5, 0.25, 0.75]),
        vec![0, 1, 1, 200, 0, 1, 1, 0], // 200 belongs to a weight of 0
    ]
    .concat();
    let body_parts = [int(1), short(1), short(13)].concat();
    let instance = bytes(&mut file, b"BSDismemberSkinInstance");
    instance.truncate(24);
    instance.extend(body_parts);

    let figure = Figure::of(&file).unwrap();
    let skin = figure.parts[0].skin.as_ref().unwrap();
    assert_eq!(
        skin.transform,
        Transform {
            rotation: QUARTER,
            translation: [1.0, 2.0, 3.0],
            scale: 4.0
        }
    );
    let bone = &skin.bones[0];
    assert_eq!((bone.node, bone.transform.scale), (1, 8.0));
    assert_eq!((bone.centre, bone.radius), ([0.5, 1.5, 2.5], 3.5));
    assert_eq!(bone.weights.len(), 0);
    let [first, second] = &skin.partitions[..] else {
        panic!("two partitions")
    };
    let brain = BodyPart {
        flags: 1,
        number: 13,
    };
    assert_eq!((first.body_part, second.body_part), (Some(brain), None));
    assert_eq!(
        (&first.bones, &first.vertices),
        (&vec![1], &vec![0, 1, 2, 3])
    );
    // The strip has a repeated corner, which gives no triangle.
    assert_eq!(first.triangles, [[0, 1, 2]]);
    assert_eq!((first.weights.len(), &first.weight_bones), (0, &vec![0; 4]));
    assert_eq!(second.vertices, [3, 2, 0]);
    assert_eq!(second.weight_bones, [1, 0, 0, 1, 1, 0]);
    assert_eq!(
        skin.influences(4),
        [
            vec![(1, 0.25), (0, 0.75)],
            vec![],
            vec![(0, 0.5), (1, 0.5)],
            vec![(1, 1.0)]
        ]
    );
}

#[test]
fn a_skin_that_names_what_is_not_there_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_MOTION_HOSTILE_INPUT]);
    let short = |n: u16| n.to_le_bytes();
    let int = |n: i32| n.to_le_bytes();
    let nan = f32::NAN.to_le_bytes();
    // The skin block: the data, the partitions, the root, two and the two bones. The data: the transform of 52 bytes,
    // two, a byte, and for a bone 52 and 16 bytes, three and three weights of 6 bytes. The partitions: two, five
    // numbers, two bones, a byte, three vertices, a byte, six weights, a byte, a triangle, a byte, six bones.
    let cases: [(&[u8], usize, &[u8], &str); 16] = [
        (DISMEMBER, 0, &int(-1), "is a skin without its data"),
        (
            DISMEMBER,
            0,
            &int(0),
            "is of another type than its place asks for",
        ),
        (DISMEMBER, 4, &int(900), "names a block that is not there"),
        (
            DISMEMBER,
            8,
            &int(9),
            "is a bone of a skin and no node of the tree",
        ),
        (
            DISMEMBER,
            16,
            &int(-1),
            "is a skin with a bone that names no node",
        ),
        (
            DISMEMBER,
            16,
            &int(9),
            "is a bone of a skin and no node of the tree",
        ),
        (
            DISMEMBER,
            24,
            &int(1),
            "has more bytes than the fields of its type",
        ),
        (
            DISMEMBER,
            12,
            &int(i32::MAX),
            "does not have the fields of its type",
        ),
        (
            b"NiSkinData",
            0,
            &nan,
            "has something in a skin that is no number",
        ),
        (
            b"NiSkinData",
            52,
            &int(1),
            "has another number of bones than the skin names",
        ),
        (
            b"NiSkinData",
            127,
            &short(4),
            "has a weight for a vertex that is not there",
        ),
        (
            b"NiSkinPartition",
            0,
            &[255; 4],
            "does not have the fields of its type",
        ),
        (
            b"NiSkinPartition",
            14,
            &short(2),
            "has a partition with a bone that is not there",
        ),
        (
            b"NiSkinPartition",
            19,
            &short(4),
            "has a partition with a vertex that is not there",
        ),
        (
            b"NiSkinPartition",
            51,
            &short(3),
            "has a partition with a corner that is not there",
        ),
        (
            b"NiSkinPartition",
            58,
            &[2],
            "has a weight for a bone that is not there",
        ),
    ];
    for (of, place, new, expected) in cases {
        let said = said_of(of, place, new);
        assert_eq!(said, expected, "{} {place}", String::from_utf8_lossy(of));
    }
}

#[test]
fn a_node_that_contains_itself_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_MOTION_HOSTILE_INPUT]);
    let mut file = figure().to_file().unwrap();
    let Body::Node(hand) = &mut file.blocks[2].body else {
        panic!("a node")
    };
    hand.children = vec![0];
    assert_eq!(said(&file), "block 0 is in the tree twice");
}

#[test]
fn a_text_and_a_block_that_are_not_known_have_an_answer() {
    let mut file = figure().to_file().unwrap();
    let Body::Node(root) = &mut file.blocks[0].body else {
        panic!("a node")
    };
    root.av.net.name = 77;
    assert_eq!(said(&file), "block 0 names a text that is not there");

    // A skin of a kind that is not known takes its shape along, and nothing else.
    let mut file = figure().to_file().unwrap();
    let types = &mut file.header.block_types;
    let known = types.iter_mut().find(|name| name.starts_with(b"BSDism"));
    *known.unwrap() = b"MadeSkin".to_vec();
    let read = Figure::of(&file).unwrap();
    assert_eq!(read.parts, figure().parts[1..]);
    assert_eq!((read.left_out.len(), read.left_out[0].why), (1, Why::Skin));
    assert_eq!(read.left_out[0].kind, "NiTriShape");
}

#[test]
fn the_reader_of_what_stands_still_leaves_a_skin_out_as_before() {
    let model = Model::of(&figure().to_file().unwrap()).unwrap();
    assert_eq!(model.parts.len(), 1);
    assert_eq!(model.parts[0].transform.translation, [1.0, 6.0, 10.0]);
    let why: Vec<_> = model.left_out.iter().map(|one| one.why).collect();
    assert_eq!(why, [Why::Hidden, Why::Skin]);
}

#[test]
fn a_figure_that_does_not_fit_a_file_is_refused() {
    let change = |change: fn(&mut Figure)| {
        let mut made = figure();
        change(&mut made);
        assert!(made.to_file().is_err());
    };
    change(|made| made.nodes[1].parent = Some(1));
    change(|made| made.parts[0].node = Some(4));
    change(|made| made.parts[0].skin.as_mut().unwrap().bones[0].node = 4);
    change(|made| made.parts[0].skin.as_mut().unwrap().root = Some(4));
    change(|made| {
        let skin = made.parts[0].skin.as_mut().unwrap();
        skin.partitions[0].body_part = None;
    });
    change(|made| {
        let skin = made.parts[0].skin.as_mut().unwrap();
        skin.partitions[0].weights.pop();
    });
    let pieces: [fn(&mut Partition); 4] = [
        |piece| piece.bones[0] = 2,
        |piece| piece.vertices[0] = 4,
        |piece| piece.weight_bones[0] = 2,
        |piece| piece.triangles[0][0] = 3,
    ];
    for piece in pieces {
        let mut made = figure();
        piece(&mut made.parts[0].skin.as_mut().unwrap().partitions[0]);
        assert!(made.to_file().is_err());
    }
    let mut made = figure();
    made.parts[0].skin.as_mut().unwrap().bones[0].weights[0].0 = 4;
    assert!(made.to_file().is_err());
}

#[test]
fn many_shapes_with_one_large_skin_do_not_take_any_amount_of_memory() {
    covers(&[ids::formats::meshes_and_images::NIF_MOTION_HOSTILE_INPUT]);
    let mut made = figure();
    let skin = made.parts[0].skin.as_mut().unwrap();
    skin.bones[0].weights = vec![(0, 1.0); 60_000];
    let mut file = made.to_file().unwrap();
    let shape = (0..file.blocks.len()).rfind(|block| kind(&file, *block) == b"NiTriShape");
    let shape = shape.unwrap();
    // The first shape is the one with the skin.
    let first = (0..shape).find(|block| kind(&file, *block) == b"NiTriShape");
    let copy = file.blocks[first.unwrap()].clone();
    for _ in 0..200 {
        file.roots.push(i32::try_from(file.blocks.len()).unwrap());
        file.blocks.push(copy.clone());
    }
    assert!(said(&file).ends_with("gives the file more than is read"));
}

/// Lists that are much shorter in the file than in memory.
#[test]
fn what_a_partition_leaves_to_the_reader_counts_too() {
    covers(&[ids::formats::meshes_and_images::NIF_MOTION_HOSTILE_INPUT]);
    let mut made = figure();
    made.parts[0].part.positions = vec![[0.0; 3]; 65_535];
    let whole = made.to_file().unwrap();
    let short = |n: u16| n.to_le_bytes();
    let corners = [0, 1, 2].map(short).concat().repeat(21_845);
    // The five numbers, and then the marks of what follows: vertices, weights, triangles and bones of weights.
    let all_vertices = [&[65_535, 0, 0, 0, 0].map(short).concat()[..], &[0; 4]].concat();
    let strip = [3, 0, 0, 1, 0].map(short).concat();
    let strip = [&strip[..], &[0, 0], &short(65_535), &[1], &corners, &[0]].concat();
    for (piece, fits) in [(all_vertices, 400_u32), (strip, 100)] {
        for count in [fits, fits * 3 / 2] {
            let mut file = whole.clone();
            let pieces = piece.repeat(usize::try_from(count).unwrap());
            *bytes(&mut file, b"NiSkinPartition") = [&count.to_le_bytes()[..], &pieces].concat();
            let read = Figure::of(&file);
            assert_eq!(read.is_ok(), count == fits, "{count}: {:?}", read.err());
        }
    }
    let mut file = whole;
    file.header.strings = vec![vec![0xff; MAX_BYTES / 2]; 20];
    assert!(said(&file).ends_with("gives the file more than is read"));
}

#[test]
fn a_damaged_file_never_stops_the_program_and_gives_only_what_is_there() {
    covers(&[ids::formats::meshes_and_images::NIF_MOTION_HOSTILE_INPUT]);
    let mut made = figure();
    made.parts.truncate(1);
    let whole = made.to_file().unwrap().write().unwrap();
    for place in 0..whole.len() {
        for bit in 0..8 {
            let mut damaged = whole.clone();
            damaged[place] ^= 1 << bit;
            let Ok(figure) = Figure::read(&damaged) else {
                continue;
            };
            for (number, node) in figure.nodes.iter().enumerate() {
                assert!(node.parent.is_none_or(|parent| parent < number));
            }
            for part in &figure.parts {
                let skin = part.skin.iter().flat_map(|skin| &skin.bones);
                assert!(skin.clone().all(|bone| bone.node < figure.nodes.len()));
                let vertices = part.part.positions.len();
                let mut weights = skin.flat_map(|bone| &bone.weights);
                assert!(weights.all(|(vertex, _)| usize::from(*vertex) < vertices));
            }
        }
        assert!(matches!(
            Figure::read(&whole[..place]),
            Err(ModelError::File(_))
        ));
    }
}

#[test]
fn a_broken_corner_of_a_skin_goes_with_a_sound_one() {
    // The bones share the last corner, of which the second triangle is.
    let mut whole = figure();
    whole.parts.truncate(1);
    let square = &mut whole.parts[0];
    square.skin.as_mut().unwrap().bones[0]
        .weights
        .push((3, 0.5));
    let mut damaged = whole.clone();
    damaged.parts[0].part.positions[3][1] = f32::NAN;
    let read = Figure::of(&damaged.to_file().unwrap()).unwrap();
    let told: Vec<_> = read.left_out.iter().map(|one| one.why).collect();
    assert_eq!(told, [Why::Broken(1)]);

    let part = &read.parts[0];
    assert_eq!(part.part.triangles, [[0, 1, 2]]);
    assert_eq!(part.part.positions[3], [0.0; 3]);
    let skin = part.skin.as_ref().unwrap();
    // The piece of the other triangle has none now, and its corners keep their places.
    let mut expected = whole.parts[0].skin.clone().unwrap();
    expected.partitions[1].triangles.clear();
    assert_eq!(skin.partitions, expected.partitions);
    let weights = |bone: usize| &skin.bones[bone].weights[..];
    assert_eq!(weights(0), [(0, 1.0), (1, 0.25), (2, 0.5), (3, 1.0)]);
    assert_eq!(weights(1), [(1, 0.75), (2, 0.5)]);
    let influences = skin.influences(4);
    assert_eq!(influences[3], influences[0]);

    // The same when only the pieces have weights.
    for bone in &mut damaged.parts[0].skin.as_mut().unwrap().bones {
        bone.weights.clear();
    }
    let read = Figure::of(&damaged.to_file().unwrap()).unwrap();
    let influences = read.parts[0].skin.as_ref().unwrap().influences(4);
    assert_eq!(influences[3], [(0, 1.0)]);
    assert_eq!(influences[1], [(0, 0.25), (1, 0.75)]);
}
