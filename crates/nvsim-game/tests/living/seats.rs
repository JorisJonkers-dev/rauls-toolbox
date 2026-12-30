// SPDX-License-Identifier: GPL-3.0-only

//! Whoever dies on a chair, on a bench or in a bed.

use std::f32::consts::FRAC_1_SQRT_2;
use std::io;

use nvdata_nif::figure::{Figure, Node};
use nvdata_nif::furniture::{Furniture, Mark};
use nvdata_nif::model::Transform;
use nvdata_nif::motion::{
    Channel, Curve, Key, Motion, Movement, Rotation, Sequence, Target, Track, TransformTrack,
};
use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::commands::change_value;
use nvsim_actors::stores::values::ValueChange;
use nvsim_actors::{ActorCommand, ActorValue};
use nvsim_ai::stores::seats::SEATS;
use nvsim_ai::stores::tasks::TASKS;
use nvsim_physics::PhysicsCommand;
use nvsim_physics::commands::fall;
use nvsim_physics::limp::{Fallen, Hit};
use nvsim_physics::stores::fallen::FALLEN;
use nvsim_testkit::records::healthy;
use nvsim_testkit::village::functions;
use nvsim_testkit::{Plugins, UPRIGHT, limbs};

use crate::made::Drawn;
use crate::made::people::{condition, furniture, idle, person};
use crate::people::to;
use crate::place::models::{STATIC, blocks, seats};
use crate::place::{Played, of};
use crate::street::{FLOOR, HOUSE, comes_inside, plugins_with, stands};

/// The chair on which Ann sits, and for which Ben waits.
const CHAIR: u32 = 0x60;
pub const ANN: u32 = 0x40;
pub const BEN: u32 = 0x41;
/// The bench on which Cid and Dora sit.
const BENCH: u32 = 0x61;
pub const CID: u32 = 0x42;
const DORA: u32 = 0x43;
/// The bed in which Ed lies.
const BED: u32 = 0x62;
pub const ED: u32 = 0x44;

/// How high the seat of the chair is, and the hip of somebody who sits on it: his thighs are a little in it.
const SEAT: f32 = 35.0;
const HIP: f32 = 38.0;
/// The same for the bed.
const MATTRESS: f32 = 20.0;
const LIES: f32 = 25.0;

/// A turn against the clock as seen from the right: what points up points back then, and what points ahead points up.
const BACK: [f32; 4] = [FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0, 0.0];
const AHEAD: [f32; 4] = [FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.0, 0.0];

/// The bones of the made-up person, each hanging from the one that it belongs to.
fn skeleton() -> Vec<u8> {
    let above = |bone: usize| match bone {
        0 => None,
        6 | 9 => Some(3),
        12 | 15 => Some(1),
        _ => Some(bone - 1),
    };
    let node = |(number, (name, at)): (usize, &(&str, [f32; 3]))| {
        let parent = above(number);
        let from = parent.map_or([0.0; 3], |parent| UPRIGHT[parent].1);
        Node {
            name: (*name).to_owned(),
            parent,
            transform: Transform {
                translation: [0, 1, 2].map(|axis| at[axis] - from[axis]),
                ..Transform::default()
            },
            hidden: false,
        }
    };
    let figure = Figure {
        nodes: UPRIGHT.iter().enumerate().map(node).collect(),
        ..Figure::default()
    };
    let file = limbs(&UPRIGHT).to_file_with(&figure).unwrap();
    file.write().unwrap()
}

fn motion(tracks: Vec<(&str, TransformTrack)>) -> Vec<u8> {
    let track = |(node, movement): (&str, _)| Track {
        target: Target {
            node: node.to_owned(),
            ..Target::default()
        },
        movement: Some(Movement::Transform(movement)),
        ..Track::default()
    };
    let sequence = Sequence {
        frequency: 1.0,
        stop: 1.0,
        accumulation_root: "Made Root".to_owned(),
        tracks: tracks.into_iter().map(track).collect(),
        ..Sequence::default()
    };
    let motion = Motion {
        sequences: vec![sequence],
        left_out: Vec::new(),
    };
    motion.to_file().unwrap().write().unwrap()
}

