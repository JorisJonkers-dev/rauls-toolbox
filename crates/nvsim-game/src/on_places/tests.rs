// SPDX-License-Identifier: GPL-3.0-only

//! A room with a chair and somebody whose place it is. The files are made here.

use std::f32::consts::{FRAC_PI_2, PI};
use std::io;

use nvdata_nif::furniture::Mark as Made;
use nvdata_nif::model::Transform;
use nvdata_nif::motion::{Channel, Curve, Key, Rotation, Target, Track, TransformTrack};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_actors::commands::join;
use nvsim_actors::rows::person::PersonRow;
use nvsim_actors::{ActorCommand, CharacterId};
use nvsim_ai::stores::tasks::TASKS;
use nvsim_ai::{Act, Seat, SeatRow};
use nvsim_core::{PeerId, Precision, Tick};
use nvsim_testkit::looks::{GarmentSpec, garment};
use nvsim_testkit::records::healthy;
use nvsim_testkit::{CellSpec, Plugins, id, inner_cells};
use nvsim_world::commands::enable;
use nvsim_world::{Space, WorldCommand};

use super::*;
use crate::Simulation;
use crate::testing::{lab, room, simulation};

const ROOM: u32 = 0x80;
/// The chair in the room and its record.
const CHAIR: u32 = 0x10;
const SEAT: u32 = 7;
/// Who sits on it, her record and her race.
const ANN: u32 = 0x11;
const PERSON: u32 = 8;
const RACE: u32 = 9;
const TASK: u32 = 0x20;
const VISITOR: u32 = 0x21;
/// A list with the record of the chair.
const LIST: u32 = 0x22;
/// What she wears.
const SHIRT: u32 = 0x23;
/// The records of the poses.
const RESTS: u32 = 0x31;

const CHAIR_FILE: &str = "meshes\\made\\chair.nif";
const RESTS_FILE: &str = "meshes\\made\\rests.kf";
const COMES_FILE: &str = "meshes\\made\\comes.kf";

/// Four numbers for a turn about the upright, against the clock as seen from above.
fn upright(radians: f32) -> [f32; 4] {
    [(radians / 2.0).cos(), 0.0, 0.0, (radians / 2.0).sin()]
}

/// First the one, then the other.
fn after(one: [f32; 4], other: [f32; 4]) -> [f32; 4] {
    let part = |of: usize, by: usize| one[of] * other[by];
    [
        part(0, 0) - part(1, 1) - part(2, 2) - part(3, 3),
        part(0, 1) + part(1, 0) + part(2, 3) - part(3, 2),
        part(0, 2) - part(1, 3) + part(2, 0) + part(3, 1),
        part(0, 3) + part(1, 2) - part(2, 1) + part(3, 0),
    ]
}

/// An animation of a second that brings its root from here to there, and has the node below it turned so.
fn motion(root: Option<[[f32; 3]; 2]>, turn: [f32; 4]) -> Motion {
    let track = |node: &str, movement| Track {
        target: Target {
            node: node.to_owned(),
            ..Target::default()
        },
        movement: Some(Movement::Transform(movement)),
        ..Track::default()
    };
    let turned = TransformTrack {
        rotation: Rotation {
            rest: Some(turn),
            curve: None,
        },
        ..TransformTrack::default()
    };
    let moved = root.map(|[from, to]| TransformTrack {
        translation: Channel {
            rest: None,
            curve: Some(Curve::Linear(vec![
                Key {
                    time: 0.0,
                    value: from,
                },
                Key {
                    time: 1.0,
                    value: to,
                },
            ])),
        },
        ..TransformTrack::default()
    });
    let moved = moved.map(|moved| track("Made Root", moved));
    let sequence = Sequence {
        frequency: 1.0,
        stop: 1.0,
        accumulation_root: "Made Root".to_owned(),
        tracks: moved
            .into_iter()
            .chain([track("made root nonaccum", turned)])
            .collect(),
        ..Sequence::default()
    };
    Motion {
        sequences: vec![sequence],
        left_out: Vec::new(),
    }
}

/// How somebody leans back on the chair.
const LEANS: [f32; 4] = [0.8, 0.6, 0.0, 0.0];

