// SPDX-License-Identifier: GPL-3.0-only
//! Furniture that is made here.

use super::*;
use crate::model::ModelError;

const HALF_A_TURN: [[f32; 3]; 3] = [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]];

fn mark(at: [f32; 3], turn: f32, number: u8) -> Mark {
    Mark {
        node: Transform::default(),
        at,
        turn,
        number,
    }
}

/// A bench with a place at each end.
fn bench() -> Furniture {
    let marks = vec![
        mark([-20.0, 50.0, 0.0], 3.12, 14),
        mark([60.0, 0.5, -4.0], 4.712, 12),
    ];
    Furniture { marks }
}

/// The file of the bench, after its blocks were changed: the first is the node, the second has the marks.
fn changed(change: impl FnOnce(&mut NiNode, &mut Vec<u8>)) -> Result<Furniture> {
    let mut file = bench().to_file().unwrap();
    let [first, second] = &mut file.blocks[..] else {
        panic!("{} blocks", file.blocks.len());
    };
    let (Body::Node(node), Body::Opaque(marks)) = (&mut first.body, &mut second.body) else {
        panic!("other blocks");
    };
    change(node, marks);
    Furniture::of(&file)
}

fn why(read: Result<Furniture>) -> &'static str {
    match read {
        Err(ModelError::Block { block: 1, what }) => what,
        other => panic!("{other:?}"),
    }
}

#[test]
fn c1_c2_the_marks_of_a_model_come_in_the_order_of_the_file() {
    let bytes = bench().to_file().unwrap().write().unwrap();
    assert_eq!(Furniture::read(&bytes).unwrap(), bench());
    // By hand: no name, one mark, and its fields one after the other.
    let read = changed(|_, marks| {
        marks.truncate(4);
        marks.extend(1_u32.to_le_bytes());
        marks.extend([1.0_f32, 2.0, 3.0].map(f32::to_le_bytes).concat());
        marks.extend(1571_u16.to_le_bytes());
        marks.extend([6, 6]);
    });
    assert_eq!(read.unwrap().marks, [mark([1.0, 2.0, 3.0], 1.571, 6)]);
}

#[test]
fn c2_a_mark_says_how_its_node_stands_in_the_model() {
    let place = Transform {
        rotation: HALF_A_TURN,
        scale: 2.0,
        translation: [0.0, 0.0, 8.0],
    };
    let mut made = bench();
    for mark in &mut made.marks {
        mark.node = place;
    }
    let read = Furniture::of(&made.to_file().unwrap()).unwrap();
    assert_eq!(read, made);
    let first = read.marks[0];
    assert_eq!(first.node.point(first.at), [40.0, -100.0, 8.0]);
    made.marks[1].node = Transform::default();
    assert!(made.to_file().is_err(), "a file has one node for them");
}

#[test]
fn a_model_without_marks_has_none() {
    let read = changed(|node, _| node.av.net.extra_data.clear());
    assert_eq!(read, Ok(Furniture::default()));
}

#[test]
fn damaged_marks_are_refused_and_nothing_else() {
    let short = changed(|_, marks| marks.truncate(20));
    assert_eq!(why(short), "does not have the fields of its type");
    let long = changed(|_, marks| marks.push(0));
    assert_eq!(why(long), "has more bytes than the fields of its type");
    // As many as a number can say, of which none is there.
    let many = changed(|_, marks| marks[4..8].fill(0xff));
    assert_eq!(why(many), "does not have the fields of its type");
    let nowhere = changed(|_, marks| marks[8..12].copy_from_slice(&f32::NAN.to_le_bytes()));
    assert_eq!(why(nowhere), "has a mark at a place that is no number");
    let gone = changed(|node, _| node.av.net.extra_data = vec![7]);
    assert!(gone.is_err());
}

#[test]
fn an_angle_that_a_file_cannot_hold_is_refused() {
    for turn in [-0.1, 66.0, f32::NAN] {
        let marks = vec![mark([0.0; 3], turn, 1)];
        assert!(Furniture { marks }.to_file().is_err(), "{turn}");
    }
}
