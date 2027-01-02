// SPDX-License-Identifier: GPL-3.0-only

//! How the picture goes from an animation into a fall. The person is the made-up one of `nvsim-testkit`.

use bevy::app::App;
use bevy::math::Vec3;
use bevy::transform::TransformPlugin;
use nvdata_nif::figure::{Figure, Node};
use nvdata_nif::model::Transform as FileTransform;
use nvdata_nif::motion::{Motion, Sequence};
use nvdata_testkit::TempDir;
use nvdata_testkit::modfolder::ModFolder;
use nvengine_assets::{Animation, AssetSource, GameFiles, Layers, Loads, Place, Skeleton};
use nvsim_core::ProjectionDelta;
use nvsim_game::{Act, Seat, SeatRow};
use nvsim_physics::limp::{Begins, Fallen, Stands, fall_on};
use nvsim_physics::{Rules, seconds_per_tick};
use nvsim_testkit::{UPRIGHT, id, limbs};

use super::*;
use crate::Does;
use crate::pose::{FilesOfPeople, MoveFiles, PersonFiles, made};
use crate::tests::{
    BEN, METRE, app, come, delta, entity, frame, frame_with_fallen, frame_with_more_fallen,
    frame_with_rows, load, person,
};

const SKELETON: &str = "meshes/made/upright.nif";
const STANDS: &str = "meshes/made/waves.kf";
/// How somebody sits: with the hand out as well, and the hip lower and further back.
const SITS: &str = "meshes/made/sits.kf";
const HAND: &str = "Made Left Hand";
const HIP: &str = "Made Hip";
/// A finger, on which there is no body.
const FINGER: &str = "Made Finger";

/// Somebody whose hand is a third of a metre further out than in the file of the skeleton, and one finger more.
fn app_with_a_person(dir: &TempDir) -> App {
    let node = |name: &str, parent, at: [f32; 3]| Node {
        name: name.to_owned(),
        parent,
        transform: FileTransform {
            translation: at,
            ..FileTransform::default()
        },
        hidden: false,
    };
    // All bones hang from the root, so that the animation of one moves no other.
    let bones = UPRIGHT.into_iter().enumerate();
    let mut nodes: Vec<_> = bones
        .map(|(number, (name, at))| node(name, (number > 0).then_some(0), at))
        .collect();
    let hand = UPRIGHT.iter().position(|(name, _)| *name == HAND).unwrap();
    nodes.push(node(FINGER, Some(hand), [0.0, 0.0, -7.0]));
    // A bone comes before what hangs from it, and all of that before the next one beside it.
    let finger = nodes.pop().unwrap();
    nodes.insert(hand + 1, finger);
    let figure = Figure {
        nodes,
        ..Figure::default()
    };
    let bones = limbs(&UPRIGHT).to_file_with(&figure).unwrap();
    let at = UPRIGHT[hand].1.map(|along| along / METRE);
    let out = [at[0] - 0.3, at[1], at[2]];
    let waves: Sequence =
        made::sequence(1.0, vec![made::way(HAND, 1.0, &[(0.0, out), (1.0, out)])]);
    let waves = Motion {
        sequences: vec![waves],
        left_out: Vec::new(),
    };
    let back = [0.0, -0.4, 0.5];
    let hand = made::way(HAND, 1.0, &[(0.0, out), (1.0, out)]);
    let hip = made::way(HIP, 1.0, &[(0.0, back), (1.0, back)]);
    let sits = Motion {
        sequences: vec![made::sequence(1.0, vec![hand, hip])],
        left_out: Vec::new(),
    };
    let folder = ModFolder::new(dir.path().join("Made Mod"))
        .file(SKELETON, &bones.write().unwrap())
        .file(STANDS, &waves.to_file().unwrap().write().unwrap())
        .file(SITS, &sits.to_file().unwrap().write().unwrap());
    let source = AssetSource::mount(&Layers {
        folders: vec![("Made Mod".to_owned(), folder.write())],
        ..Layers::default()
    });
    let files = PersonFiles {
        moves: Arc::new(MoveFiles {
            skeleton: SKELETON.to_owned(),
            animations: [(Does::Stands, STANDS.to_owned())].into(),
            ..MoveFiles::default()
        }),
        ..PersonFiles::default()
    };
    let mut app = app();
    app.add_plugins(TransformPlugin)
        .insert_resource(GameFiles(Arc::new(source)))
        .insert_resource(FilesOfPeople {
            others: Some(Arc::new(files)),
            ..FilesOfPeople::default()
        });
    frame(&mut app, vec![come(vec![person(BEN, AT, AROUND)])], 0.0);
    wait(&mut app);
    app
}