/// Whoever sits down goes 50 units ahead and 10 to the right, and turns by a quarter against the clock while he does.
fn comes() -> Motion {
    motion(
        Some([[0.0; 3], [10.0, 50.0, 0.0]]),
        after(upright(FRAC_PI_2), LEANS),
    )
}

/// A chair with one place to its south, at which one looks north, and one that nobody can use. Its node is turned by half a
/// turn, so in the file the place is to the north.
fn chair() -> Furniture {
    let node = Transform {
        rotation: [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]],
        ..Transform::default()
    };
    let mark = |at, number| Made {
        node,
        at,
        turn: PI,
        number,
    };
    Furniture {
        marks: vec![mark([0.0, 30.0, 4.0], 14), mark([0.0, -30.0, 4.0], 14)],
    }
}

fn read(path: &str) -> io::Result<Vec<u8>> {
    let file = match path {
        CHAIR_FILE => chair().to_file(),
        RESTS_FILE => motion(None, LEANS).to_file(),
        COMES_FILE => comes().to_file(),
        _ => return Err(io::ErrorKind::NotFound.into()),
    };
    Ok(file.unwrap().write().unwrap())
}

/// Somebody or something that stands in the room, turned by so many radians, in this size.
fn stands(kind: [u8; 4], local: u32, base: u32, at: [f32; 3], turn: f32, size: f32) -> RecordSpec {
    let [x, y, z] = at;
    RecordSpec::new(&kind, local)
        .sub(b"NAME", &base.to_le_bytes())
        .sub(b"XSCL", &size.to_le_bytes())
        .sub(
            b"DATA",
            &[x, y, z, 0.0, 0.0, turn].map(f32::to_le_bytes).concat(),
        )
}

/// A condition that holds when this function gives this number for this parameter.
fn condition(function: u16, parameter: u32, number: f32) -> Vec<u8> {
    let mut bytes = vec![0; 28];
    bytes[4..8].copy_from_slice(&number.to_le_bytes());
    bytes[8..10].copy_from_slice(&function.to_le_bytes());
    bytes[12..16].copy_from_slice(&parameter.to_le_bytes());
    bytes
}

/// An animation that the files have for whoever fulfils all of these.
fn idle(local: u32, previous: u32, path: &str, conditions: &[Vec<u8>]) -> RecordSpec {
    let record = RecordSpec::new(b"IDLE", local)
        .sub(b"MODL", &[path.as_bytes(), b"\0"].concat())
        .sub(b"ANAM", &[0, previous].map(u32::to_le_bytes).concat());
    let with = |record: RecordSpec, condition: &Vec<u8>| record.sub(b"CTDA", condition);
    conditions.iter().fold(record, with)
}

/// The room. The chair is twice as large as its model and turned by a quarter, and the pose has these conditions as
/// well. The task is of this kind, names the chair with this radius, and has these conditions besides.
fn game_inner(kind: u8, radius: u32, more: &[Vec<u8>], task_more: &[Vec<u8>]) -> Simulation {
    let floor = [RecordSpec::new(b"RACE", RACE).sub(b"DATA", &[0; 36])];
    let seat = RecordSpec::new(b"FURN", SEAT)
        .sub(b"MODL", b"made\\chair.nif\0")
        .sub(b"MNAM", &0x4000_0001_u32.to_le_bytes());
    let mut marks = [0; 24];
    // A woman.
    marks[0] = 1;
    let person = healthy(RecordSpec::new(b"NPC_", PERSON).sub(b"ACBS", &marks), 50);
    let person = person
        .sub(b"RNAM", &RACE.to_le_bytes())
        .sub(b"CNTO", &[SHIRT, 1].map(u32::to_le_bytes).concat())
        .sub(b"PKID", &TASK.to_le_bytes());
    let place = [0_u32, CHAIR, radius].map(u32::to_le_bytes).concat();
    let mut task = RecordSpec::new(b"PACK", TASK)
        .sub(b"PKDT", &[0, 0, 0, 0, kind, 0, 0, 0, 0, 0, 0, 0])
        .sub(b"PSDT", &[255, 255, 0, 255, 0, 0, 0, 0])
        .sub(b"PLDT", &place);
    for condition in task_more {
        task = task.sub(b"CTDA", condition);
    }
    let rests = [&[condition(159, 0, 1.0)], more].concat();
    let poses = [
        idle(
            0x30,
            0,
            "made\\gone.kf",
            &[condition(159, 0, 2.0), condition(49, 0, 2.0)],
        ),
        idle(RESTS, 0x30, "made\\rests.kf", &rests),
        idle(0x32, RESTS, "made\\comes.kf", &[condition(159, 0, 2.0)]),
    ];
    let things = vec![
        stands(*b"REFR", CHAIR, SEAT, [500.0, 200.0, 8.0], FRAC_PI_2, 2.0),
        stands(*b"ACHR", ANN, PERSON, [100.0, 100.0, 0.0], 0.0, 1.0),
    ];
    let list = RecordSpec::new(b"FLST", LIST).sub(b"LNAM", &SEAT.to_le_bytes());
    let shirt = garment(
        b"ARMO",
        SHIRT,
        &GarmentSpec {
            covers: 1 << 2,
            ..GarmentSpec::default()
        },
    );
    let objects = floor.into_iter().chain([seat, person, task, list, shirt]);
    let objects = objects.chain(poses);
    let objects = objects.chain([healthy(RecordSpec::new(b"NPC_", VISITOR), 100)]);
    let mut plugin = PluginFile::new();
    for record in objects {
        plugin = plugin.group(GroupSpec::top(&record.sig.clone()).record(record));
    }
    let plugin = plugin.group(inner_cells(vec![CellSpec::new(room(), things)]));
    simulation(&Plugins::from_files(&[("Base.esm", plugin)])).with_models(read)
}