/// A node that stays here, turned so.
fn held(at: Option<[f32; 3]>, turn: [f32; 4]) -> TransformTrack {
    TransformTrack {
        translation: Channel {
            rest: at,
            curve: None,
        },
        rotation: Rotation {
            rest: Some(turn),
            curve: None,
        },
        ..TransformTrack::default()
    }
}

/// The way from a mark, which is before the piece, to its middle.
fn steps_back() -> Vec<u8> {
    let key = |time, value| Key { time, value };
    let way = vec![key(0.0, [0.0; 3]), key(1.0, [0.0, -40.0, 0.0])];
    let moved = TransformTrack {
        translation: Channel {
            rest: None,
            curve: Some(Curve::Linear(way)),
        },
        ..TransformTrack::default()
    };
    motion(vec![("Made Root", moved)])
}

pub fn model(path: &str) -> io::Result<Vec<u8>> {
    let piece = |half: [f32; 2], top: f32, marks: &[f32]| {
        let mark = |x: &f32| Mark {
            node: Transform::default(),
            at: [*x, 40.0, 0.0],
            turn: 0.0,
            number: 1,
        };
        let marks = Furniture {
            marks: marks.iter().map(mark).collect(),
        };
        let [x, y] = half;
        seats(&blocks(&[([-x, -y, 0.0], [x, y, top])], STATIC), &marks)
    };
    let straight = [1.0, 0.0, 0.0, 0.0];
    let bytes = match path {
        "meshes\\made\\people.nif" => skeleton(),
        "meshes\\made\\chair.nif" => piece([20.0, 20.0], SEAT, &[0.0]),
        "meshes\\made\\bench.nif" => piece([70.0, 20.0], SEAT, &[-35.0, 35.0]),
        "meshes\\made\\bed.nif" => piece([30.0, 75.0], MATTRESS, &[0.0]),
        "meshes\\made\\sits.kf" => motion(vec![
            ("Made Hip", held(Some([0.0, 0.0, HIP]), straight)),
            // The rest of a file is in another case of its letters now and then.
            ("made left leg", held(None, BACK)),
            ("Made Right Leg", held(None, BACK)),
            ("Made Left Knee", held(None, AHEAD)),
            ("Made Right Knee", held(None, AHEAD)),
        ]),
        "meshes\\made\\lies.kf" => motion(vec![("Made Hip", held(Some([0.0, 0.0, LIES]), BACK))]),
        "meshes\\made\\comes.kf" => steps_back(),
        _ => return crate::street::model(path),
    };
    Ok(bytes)
}