/// Shows frames until every file is there that was asked for.
fn wait(app: &mut App) {
    let pending = |app: &App| {
        let skeletons = app.world().resource::<Loads<Skeleton>>().pending();
        skeletons + app.world().resource::<Loads<Animation>>().pending()
    };
    while pending(app) > 0 {
        std::thread::yield_now();
        frame(app, Vec::new(), 0.0);
    }
    frame(app, Vec::new(), 0.0);
}

const AT: [f32; 3] = [1000.0, 2000.0, 70.0];
/// To the east.
const AROUND: u16 = 16_384;

/// The place of a bone in the world.
fn bone(app: &mut App, name: &str) -> Place {
    let entity = entity(app, BEN).unwrap();
    let posed = app.world().get::<Posed>(entity).unwrap();
    let feet = app.world().get::<Transform>(entity).unwrap();
    let skeleton = posed.rig.skeleton();
    let number = usize::from(skeleton.find(name).unwrap().bone);
    figure_of(feet, posed.files.size).after(&skeleton.places(&posed.pose)[number])
}

fn row(fallen: &Fallen) -> FallenRow {
    FallenRow {
        origin: fallen.origin,
        parts: fallen.parts.as_slice().into(),
        rests: fallen.rests,
    }
}

fn tick(fallen: &Fallen, is_new: bool) -> ProjectionDelta<FallenRow> {
    let rows = vec![(id(0, BEN), row(fallen))];
    if is_new {
        delta(rows, Vec::new())
    } else {
        delta(Vec::new(), rows)
    }
}

/// Somebody who begins to fall where the person stands.
fn begun() -> (Limbs, Fallen) {
    let limbs = Limbs::of(&limbs(&UPRIGHT), 1.0).unwrap();
    let mut fallen = Fallen {
        begins: Some(Begins::default()),
        ..Fallen::default()
    };
    fallen.begin(&limbs, &Stands::turned(AT, std::f32::consts::FRAC_PI_2));
    (limbs, fallen)
}

#[test]
fn a_fall_begins_with_the_last_pose_of_the_animation_and_ends_with_the_body() {
    let dir = TempDir::new("limp");
    let mut app = app_with_a_person(&dir);
    let names = [HAND, FINGER, "Made Head", "Made Right Foot"];
    let before = names.map(|name| bone(&mut app, name));
    // It is the animation that holds the hand out, to the north of somebody who looks east.
    assert!((before[0].translation.z - (-2000.0 - 14.375 - 21.0) / METRE).abs() < 1e-3);

    let (limbs, mut fallen) = begun();
    frame_with_fallen(&mut app, tick(&fallen, true), 0.0);
    let first = names.map(|name| bone(&mut app, name));
    for ((name, before), first) in names.iter().zip(&before).zip(&first) {
        let way = before.translation.distance(first.translation);
        assert!(way < 1e-3, "{name} jumps by {way}");
        assert!(
            before.rotation.angle_between(first.rotation) < 1e-2,
            "{name}"
        );
    }

    // The body is in the air, so all of it falls. No frame of it jumps, and at the end the bones are where the parts are.
    let mut last = first;
    for number in 0..30 {
        fall_on(
            &mut fallen,
            &limbs,
            &Rules::default(),
            seconds_per_tick(),
            &[],
        );
        for fraction in [0.0, 0.5] {
            if fraction > 0.0 {
                frame(&mut app, Vec::new(), fraction);
            } else {
                frame_with_fallen(&mut app, tick(&fallen, false), fraction);
            }
            let now = names.map(|name| bone(&mut app, name));
            for ((name, last), now) in names.iter().zip(&last).zip(&now) {
                let way = last.translation.distance(now.translation);
                assert!(
                    way < 0.1,
                    "{name} goes {way} in the frame after tick {number}"
                );
            }
            last = now;
        }
    }
    let entity = entity(&mut app, BEN).unwrap();
    let posed = app.world().get::<Posed>(entity).unwrap();
    let limp = Limp::new(posed, 1.0, &row(&fallen)).unwrap();
    frame(&mut app, Vec::new(), 1.0);
    let places = limp.places(&row(&fallen), &row(&fallen), 1.0, 0.0);
    for (part, place) in limbs.parts().iter().zip(places) {
        let shown = bone(&mut app, &part.bone);
        let way = shown.translation.distance(place.translation);
        assert!(way < 1e-3, "{} is {way} from its part", part.bone);
        assert!(shown.rotation.angle_between(place.rotation) < 1e-2);
    }
    // The finger goes with its hand.
    let [hand, finger] = [HAND, FINGER].map(|name| bone(&mut app, name).translation);
    assert!((hand.distance(finger) - 0.1).abs() < 1e-3);
}