/// The room with a journey to the chair, as the first tests have it.
fn game(more: &[Vec<u8>]) -> Simulation {
    game_inner(6, 0, more, &[])
}

/// The room with a task of this kind at the chair with this radius.
fn game_with(kind: u8, radius: u32, more: &[Vec<u8>]) -> Simulation {
    game_inner(kind, radius, more, &[])
}

/// The same after a player has come into the room.
fn played_inner(kind: u8, radius: u32, more: &[Vec<u8>], task_more: &[Vec<u8>]) -> Simulation {
    let mut game = game_inner(kind, radius, more, task_more);
    comes_near(&mut game);
    game.sim_mut().run(3, |_| {});
    game
}

/// The same after a player has come into the room.
fn played_with(kind: u8, radius: u32, more: &[Vec<u8>]) -> Simulation {
    played_inner(kind, radius, more, &[])
}

/// Where the mark of the chair is while the chair stands where the room puts it.
const MARK_AT: [f32; 3] = [440.0, 200.0, 16.0];

/// The seat that the tests expect on the chair, whose mark was at this place when she took it.
fn on_the_chair(mark_at: [f32; 3]) -> SeatRow {
    let seat = Seat {
        furniture: id(0, CHAIR),
        mark: 0,
        kind: 14,
        lies: false,
        act: Act::Stays,
        pose: Some(id(0, RESTS)),
        mark_at: Some(Spot {
            space: Space::Inside(id(0, ROOM)),
            at: mark_at,
        }),
    };
    SeatRow {
        seat,
        file: Some(RESTS_FILE.into()),
    }
}

/// The same after a player has come into the room.
fn played(more: &[Vec<u8>]) -> Simulation {
    let mut game = game(more);
    comes_near(&mut game);
    game.sim_mut().run(3, |_| {});
    game
}

/// A player comes into the room.
fn comes_near(game: &mut Simulation) {
    let command = join::Command {
        player: PeerId(1),
        character: CharacterId(1),
        base: id(0, VISITOR),
        space: Space::Inside(id(0, ROOM)),
        at: [500.0, 600.0, 0.0],
        around: 0,
    };
    lab::send(game, 1, ActorCommand::from(command).into());
}

fn near(is: [f32; 3], wanted: [f32; 3]) {
    let far = |axis: usize| (is[axis] - wanted[axis]).abs();
    assert!((0..3).all(|axis| far(axis) < 0.05), "{is:?} {wanted:?}");
}

fn seats(game: &Simulation) -> Vec<(FormId, SeatRow)> {
    game.sim().world().subscribe::<SeatRow>().1.added
}