/// A room with a chair, a bench and a bed, and five people whose places they are. Without the poses nobody knows how they sit.
pub fn plugins(has_poses: bool, more: &[RecordSpec]) -> Plugins {
    let mut floor = Drawn::squares(&["...."; 4], 128.0, [0.0; 3]);
    floor.doors = Vec::new();
    let put = |local, at| {
        let mut put = stands(local, local + 0x100, at, 0.0);
        put.sig = *b"ACHR";
        put
    };
    let held = vec![
        floor.record(0x101, HOUSE),
        stands(0x111, FLOOR, [256.0, 256.0, 0.0], 0.0),
        stands(CHAIR, CHAIR + 0x100, [100.0, 200.0, 0.0], 0.0),
        stands(BENCH, BENCH + 0x100, [380.0, 200.0, 0.0], 0.0),
        stands(BED, BED + 0x100, [256.0, 380.0, 0.0], 0.0),
        put(ANN, [100.0, 300.0, 0.0]),
        put(BEN, [60.0, 420.0, 0.0]),
        put(CID, [340.0, 300.0, 0.0]),
        put(DORA, [420.0, 300.0, 0.0]),
        put(ED, [256.0, 480.0, 0.0]),
    ];
    let piece = |local: u32, marks, path: &[u8]| furniture(local + 0x100, marks).sub(b"MODL", path);
    let somebody = |local: u32, place: u32| {
        let somebody = healthy(person(local + 0x100, &[place + 0x200]), 100);
        somebody.sub(b"MODL", b"made\\people.nif\0")
    };
    let pose = |local, previous, path, conditions: &[(u16, f32)]| {
        let pose = idle(local, None, previous, path);
        let with = |pose: RecordSpec, (function, number): &(u16, f32)| {
            pose.sub(b"CTDA", &condition(*function, *number))
        };
        conditions.iter().fold(pose, with)
    };
    let mut others = vec![
        piece(CHAIR, 1, b"made\\chair.nif\0"),
        piece(BENCH, 3, b"made\\bench.nif\0"),
        piece(BED, 1 << 31 | 1, b"made\\bed.nif\0"),
        to(CHAIR).record(CHAIR + 0x200),
        to(BENCH).record(BENCH + 0x200),
        to(BED).record(BED + 0x200),
        somebody(ANN, CHAIR),
        somebody(BEN, CHAIR),
        somebody(CID, BENCH),
        somebody(DORA, BENCH),
        somebody(ED, BED),
        pose(0x70, None, "made\\comes.kf", &[(159, 2.0)]),
        pose(0x71, Some(0x70), "made\\comes.kf", &[(49, 2.0)]),
    ];
    if has_poses {
        others.extend([
            pose(0x72, Some(0x71), "made\\sits.kf", &[(159, 1.0)]),
            pose(0x73, Some(0x72), "made\\lies.kf", &[(49, 1.0)]),
        ]);
    }
    others.extend_from_slice(more);
    plugins_with(Vec::new(), vec![(HOUSE, None, held)], &others)
}

fn game_with(has_poses: bool) -> Played {
    let mut game = Played::start(&plugins(has_poses, &[]), functions());
    game.game = game.game.with_models(model);
    game
}

/// The room after a player came in, when everybody is on his place.
fn game() -> Played {
    let mut game = game_with(true);
    game.lab(comes_inside(0, HOUSE, [30.0, 30.0, 0.0]));
    game.ticks(3);
    game
}

/// On which mark of what somebody is.
pub fn seat(game: &Played, local: u32) -> Option<(FormId, u8)> {
    let seat = game.stores().get(SEATS).get(of(local))?;
    Some((seat.furniture, seat.mark))
}

pub fn dies(game: &mut Played, local: u32) {
    game.lab(ActorCommand::from(change_value::Command {
        person: of(local),
        value: ActorValue::HEALTH.code(),
        what: ValueChange::Damage(1000.0),
        by: None,
    }));
}

fn fallen(game: &Played, local: u32) -> &Fallen {
    game.stores().get(FALLEN).get(of(local)).unwrap()
}

#[test]
fn whoever_dies_on_a_chair_leaves_it_and_somebody_else_sits_down_there() {
    let mut game = game();
    assert_eq!(seat(&game, ANN), Some((of(CHAIR), 0)));
    assert_eq!(seat(&game, BEN), None, "one chair is for one");
    let bench = [CID, DORA].map(|local| seat(&game, local).unwrap());
    assert!(bench.iter().all(|(on, _)| *on == of(BENCH)) && bench[0] != bench[1]);
    assert_eq!(seat(&game, ED), Some((of(BED), 0)));

    for local in [ANN, CID, ED] {
        dies(&mut game, local);
        game.ticks(1);
        assert_ne!(fallen(&game, local).parts.len(), 0);
        assert_eq!(seat(&game, local), None, "{local:x}");
    }
    // Only the place of the dead one at the bench is free.
    assert_eq!(seat(&game, DORA), Some(bench[1]));
    // Ben has given up at first. He tries again after ten seconds, and walks there.
    let waits = (0..1200).find(|_| {
        game.ticks(1);
        seat(&game, BEN).is_some()
    });
    assert!(waits.is_some());
    assert_eq!(seat(&game, BEN), Some((of(CHAIR), 0)));
    assert_eq!(seat(&game, DORA), Some(bench[1]));
}

/// Where the middle of the body of a bone is.
fn part(game: &Played, local: u32, bone: &str) -> [f32; 3] {
    let bones = limbs(&UPRIGHT).bones;
    let number = bones.iter().position(|body| body.bone == bone).unwrap();
    let falls = fallen(game, local);
    [0, 1, 2].map(|axis| falls.origin[axis] + falls.parts[number].at[axis])
}

