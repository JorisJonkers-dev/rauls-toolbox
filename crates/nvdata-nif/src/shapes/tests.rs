// SPDX-License-Identifier: GPL-3.0-only
//! Shapes that change that are made here, with made-up names. The numbers that a mover has to give are worked out by
//! hand.

use crate::block::{Body, names};
use crate::io::{put_f32s, put_i32, put_u16, put_u32};
use crate::model::write::{Blocks, av, data, shape_of};
use crate::model::{Model, Why};
use crate::model::{ModelPart, Transform};
use crate::motion::{Channel, Curve, Key, LARGEST, Points, Spline, TangentKey, TbcKey};
use crate::surface::Timing;

use super::*;

/// A key of one number.
fn key(time: f32, value: f32) -> Key<1> {
    Key {
        time,
        value: [value],
    }
}

/// A channel of one number, with its value when it has no curve.
fn channel(curve: Curve<1>) -> Channel<1> {
    Channel {
        rest: Some([1.0]),
        curve: Some(curve),
    }
}

/// A morph with keys.
fn morph(name: &str, curve: Curve<1>, vectors: Vec<[f32; 3]>) -> Morph {
    Morph {
        name: name.to_owned(),
        weight: 0.5,
        keys: Some(channel(curve)),
        vectors,
    }
}

/// A mover of two corners with two morphs whose keys are lines.
fn flag() -> Mover {
    let line = || Curve::Linear(vec![key(0.0, 0.0), key(1.0, 1.0)]);
    Mover {
        block: 0,
        shape: "MadeFlag".to_owned(),
        timing: Timing::default(),
        update_normals: true,
        always: true,
        relative: true,
        morphs: vec![
            morph("wave", line(), vec![[0.0; 3], [1.0, 2.0, 3.0]]),
            Morph {
                name: "bend".to_owned(),
                weight: 0.0,
                keys: Some(Channel {
                    rest: None,
                    curve: Some(Curve::Linear(vec![key(0.0, 1.0), key(2.0, 0.0)])),
                }),
                vectors: vec![[1.0; 3], [0.0; 3]],
            },
        ],
    }
}

/// The same shapes out of a file of their own, with the numbers of the blocks of their shapes: the roots of the
/// file, one for each mover in its order.
fn again(shapes: &Shapes) -> Shapes {
    let file = shapes.to_file().unwrap();
    let mut made = shapes.clone();
    for (mover, root) in made.movers.iter_mut().zip(&file.roots) {
        mover.block = usize::try_from(*root).unwrap();
    }
    let read = Shapes::read(&file.write().unwrap()).unwrap();
    assert_eq!(read, made);
    read
}

/// The number of the first block of this type.
fn first(file: &crate::file::NifFile, kind: &[u8]) -> usize {
    file.blocks
        .iter()
        .position(|block| {
            file.header
                .block_types
                .get(usize::from(block.type_index))
                .is_some_and(|one| one.as_slice() == kind)
        })
        .unwrap_or_else(|| panic!("no {kind:?} block"))
}

/// A sound file with one block of this type changed, and what it gives.
fn changed(shapes: &Shapes, kind: &[u8], change: impl FnOnce(&mut Vec<u8>, usize)) -> Shapes {
    let mut file = shapes.to_file().unwrap();
    let at = first(&file, kind);
    let Body::Opaque(bytes) = &mut file.blocks[at].body else {
        panic!("the block holds no bytes");
    };
    change(bytes, at);
    Shapes::read(&file.write().unwrap()).unwrap()
}

/// What was left out, without the names of the types.
fn left_out(shapes: &Shapes) -> Vec<Why> {
    shapes.left_out.iter().map(|one| one.why).collect()
}