fn row(game: &Simulation) -> PersonRow {
    let rows = game.sim().world().subscribe::<PersonRow>().1.added;
    rows.into_iter()
        .find(|(who, _)| *who == id(0, ANN))
        .unwrap()
        .1
}

#[test]
fn somebody_is_on_the_mark_of_a_chair_after_the_way_of_the_animation_and_stays_there() {
    let mut game = played(&[]);
    let seat = Seat {
        furniture: id(0, CHAIR),
        mark: 0,
        kind: 14,
        lies: false,
        act: Act::Stays,
        pose: Some(id(0, RESTS)),
        mark_at: Some(Spot {
            space: Space::Inside(id(0, ROOM)),
            at: MARK_AT,
        }),
    };
    let expected = SeatRow {
        seat,
        file: Some(RESTS_FILE.into()),
    };
    assert_eq!(seats(&game), [(id(0, ANN), expected)]);
    // The place is 60 units to the south of the chair, which is turned to the east: so it is to the west, and one looks to
    // the east there. The way is 50 ahead and 10 to the right, and it is no longer for a larger chair.
    let wanted = [500.0 - 60.0 + 50.0, 200.0 - 10.0, 8.0 + 8.0];
    let there = row(&game);
    near(there.position.xyz(), wanted);
    // She turned back by a quarter while she sat down. The angle of a file is a whole number of thousandths of a radian.
    let off = there.look.around().cast_signed();
    assert!(there.look.up() == 0 && off.abs() < 10, "{off}");
    assert_eq!(game.models().left_out(), []);

    // Nothing holds her there, and she does not fall.
    game.sim_mut().run(90, |_| {});
    assert_eq!(row(&game), there);
    // And so it goes on after a load.
    let save = game.save().unwrap();
    let mut loaded = self::game(&[]);
    loaded.load(save).unwrap();
    assert_eq!(seats(&loaded), seats(&game));
    for _ in 0..70 {
        game.sim_mut().run(1, |_| {});
        loaded.sim_mut().run(1, |_| {});
        let hash = |game: &Simulation| game.sim().world().hash(Precision::Exact);
        assert_eq!(hash(&game), hash(&loaded));
    }
    assert_eq!(row(&loaded), there);
}

#[test]
fn the_conditions_of_a_pose_ask_who_sits_and_on_what() {
    for (function, parameter, number, holds) in [
        (49, 0, 0.0, true),
        (49, 0, 1.0, false),
        (160, 0, 14.0, true),
        (160, 0, 13.0, false),
        (162, CHAIR, 1.0, true),
        (162, ANN, 1.0, false),
        (163, SEAT, 1.0, true),
        (163, PERSON, 1.0, false),
        (163, LIST, 1.0, true),
        (70, 1, 1.0, true),
        (70, 0, 1.0, false),
        (365, 0, 0.0, true),
        (365, 0, 1.0, false),
        (72, PERSON, 1.0, true),
        (72, VISITOR, 1.0, false),
        (182, SHIRT, 1.0, true),
        (182, LIST, 1.0, false),
        (101, 0, 0.0, true),
        (226, 0, 0.0, true),
    ] {
        let game = played(&[condition(function, parameter, number)]);
        let pose = seats(&game)[0].1.seat.pose;
        assert_eq!(
            pose,
            holds.then(|| id(0, RESTS)),
            "{function} {parameter} {number}"
        );
    }
}

#[test]
fn a_percentage_is_a_whole_number_below_a_hundred_and_everybody_has_another() {
    let drawn: Vec<_> = (0..200)
        .map(|local| percent(Tick(7), id(0, local)))
        .collect();
    assert!(
        drawn
            .iter()
            .all(|one| (0.0..100.0).contains(one) && one.fract() == 0.0)
    );
    let low = drawn.iter().filter(|one| **one < 50.0).count();
    assert!((70..130).contains(&low), "{low}");
    assert_eq!(percent(Tick(7), id(0, 1)), drawn[1]);
}