/// How high the middle of all the weight of somebody is.
fn middle(game: &Played, local: u32) -> f32 {
    let bones = limbs(&UPRIGHT).bones;
    let whole: f32 = bones.iter().map(|body| body.mass).sum();
    let falls = fallen(game, local);
    let parts = bones.iter().zip(&falls.parts);
    let high = parts.map(|(body, part)| body.mass * (falls.origin[2] + part.at[2]));
    high.sum::<f32>() / whole
}

/// The game after the first tick of the fall of this one.
fn begun(mut game: Played, local: u32) -> Played {
    dies(&mut game, local);
    game.ticks(1);
    game
}

#[test]
fn whoever_dies_on_a_chair_or_in_a_bed_falls_out_of_that_pose() {
    let near = |is: f32, wanted: f32| (is - wanted).abs() < 1.0;
    // The body of the hip has its middle a unit over the bone, and nobody comes far in a tick.
    let sits = begun(game(), ANN);
    let [x, y, z] = part(&sits, ANN, "Made Hip");
    assert!(
        near(x, 100.0) && near(y, 200.0) && near(z, HIP + 1.0),
        "{x} {y} {z}"
    );
    // The chair looks north and the player is in the south: the shins hang before it, and he does not turn round.
    let [_, shin, _] = part(&sits, ANN, "Made Left Knee");
    assert!(near(shin, 229.5), "{shin}");
    // In the bed the head is as high as the hip, and behind it.
    let lies = begun(game(), ED);
    let [hip, head] = ["Made Hip", "Made Head"].map(|bone| part(&lies, ED, bone));
    assert!(near(hip[2], LIES) && near(head[2], LIES), "{hip:?}");
    assert!(near(hip[1] - head[1], 50.5), "{hip:?} {head:?}");

    // Without a pose he is on the mark before the chair and stands.
    let mut game = game_with(false);
    game.lab(comes_inside(0, HOUSE, [30.0, 30.0, 0.0]));
    game.ticks(3);
    assert_eq!(seat(&game, ANN), Some((of(CHAIR), 0)));
    let stands = part(&begun(game, ANN), ANN, "Made Hip");
    assert!(
        near(stands[1], 240.0) && near(stands[2], 67.5),
        "{stands:?}"
    );
}

#[test]
fn his_own_chair_never_pushes_him_and_a_save_while_he_falls_changes_nothing() {
    let mut game = begun(game(), ANN);
    let begins = middle(&game, ANN);
    let mut loaded = None;
    for tick in 2..300 {
        game.ticks(1);
        // The hip alone rises when the shins and the trunk go down on both sides of the seat. All of the weight cannot, but for
        // the little that the joints bring it up when they are put right. A push out of the seat is more than three units.
        let now = middle(&game, ANN);
        assert!(now < begins + 0.5, "tick {tick}: {now} over {begins}");
        if tick == 10 {
            loaded = Some(game.loaded(game_with(true)));
        }
        if let Some(loaded) = loaded.as_mut().filter(|_| tick > 10) {
            loaded.ticks(1);
            assert_eq!(game.digests(), loaded.digests(), "tick {tick}");
        }
    }
    assert!(fallen(&game, ANN).rests);
}

#[test]
fn whoever_lies_limp_and_lives_does_nothing() {
    let mut game = game();
    for body in [DORA, BEN].map(of) {
        let hit = Hit::default();
        game.lab(PhysicsCommand::from(fall::Command { body, hit }));
    }
    assert_eq!(seat(&game, DORA), None);
    // Ben waits for the chair, and somebody who is well tries again after ten seconds.
    let doing = |game: &Played| *game.stores().get(TASKS).get(of(BEN)).unwrap();
    let before = doing(&game);
    game.ticks(700);
    assert_eq!(doing(&game), before);
    assert_eq!([DORA, BEN].map(|local| seat(&game, local)), [None, None]);
    assert!(fallen(&game, DORA).rests);
}