#[test]
fn every_kind_of_shape_and_key_is_written_and_read_again_the_same() {
    let tangent = |time| TangentKey {
        time,
        value: [time],
        forward: [1.0],
        backward: [2.0],
    };
    let tbc = |time, value| TbcKey {
        time,
        value: [value],
        tension: 0.1,
        bias: 0.2,
        continuity: 0.3,
    };
    let spline = || Spline {
        start: 0.0,
        stop: 1.0,
        points: Points::Packed {
            offset: 1.0,
            half_range: 2.0,
            points: vec![[100], [2000], [-3000], [4000], [5]],
        },
    };
    let shapes = Shapes {
        movers: vec![
            Mover {
                block: 0,
                shape: "MadeFlag".to_owned(),
                timing: Timing {
                    start: Some(0.0),
                    stop: Some(2.0),
                    ..Timing::default()
                },
                update_normals: true,
                always: true,
                relative: true,
                morphs: vec![
                    morph(
                        "wave",
                        Curve::Linear(vec![key(0.0, 0.0), key(1.0, 1.0)]),
                        vec![[2.0; 3]],
                    ),
                    morph(
                        "held",
                        Curve::Step(vec![key(0.0, 0.0), key(1.0, 1.0)]),
                        vec![[-2.0; 3]],
                    ),
                    morph(
                        "bent",
                        Curve::Hermite(vec![tangent(0.0), tangent(1.0)]),
                        vec![[0.0; 3]],
                    ),
                    morph(
                        "moved",
                        Curve::Tbc(vec![tbc(0.0, 0.0), tbc(0.5, 1.0), tbc(1.0, 0.0)]),
                        vec![[0.0; 3]],
                    ),
                    morph("run", Curve::Spline(spline()), vec![[0.0; 3]]),
                    Morph {
                        name: String::new(),
                        weight: 0.25,
                        keys: None,
                        vectors: vec![[1.0, 2.0, 3.0]],
                    },
                ],
            },
            Mover {
                block: 0,
                shape: "MadeCloth".to_owned(),
                timing: Timing {
                    frequency: 2.0,
                    phase: 0.5,
                    ..Timing::default()
                },
                update_normals: false,
                always: false,
                relative: false,
                morphs: vec![Morph {
                    name: "hung".to_owned(),
                    weight: 1.0,
                    keys: Some(Channel {
                        rest: Some([0.0]),
                        curve: None,
                    }),
                    vectors: vec![[4.0, 5.0, 6.0], [0.0; 3]],
                }],
            },
        ],
        left_out: Vec::new(),
    };
    let read = again(&shapes);
    assert_eq!(read.left_out, []);
}

#[test]
fn the_writer_refuses_a_mover_whose_morphs_do_not_fit() {
    let shapes = Shapes {
        movers: vec![Mover {
            block: 0,
            shape: "MadeFlag".to_owned(),
            timing: Timing::default(),
            update_normals: false,
            always: false,
            relative: true,
            morphs: vec![
                Morph {
                    name: "one".to_owned(),
                    weight: 0.0,
                    keys: None,
                    vectors: vec![[0.0; 3]],
                },
                Morph {
                    name: "two".to_owned(),
                    weight: 0.0,
                    keys: None,
                    vectors: vec![[0.0; 3], [1.0; 3]],
                },
            ],
        }],
        left_out: Vec::new(),
    };
    assert!(shapes.to_file().is_err());
}

/// The weights of the two morphs of [`flag`] at five times, worked out by hand (claim C5).
#[test]
fn the_weight_of_each_morph_at_five_times_c5() {
    let mover = flag();
    let hand = [
        (-0.5, [0.0, 1.0]), // before both curves: the first key of each
        (0.0, [0.0, 1.0]),
        (0.25, [0.25, 0.875]),
        (0.5, [0.5, 0.75]),
        (5.0, [1.0, 0.0]), // after both curves: the last key of each
    ];
    for (time, weights) in hand {
        let all: Vec<f32> = mover.weights(time);
        assert_eq!(&all[..], &weights[..], "at {time}");
    }
    // A morph without keys counts as the file says beside its link, at every time (claim C2).
    let still = Mover {
        morphs: vec![Morph {
            name: "held".to_owned(),
            weight: 0.25,
            keys: None,
            vectors: vec![[0.0; 3]],
        }],
        ..flag()
    };
    for time in [-1.0, 0.0, 0.5, 2.0] {
        assert_eq!(still.weights(time), [0.25]);
    }
}