#[test]
fn a_way_is_read_from_the_two_animations_and_only_from_whole_ones() {
    let ends = |motion: &Motion| ends_of(&motion.sequences[0]);
    let way = |comes: &Motion, rests: &Motion| way_of(&ends(comes), &ends(rests));
    let rests = motion(None, LEANS);
    let found = way(&comes(), &rests).unwrap();
    assert_eq!(found.to, [10.0, 50.0]);
    let [east, north] = found.ahead;
    assert!((east + 1.0).abs() < 1e-6 && north.abs() < 1e-6, "{found:?}");
    // One that begins elsewhere goes from there, as that of a stool does.
    let stool = motion(Some([[20.0, -40.0, 0.0], [2.0, 7.0, 0.0]]), LEANS);
    assert_eq!(way(&stool, &rests).unwrap().to, [-18.0, 47.0]);
    // The same four numbers with the other sign are the same turn.
    let other = motion(None, LEANS.map(|part| -part));
    assert_eq!(way(&comes(), &other).unwrap().ahead, found.ahead);
    // Without a turn nobody turns, and without a way nobody goes.
    let mut still = comes();
    still.sequences[0].tracks.truncate(1);
    assert_eq!(way(&still, &rests).unwrap().ahead, [0.0, 1.0]);
    assert_eq!(way(&motion(None, LEANS), &rests), None);
}

#[test]
fn what_is_read_beforehand_leaves_no_file_for_a_tick_and_changes_no_result() {
    let play = |reads: bool| {
        let mut game = self::game(&[]);
        if reads {
            let files = files_of_places(game.sim().world().stores().forms());
            // One of them is gone.
            assert_eq!(files.len(), 4, "{files:?}");
            for file in &files {
                game.models().warm_place(file);
            }
        }
        comes_near(&mut game);
        let digests = (0..60).map(|_| {
            game.sim_mut().run(1, |_| {});
            game.sim().world().hash(Precision::Exact)
        });
        let digests: Vec<_> = digests.collect();
        assert_eq!(seats(&game).len(), 1);
        (digests, game.models().late())
    };
    let ((late, many), (early, few)) = (play(false), play(true));
    assert_eq!(late, early);
    // The chair, and how she comes and rests. What is solid of the chair is read for itself.
    assert_eq!(many - few, 3);
}

#[test]
fn a_file_that_is_missing_or_damaged_is_named_and_gives_nothing() {
    let models = Arc::new(Models::default());
    models.read_with(|path| match path {
        "meshes\\made\\bad.nif" => Ok(b"no model".to_vec()),
        _ => read(path),
    });
    let places = Places::new(Arc::clone(&models));
    assert_eq!(marks_of(&models, "Meshes\\Made\\Chair.nif", true).len(), 2);
    assert_eq!(marks_of(&models, "meshes\\made\\bad.nif", true).len(), 0);
    assert_eq!(places.way("meshes\\made\\gone.kf", RESTS_FILE), None);
    let said: Vec<_> = models.left_out().iter().map(ToString::to_string).collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].starts_with("meshes\\made\\bad.nif: its marks cannot be read"));
    assert!(said[1].starts_with("meshes\\made\\gone.kf: the way of its body cannot"));
}

#[test]
fn the_look_of_a_stand_is_its_share_of_a_whole_turn() {
    // A look counts in 65_536ths of a whole turn: 16_384 is a quarter turn and 32_768 is half
    // one, and the place of the spot is kept as it is.
    let spot = |at| Spot {
        space: Space::World(FormId::MAX),
        at,
    };
    assert_eq!(
        stand(spot([1.0, 2.0, 3.0]), 16_384),
        Stand::turned([1.0, 2.0, 3.0], [0.0, 0.0, FRAC_PI_2])
    );
    assert_eq!(
        stand(spot([1.0, 2.0, 3.0]), 32_768),
        Stand::turned([1.0, 2.0, 3.0], [0.0, 0.0, PI])
    );
    // A look of nothing is no turn at all.
    assert_eq!(
        stand(spot([1.0, 2.0, 3.0]), 0),
        Stand::turned([1.0, 2.0, 3.0], [0.0, 0.0, 0.0])
    );
}