#[test]
fn who_lay_there_before_is_seen_lying_at_once_and_who_is_taken_out_stands_again() {
    let dir = TempDir::new("limp-load");
    let mut app = app_with_a_person(&dir);
    let stands = bone(&mut app, "Made Head").translation;
    let (_, mut fallen) = begun();
    for part in &mut fallen.parts {
        part.at[2] -= 70.0;
    }
    let all = ProjectionDelta {
        full: true,
        ..tick(&fallen, true)
    };
    frame_with_fallen(&mut app, all, 0.0);
    let lies = bone(&mut app, "Made Head").translation;
    assert!(lies.distance(stands - Vec3::Y) < 1e-3, "{lies}");

    // Another game, in which nobody has fallen.
    frame(&mut app, vec![load(vec![person(BEN, AT, AROUND)])], 0.0);
    let gone = ProjectionDelta {
        full: true,
        ..delta(Vec::new(), Vec::new())
    };
    frame_with_fallen(&mut app, gone, 0.0);
    frame(&mut app, Vec::new(), 0.0);
    let again = bone(&mut app, "Made Head").translation;
    assert!(again.distance(stands) < 1e-3, "{again}");
}

/// What the next frame hears of who sits.
#[derive(Resource, Default)]
// state: presentation
struct NextSeats(Option<ProjectionDelta<SeatRow>>);

fn hand_in_seats(mut next: ResMut<'_, NextSeats>, mut seats: ResMut<'_, Deltas<SeatRow>>) {
    seats.ticks.extend(next.0.take());
}

#[test]
fn whoever_falls_off_a_chair_goes_on_from_the_pose_in_which_he_sat() {
    let dir = TempDir::new("limp-seat");
    let mut app = app_with_a_person(&dir);
    app.init_resource::<NextSeats>().add_systems(
        Update,
        hand_in_seats.after(Stage::Step).before(Stage::Mirror),
    );
    let ben = id(0, BEN);
    let row = SeatRow {
        seat: Seat {
            furniture: id(0, 7),
            mark: 0,
            kind: 14,
            lies: false,
            act: Act::Stays,
            pose: None,
            mark_at: None,
        },
        file: Some(SITS.into()),
    };
    let sits = delta(vec![(ben, row)], Vec::new());
    app.insert_resource(NextSeats(Some(sits)));
    frame(&mut app, Vec::new(), 0.0);
    wait(&mut app);
    let names = [HAND, HIP, "Made Head"];
    let before = names.map(|name| bone(&mut app, name));
    assert!((before[1].translation.y - (70.0 / METRE + 0.5)).abs() < 1e-3);

    // In one tick he begins to fall, loses the seat, and is put under his hip, to the west of where he sat.
    let (_, mut fallen) = begun();
    for part in &mut fallen.parts {
        part.at[0] -= 0.4 * METRE;
        part.at[2] -= 0.4 * METRE;
    }
    let mut leaves = delta(Vec::new(), Vec::new());
    leaves.removed = vec![ben];
    app.insert_resource(NextSeats(Some(leaves)));
    let [x, y, z] = AT;
    let under = person(BEN, [x - 0.4 * METRE, y, z], AROUND);
    // The picture comes in the middle of the tick, when the figure is half of that way to the west already.
    frame_with_rows(&mut app, vec![under], tick(&fallen, true), 0.5);
    let first = names.map(|name| bone(&mut app, name));
    for ((name, before), first) in names.iter().zip(&before).zip(&first) {
        let way = before.translation.distance(first.translation);
        assert!(way < 5e-3, "{name} jumps by {way}");
        let turned = before.rotation.angle_between(first.rotation);
        assert!(turned < 1e-2, "{name} turns by {turned}");
    }
}

#[test]
fn who_comes_lying_with_later_rows_of_a_game_lies_there_at_once() {
    let dir = TempDir::new("limp-later");
    let mut app = app_with_a_person(&dir);
    let stands = bone(&mut app, "Made Head").translation;
    let (_, mut fallen) = begun();
    for part in &mut fallen.parts {
        part.at[2] -= 70.0;
    }
    frame_with_more_fallen(&mut app, tick(&fallen, true));
    let lies = bone(&mut app, "Made Head").translation;
    assert!(lies.distance(stands - Vec3::Y) < 1e-3, "{lies}");
}

#[test]
fn later_rows_of_a_game_are_no_tick_for_somebody_who_falls() {
    let dir = TempDir::new("limp-no-tick");
    let mut app = app_with_a_person(&dir);
    let (_, fallen) = begun();
    frame_with_fallen(&mut app, tick(&fallen, true), 0.0);
    let since = |app: &App| app.world().resource::<FallenBodies>().0[&id(0, BEN)].since;
    assert_eq!(since(&app).to_bits(), 0.0_f32.to_bits());
    let other = delta(vec![(id(0, BEN + 1), row(&fallen))], Vec::new());
    frame_with_more_fallen(&mut app, other);
    assert_eq!(since(&app).to_bits(), 0.0_f32.to_bits());
}