/// The place of two corners of the flag at five times, worked out by hand (claims C5 and C6).
#[test]
fn the_shape_at_five_times_c6() {
    let mover = flag();
    let rest = [[0.0; 3], [10.0, 20.0, 30.0]];
    let hand = [
        (-0.5, vec![[1.0; 3], [10.0, 20.0, 30.0]]),
        (0.0, vec![[1.0; 3], [10.0, 20.0, 30.0]]),
        (0.25, vec![[0.875; 3], [10.25, 20.5, 30.75]]),
        (0.5, vec![[0.75; 3], [10.5, 21.0, 31.5]]),
        (5.0, vec![[0.0; 3], [11.0, 22.0, 33.0]]),
    ];
    for (time, shape) in hand {
        assert_eq!(mover.at(&rest, time), Some(shape), "at {time}");
    }
    // A morph that names another number of corners says nothing about the shape.
    let mut short = flag();
    short.morphs[0].vectors.pop();
    assert_eq!(short.at(&rest, 0.0), None);
    // One whose vectors are places, and not ways, mixes them with the corner that stands still.
    let place = Mover {
        relative: false,
        morphs: vec![Morph {
            name: "hung".to_owned(),
            weight: 0.0,
            keys: Some(channel(Curve::Linear(vec![key(0.0, 0.0), key(1.0, 1.0)]))),
            vectors: vec![[20.0, 10.0, 0.0], [0.0; 3]],
        }],
        ..flag()
    };
    let hand = [
        (0.0, Some(vec![[0.0; 3], [10.0, 20.0, 30.0]])),
        (0.5, Some(vec![[10.0, 5.0, 0.0], [5.0, 10.0, 15.0]])),
        (1.0, Some(vec![[20.0, 10.0, 0.0], [0.0; 3]])),
    ];
    for (time, shape) in hand {
        assert_eq!(place.at(&rest, time), shape, "at {time}");
    }
}