#[test]
fn each_of_the_three_kinds_is_on_the_mark_when_the_cell_loads() {
    // Eat, Sleep and Use Item At go to the piece as a journey does, and the radius makes no area around it for
    // them: claim C32 of `specs/actors/tasks-of-a-person.md`.
    for (kind, radius) in [(3, 0), (4, 0), (8, 0), (4, 200)] {
        let game = played_with(kind, radius, &[]);
        assert_eq!(
            seats(&game),
            [(id(0, ANN), on_the_chair(MARK_AT))],
            "{kind} {radius}"
        );
        // The same place as with a journey: 60 to the west of the chair, and the way 50 ahead and 10 to the right.
        let wanted = [500.0 - 60.0 + 50.0, 200.0 - 10.0, 8.0 + 8.0];
        near(row(&game).position.xyz(), wanted);
    }
}

#[test]
fn each_of_the_three_kinds_is_on_the_mark_after_a_save_and_a_load() {
    for (kind, radius) in [(3, 0), (4, 0), (8, 0), (4, 200)] {
        let mut game = played_with(kind, radius, &[]);
        let save = game.save().unwrap();
        let mut loaded = game_with(kind, radius, &[]);
        loaded.load(save).unwrap();
        assert_eq!(seats(&loaded), seats(&game), "{kind} {radius}");
        for _ in 0..70 {
            game.sim_mut().run(1, |_| {});
            loaded.sim_mut().run(1, |_| {});
            let hash = |game: &Simulation| game.sim().world().hash(Precision::Exact);
            assert_eq!(hash(&game), hash(&loaded), "{kind} {radius}");
        }
        assert_eq!(seats(&loaded), [(id(0, ANN), on_the_chair(MARK_AT))]);
    }
}

#[test]
fn a_piece_that_is_switched_off_is_not_used() {
    let off = |game: &mut Simulation, seq: u64, on: bool| {
        let command = enable::Command {
            reference: id(0, CHAIR),
            on,
        };
        lab::send(game, seq, WorldCommand::from(command).into());
    };
    // Off before the cell loads: she stands where she was put, and the task is not taken.
    let mut game = game_with(4, 0, &[]);
    comes_near(&mut game);
    off(&mut game, 2, false);
    game.sim_mut().run(400, |_| {});
    assert!(seats(&game).is_empty(), "she sits on a piece that is off");
    near(row(&game).position.xyz(), [100.0, 100.0, 0.0]);
    // Off while she sits: at the next look the task is dropped, she gets up, and the mark is free. She stands at the
    // mark itself; in this room, which has no ground under it, she falls from there, so only the first tick counts.
    let mut game = played_with(4, 0, &[]);
    assert_eq!(seats(&game).len(), 1);
    off(&mut game, 2, false);
    let up = (0..400).any(|_| {
        game.sim_mut().run(1, |_| {});
        seats(&game).is_empty()
    });
    assert!(up, "she sits on a piece that is off");
    let doing = game.sim().world().stores().get(TASKS).get(id(0, ANN));
    assert_eq!(
        doing.map(|doing| doing.task),
        Some(None),
        "the task goes on"
    );
    let there = row(&game).position.xyz();
    assert!(
        (there[0] - 440.0).abs() < 0.05
            && (there[1] - 200.0).abs() < 0.05
            && (there[2] - 16.0).abs() < 2.0,
        "{there:?}"
    );
}

#[test]
fn a_piece_that_is_moved_while_she_sits_lets_her_get_up() {
    // She is on the mark, and the chair is moved across the room. At the next look she gets up, and the mark is
    // free. The marks follow the piece, claims C2 to C4 of `specs/nif/furniture.md`; in this room, which has no
    // ground, there is no way to the new place, and she stays where she was.
    let mut game = played_with(4, 0, &[]);
    assert_eq!(seats(&game).len(), 1);
    lab::send(&mut game, 2, lab::moved(id(0, CHAIR), [200.0, 700.0, 8.0]));
    let up = (0..400).any(|_| {
        game.sim_mut().run(1, |_| {});
        seats(&game).is_empty()
    });
    assert!(up, "she sits in the air after the chair was moved");
    let there = row(&game).position.xyz();
    assert!(
        (there[0] - 490.0).abs() < 20.0 && (there[1] - 190.0).abs() < 20.0,
        "{there:?}"
    );
}

#[test]
fn a_piece_that_is_moved_before_the_cell_loads_is_found_there() {
    let mut game = game_with(4, 0, &[]);
    comes_near(&mut game);
    lab::send(&mut game, 2, lab::moved(id(0, CHAIR), [200.0, 700.0, 8.0]));
    game.sim_mut().run(3, |_| {});
    // The mark followed the chair: it was 60 to the west of it, and 8 above its foot, when she took it.
    assert_eq!(
        seats(&game),
        [(id(0, ANN), on_the_chair([140.0, 700.0, 16.0]))]
    );
    let wanted = [200.0 - 60.0 + 50.0, 700.0 - 10.0, 8.0 + 8.0];
    near(row(&game).position.xyz(), wanted);
}

#[test]
fn a_piece_moved_by_a_hundred_units_lets_her_get_up() {
    // Up, down and aside by a hundred units, and aside by three hundred and ninety: more than a nudge, so at the next
    // look she gets up, and the mark is free. A journey to the piece does the same as a sleep at it.
    for (kind, to) in [
        (4, [500.0, 200.0, 108.0]),
        (4, [500.0, 200.0, -92.0]),
        (4, [600.0, 200.0, 8.0]),
        (6, [600.0, 200.0, 8.0]),
        (4, [890.0, 200.0, 8.0]),
    ] {
        let mut game = played_with(kind, 0, &[]);
        assert_eq!(seats(&game).len(), 1, "{kind} {to:?}");
        lab::send(&mut game, 2, lab::moved(id(0, CHAIR), to));
        let up = (0..400).any(|_| {
            game.sim_mut().run(1, |_| {});
            seats(&game).is_empty()
        });
        assert!(
            up,
            "she sits in the air after the chair was moved to {to:?}"
        );
    }
}

#[test]
fn a_piece_nudged_by_a_unit_lets_her_keep_sitting() {
    // Physics can nudge a piece by a unit, and that is no move: she keeps sitting through looks and new choices, and
    // the seat still says where the mark was when she took it, so she never stood up and sat down again.
    let mut game = played_with(4, 0, &[]);
    lab::send(&mut game, 2, lab::moved(id(0, CHAIR), [501.0, 200.0, 8.0]));
    for _ in 0..400 {
        game.sim_mut().run(1, |_| {});
        assert_eq!(seats(&game).len(), 1, "she gets up for a nudge of a unit");
    }
    assert_eq!(seats(&game), [(id(0, ANN), on_the_chair(MARK_AT))]);
}

#[test]
fn a_piece_moved_after_a_save_and_a_load_does_the_same_in_both() {
    // The same move in a game and in one that was saved and loaded before it: both do the same, tick for tick, and
    // their hashes stay equal. A hundred units aside lets her up in both, a nudge of a unit in neither.
    for (to, sits) in [([600.0, 200.0, 8.0], false), ([501.0, 200.0, 8.0], true)] {
        let mut game = played_with(4, 0, &[]);
        let save = game.save().unwrap();
        let mut loaded = game_with(4, 0, &[]);
        loaded.load(save).unwrap();
        lab::send(&mut game, 2, lab::moved(id(0, CHAIR), to));
        lab::send(&mut loaded, 2, lab::moved(id(0, CHAIR), to));
        for _ in 0..400 {
            game.sim_mut().run(1, |_| {});
            loaded.sim_mut().run(1, |_| {});
            let hash = |game: &Simulation| game.sim().world().hash(Precision::Exact);
            assert_eq!(hash(&game), hash(&loaded), "{to:?}");
        }
        assert_eq!(seats(&game).is_empty(), !sits, "{to:?}");
        assert_eq!(seats(&loaded), seats(&game), "{to:?}");
    }
}

#[test]
fn a_task_whose_condition_no_longer_holds_lets_her_get_up() {
    // The task holds only while she does not sit: GetSitting == 0. She sits at once when the cell loads; at the next
    // look the condition no longer holds, so the task is dropped, she gets up, and the mark is free.
    let mut game = played_inner(4, 0, &[], &[condition(159, 0, 0.0)]);
    assert_eq!(seats(&game).len(), 1, "she does not sit at once");
    let up = (0..400).any(|_| {
        game.sim_mut().run(1, |_| {});
        seats(&game).is_empty()
    });
    assert!(up, "she sits on although her condition no longer holds");
    let doing = game.sim().world().stores().get(TASKS).get(id(0, ANN));
    assert_eq!(
        doing.map(|doing| doing.task),
        Some(None),
        "the task goes on"
    );
}