/// A damaged controller, its data or its keys is named, and the file is not refused.
#[test]
fn a_damaged_file_is_named_and_the_rest_is_read() {
    let shapes = Shapes {
        movers: vec![flag()],
        left_out: Vec::new(),
    };
    let read = again(&shapes);
    assert_eq!(read.left_out, []);

    // A byte behind the fields of the controller.
    let extra = |bytes: &mut Vec<u8>, _: usize| bytes.push(1);
    let read = changed(&shapes, b"NiGeomMorpherController", extra);
    assert_eq!(read.movers[0].morphs.len(), 2, "the morphs are read");
    assert!(left_out(&read).contains(&Why::Damaged));

    // More morphs than the data has bytes for.
    let read = changed(&shapes, b"NiMorphData", |bytes, _| {
        bytes[0..4].copy_from_slice(&5_u32.to_le_bytes());
        bytes.truncate(8);
    });
    assert_eq!(read.movers[0].morphs.len(), 0, "nothing is made up");
    assert!(left_out(&read).contains(&Why::Damaged));

    // A number of corners that the file cannot hold: nothing is made of it, and the file is named.
    let read = changed(&shapes, b"NiMorphData", |bytes, _| {
        bytes[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    });
    assert_eq!(read.movers[0].morphs.len(), 0);
    assert!(left_out(&read).contains(&Why::Damaged));

    // A weight that is no number.
    let read = changed(&shapes, b"NiGeomMorpherController", |bytes, _| {
        bytes[41..45].copy_from_slice(&f32::NAN.to_le_bytes());
    });
    assert!(left_out(&read).contains(&Why::Damaged));

    // A corner of a morph that is no number becomes one that counts as none, and is named.
    let read = changed(&shapes, b"NiMorphData", |bytes, _| {
        bytes[25..29].copy_from_slice(&f32::NAN.to_le_bytes());
    });
    assert_eq!(
        read.movers[0].morphs[0].vectors[1],
        [0.0, 2.0, 3.0],
        "the number that is none counts as none"
    );
    assert!(left_out(&read).contains(&Why::Damaged));
    for time in [0.0, 0.5, 1.0] {
        let shape = read.movers[0].at(&[[0.0; 3], [0.0; 3]], time);
        assert!(shape.is_some_and(|shape| {
            shape
                .iter()
                .flatten()
                .all(|number: &f32| number.is_finite())
        }));
    }

    // A name that is not in the string table.
    let read = changed(&shapes, b"NiMorphData", |bytes, _| {
        bytes[9..13].copy_from_slice(&77_i32.to_le_bytes());
    });
    assert_eq!(read.movers[0].morphs[0].name, "");
    assert!(left_out(&read).contains(&Why::Damaged));

    // Keys that name a block of another kind than their place asks for.
    let read = changed(&shapes, b"NiGeomMorpherController", |bytes, _| {
        let data = i32::from_le_bytes(bytes[28..32].try_into().unwrap());
        bytes[37..41].copy_from_slice(&data.to_le_bytes());
    });
    assert_eq!(read.movers[0].morphs.len(), 2);
    assert!(
        read.movers[0].morphs[0].keys.is_none(),
        "the keys are named"
    );
    assert!(
        read.movers[0].morphs[1].keys.is_some(),
        "the other keys are read"
    );
    assert!(left_out(&read).contains(&Why::Unknown));

    // The data of another kind than its place asks for.
    let read = changed(&shapes, b"NiGeomMorpherController", |bytes, at| {
        // The block behind it, which is no block of morphs.
        let other = i32::try_from(at + 1).unwrap();
        bytes[28..32].copy_from_slice(&other.to_le_bytes());
    });
    assert_eq!(read.movers[0].morphs.len(), 0);
    assert!(left_out(&read).contains(&Why::Damaged));
}

/// A tree that comes back to itself refuses the file.
#[test]
fn a_tree_that_comes_back_refuses_the_file() {
    let shapes = Shapes {
        movers: vec![flag()],
        left_out: Vec::new(),
    };
    let mut file = shapes.to_file().unwrap();
    let shape = i32::try_from(first(&file, b"NiTriShape")).unwrap();
    // The same shape twice in the roots: the way comes back to it.
    file.roots = vec![shape, shape];
    assert!(Shapes::read(&file.write().unwrap()).is_err());
}

/// A controller of changing shapes as the file holds it: the fields that every controller has, and then its own.
fn raw_controller(out: &mut Blocks, next: i32, morphs: i32) -> i32 {
    let mut controller = Vec::new();
    put_i32(&mut controller, next);
    put_u16(&mut controller, Timing::default().flags);
    put_f32s(&mut controller, &[1.0, 0.0, f32::MAX, f32::MAX]);
    put_i32(&mut controller, -1); // the shape, which the reader of the chain gives
    put_u16(&mut controller, 0);
    put_i32(&mut controller, morphs);
    controller.push(0);
    put_u32(&mut controller, 1);
    put_i32(&mut controller, -1); // no keys: the weight beside the link
    put_f32s(&mut controller, &[0.5]);
    out.add(b"NiGeomMorpherController", Body::Opaque(controller))
        .unwrap()
}

/// One block of morphs that every controller can name: one morph of as many corners, with a name or without one.
fn raw_morphs(out: &mut Blocks, corners: usize, name: i32) -> i32 {
    let mut bytes = Vec::new();
    put_u32(&mut bytes, 1);
    put_u32(&mut bytes, u32::try_from(corners).unwrap());
    bytes.push(1);
    put_i32(&mut bytes, name);
    for _ in 0..corners {
        put_f32s(&mut bytes, &[1.0, 2.0, 3.0]);
    }
    out.add(b"NiMorphData", Body::Opaque(bytes)).unwrap()
}

/// One shape with a name of 16 MiB and a chain of 64 controllers: a file of little more than the name, which the
/// reader copies for each of the controllers, a gigabyte of it. Every copy is paid for before it is made, so the
/// reader keeps the first few movers and names the rest as damaged, and the gigabyte is never taken.
#[test]
fn every_copy_of_a_name_is_paid_for_before_it_is_made() {
    let mut out = Blocks::default();
    let name = out.text(&"a".repeat(1 << 24)).unwrap();
    let morphs = raw_morphs(&mut out, 0, -1);
    let mut roots = Vec::new();
    {
        let mut next = -1;
        for _ in 0..64 {
            next = raw_controller(&mut out, next, morphs);
        }
        let part = ModelPart::default();
        let mut shape = shape_of(
            av(name, false, &Transform::default()),
            out.add(
                names::TRI_SHAPE_DATA,
                Body::TriShapeData(data(&part).unwrap()),
            )
            .unwrap(),
            -1,
        );
        shape.av.net.controller = next;
        roots.push(out.add(names::TRI_SHAPE, Body::TriShape(shape)).unwrap());
    }
    let read = Shapes::read(&out.file(roots).write().unwrap()).unwrap();
    assert!(
        read.movers.len() < 64,
        "the name is paid for every copy: {}",
        read.movers.len()
    );
    assert!(left_out(&read).contains(&Why::Damaged));
}

/// A mover names the number of the block of its shape, also when a hidden shape comes before the one that moves:
/// the reader of models leaves the hidden one out, so the order of the parts is not the order of the shapes, and
/// only the number pairs them.
#[test]
fn a_mover_names_the_block_of_its_shape_even_when_one_before_it_is_hidden() {
    let mut out = Blocks::default();
    let wave = out.text("wave").unwrap();
    let morphs = raw_morphs(&mut out, 3, wave);
    let mut roots = Vec::new();
    let mut blocks = Vec::new();
    for hidden in [true, false] {
        let controller = raw_controller(&mut out, -1, morphs);
        let part = ModelPart {
            positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            triangles: vec![[0, 1, 2]],
            ..ModelPart::default()
        };
        let mut shape = shape_of(
            av(out.text("MadeFlag").unwrap(), hidden, &Transform::default()),
            out.add(
                names::TRI_SHAPE_DATA,
                Body::TriShapeData(data(&part).unwrap()),
            )
            .unwrap(),
            -1,
        );
        shape.av.net.controller = controller;
        let block = out.add(names::TRI_SHAPE, Body::TriShape(shape)).unwrap();
        blocks.push(usize::try_from(block).unwrap());
        roots.push(block);
    }
    let file = out.file(roots);
    let shapes = Shapes::read(&file.write().unwrap()).unwrap();
    let model = Model::of(&file).unwrap();
    assert_eq!(model.parts.len(), 1, "the hidden shape is left out");
    assert_eq!(shapes.movers.len(), 2, "both movers are read");
    let [hidden, shown] = &shapes.movers[..] else {
        panic!("two movers");
    };
    assert_eq!(hidden.block, blocks[0], "the mover of the hidden shape");
    assert_eq!(shown.block, blocks[1], "the mover of the one that moves");
    // The only part is that of the shown shape: pairing by order would give it the mover of the hidden one.
    assert_ne!(hidden.block, shown.block);
    assert_eq!(
        model.parts[0].positions.len(),
        shown.morphs[0].vectors.len(),
        "the part pairs with the mover of its own block"
    );
}

/// The largest numbers that a file may hold, with the keys of tension and continuity that give a weight far beyond
/// them: every number of the place is held within `LARGEST`, and none is a number that is none.
#[test]
fn the_place_is_held_within_the_largest_number_of_the_crate() {
    let keys = |time, value| TbcKey {
        time,
        value: [value],
        tension: 0.0,
        bias: 0.0,
        continuity: LARGEST,
    };
    let mover = Mover {
        block: 0,
        shape: "MadeFlag".to_owned(),
        relative: true,
        morphs: vec![Morph {
            name: "wave".to_owned(),
            weight: 0.0,
            keys: Some(Channel {
                rest: None,
                curve: Some(Curve::Tbc(vec![keys(0.0, 0.0), keys(1.0, 1.0)])),
            }),
            vectors: vec![[f32::MAX; 3]],
        }],
        ..Mover::default()
    };
    for time in [-1.0, 0.0, 0.25, 0.5, 0.9, 1.0, 5.0] {
        let shape = mover.at(&[[LARGEST; 3]], time).expect("the morph fits");
        assert!(
            shape
                .iter()
                .flatten()
                .all(|number: &f32| number.is_finite() && number.abs() <= LARGEST),
            "at {time}"
        );
    }
}
