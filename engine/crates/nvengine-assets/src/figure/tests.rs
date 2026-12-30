// SPDX-License-Identifier: GPL-3.0-only

//! Figures from files to the places of their corners.

use std::f32::consts::FRAC_1_SQRT_2;
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use bevy::app::App;
use bevy::asset::{Assets, Handle};
use bevy::ecs::system::SystemState;
use bevy::math::Vec3;
use bevy::mesh::{Mesh, VertexAttributeValues};
use nvdata_nif::figure::Figure;
use nvdata_nif::motion::{
    Channel, Curve, Key, Motion, Movement, Rotation, Sequence, Target, TbcKey, Track,
    TransformTrack, Turning,
};
use nvdata_testkit::TempDir;
use nvdata_testkit::modfolder::ModFolder;
use nvengine_world::axes::to_bevy;

use super::made::{self, ELBOW, SHOULDER, arm};
use super::*;
use crate::{
    AssetLoader, AssetNote, AssetPlugins, AssetReport, AssetSource, EngineAsset, GameFiles, Layers,
    Loads,
};

/// A quarter turn about Y of the file, after which X points down.
const DOWN: [f32; 4] = [FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2, 0.0];

const SKELETON: &str = "meshes/made/skeleton.nif";
const BODY: &str = "Meshes\\Made\\Body.nif";
const BEND: &str = "meshes/made/bend.kf";

fn track(bone: &str, movement: TransformTrack) -> Track {
    Track {
        target: Target {
            node: bone.to_owned(),
            ..Target::default()
        },
        movement: Some(Movement::Transform(movement)),
        ..Track::default()
    }
}

/// A turn from none to a quarter down within a second.
fn turning() -> TransformTrack {
    let key = |time, value| Key { time, value };
    TransformTrack {
        rotation: Rotation {
            rest: None,
            curve: Some(Turning::Linear(vec![
                key(0.0, [1.0, 0.0, 0.0, 0.0]),
                key(1.0, DOWN),
            ])),
        },
        ..TransformTrack::default()
    }
}

/// A way from one height to another within a second.
fn rising(from: f32, to: f32) -> TransformTrack {
    let key = |time, z| Key {
        time,
        value: [0.0, 0.0, z],
    };
    TransformTrack {
        translation: Channel {
            rest: None,
            curve: Some(Curve::Linear(vec![key(0.0, from), key(1.0, to)])),
        },
        ..TransformTrack::default()
    }
}

fn sequence(tracks: Vec<Track>) -> Sequence {
    Sequence {
        frequency: 1.0,
        stop: 1.0,
        tracks,
        ..Sequence::default()
    }
}

/// The bytes of the file of an animation.
fn kf(tracks: Vec<Track>) -> Vec<u8> {
    let motion = Motion {
        sequences: vec![sequence(tracks)],
        left_out: Vec::new(),
    };
    motion.to_file().unwrap().write().unwrap()
}

/// The arm bends its elbow.
fn bend() -> Vec<u8> {
    kf(vec![track(ELBOW, turning())])
}

/// The bones of the arm alone.
fn bones() -> Vec<u8> {
    made::file(&Figure {
        nodes: made::nodes(),
        ..Figure::default()
    })
}

/// An app with the files of one mod.
fn app(dir: &TempDir, files: &[(&str, &[u8])]) -> App {
    let folder = ModFolder::new(dir.path().join("Made Mod"));
    let add = |folder: ModFolder, file: &(&str, &[u8])| folder.file(file.0, file.1);
    let folder = files.iter().fold(folder, add).write();
    let source = AssetSource::mount(&Layers {
        folders: vec![("Made Mod".to_owned(), folder)],
        ..Layers::default()
    });
    let mut app = App::new();
    app.add_plugins(AssetPlugins)
        .insert_resource(GameFiles(Arc::new(source)));
    app
}

fn load<A: EngineAsset<Kind = ()>>(app: &mut App, path: &str) -> Handle<A> {
    let mut state = SystemState::<AssetLoader<A>>::new(app.world_mut());
    let handle = state.get_mut(app.world_mut()).unwrap().load(path, ());
    while app.world().resource::<Loads<A>>().pending() > 0 {
        app.update();
        thread::yield_now();
    }
    handle
}

fn get<'a, A: EngineAsset>(app: &'a App, handle: &Handle<A>) -> &'a A {
    app.world().resource::<Assets<A>>().get(handle).unwrap()
}

/// A figure from three files.
struct Loaded {
    skeleton: Skeleton,
    fit: Fit,
    animation: Animation,
    moves: Moves,
    mesh: Mesh,
}

/// Loads the three files and puts them together, as whoever draws a figure does.
fn put_together(app: &mut App) -> Loaded {
    let skeleton = load::<Skeleton>(app, SKELETON);
    let model = load::<SkinnedModel>(app, BODY);
    let animation = load::<Animation>(app, BEND);
    let skeleton = get(app, &skeleton).clone();
    let animation = get(app, &animation).clone();
    let mut state = SystemState::<(Matcher, bevy::ecs::system::Res<Assets<SkinnedModel>>)>::new(
        app.world_mut(),
    );
    let (mut matcher, models) = state.get_mut(app.world_mut()).unwrap();
    let model = models.get(&model).unwrap();
    let fit = matcher.fit((SKELETON, &skeleton), (BODY, model), None);
    let moves = matcher.moves((SKELETON, &skeleton), (BEND, &animation));
    let mesh = model.parts[0].mesh.clone();
    let mesh = app.world().resource::<Assets<Mesh>>().get(&mesh).unwrap();
    Loaded {
        skeleton,
        fit,
        animation,
        moves,
        mesh: mesh.clone(),
    }
}

impl Loaded {
    /// Where the corners of the part are in a pose, by the sum that a graphics card makes.
    fn corners(&self, pose: &Pose) -> Vec<Vec3> {
        let places = self.skeleton.places(pose);
        let bones: Vec<_> = self.fit.parts[0].matrices(&places).collect();
        let attribute = |attribute| self.mesh.attribute(attribute);
        let (
            Some(VertexAttributeValues::Float32x3(places)),
            Some(VertexAttributeValues::Uint16x4(numbers)),
            Some(VertexAttributeValues::Float32x4(weights)),
        ) = (
            attribute(Mesh::ATTRIBUTE_POSITION),
            attribute(Mesh::ATTRIBUTE_JOINT_INDEX),
            attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT),
        )
        else {
            panic!("a mesh without bones")
        };
        let corner = |((place, numbers), weights): ((&[f32; 3], &[u16; 4]), &[f32; 4])| {
            let parts = numbers.iter().zip(weights);
            let part = |(bone, weight): (&u16, &f32)| {
                let bone = bones[usize::from(*bone)];
                bone.transform_point3(Vec3::from_array(*place)) * *weight
            };
            parts.map(part).sum()
        };
        let corners = places.iter().zip(numbers).zip(weights);
        corners.map(corner).collect()
    }
}

fn assert_near(places: &[Vec3], expected: &[Vec3]) {
    assert_eq!(places.len(), expected.len());
    for (place, expected) in places.iter().zip(expected) {
        assert!(place.distance(*expected) < 1e-5, "{places:?}");
    }
}

fn notes(app: &App) -> Vec<AssetNote> {
    let report = app.world().resource::<AssetReport>();
    report.notes().cloned().collect()
}

fn refused(app: &App) -> Vec<String> {
    let report = app.world().resource::<AssetReport>();
    report.problems().map(|one| one.path.clone()).collect()
}

/// The arm at rest: the shoulder a metre up, the hand two metres to the right of it, and the third corner
/// a metre above the elbow.
const AT_REST: [Vec3; 3] = [Vec3::Y, Vec3::new(2.0, 1.0, 0.0), Vec3::new(1.0, 2.0, 0.0)];

#[test]
fn a_figure_from_three_files_has_its_corners_where_they_are_by_hand() {
    let dir = TempDir::new("figure-look");
    let (bones, body, bend) = (bones(), made::file(&arm()), bend());
    let mut app = app(&dir, &[(SKELETON, &bones), (BODY, &body), (BEND, &bend)]);
    let arm = put_together(&mut app);
    assert_near(&arm.corners(&arm.skeleton.rest()), &AT_REST);

    // At the end the hand hangs a metre below the elbow. The third corner goes half with the elbow, to a
    // metre beyond it, and half with the shoulder, which leaves it where it is.
    let pose = arm.skeleton.pose(&arm.moves, arm.animation.time(1.0));
    let expected = [Vec3::Y, Vec3::X, Vec3::new(1.5, 1.5, 0.0)];
    assert_near(&arm.corners(&pose), &expected);

    // Half way the turn is an eighth, so the hand is as far below the elbow as beside it.
    let side = FRAC_1_SQRT_2;
    let pose = arm.skeleton.pose(&arm.moves, arm.animation.time(0.5));
    let expected = [
        Vec3::Y,
        Vec3::new(1.0 + side, 1.0 - side, 0.0),
        Vec3::new(1.0 + side / 2.0, 1.5 + side / 2.0, 0.0),
    ];
    assert_near(&arm.corners(&pose), &expected);
    assert_eq!(notes(&app), []);
    assert_eq!(refused(&app), [""; 0]);
}

#[test]
fn a_pose_is_the_one_of_the_reader_in_the_axes_and_the_unit_of_the_engine() {
    let key = |time, value, tension| TbcKey {
        time,
        value,
        tension,
        bias: 0.25,
        continuity: -0.5,
    };
    let shoulder = TransformTrack {
        translation: Channel {
            rest: None,
            curve: Some(Curve::Tbc(vec![
                key(0.0, [0.0, 7.0, 70.0], 0.0),
                key(0.4, [35.0, -7.0, 90.0], 0.5),
                key(1.0, [-14.0, 0.0, 40.0], 0.0),
            ])),
        },
        rotation: Rotation {
            rest: None,
            curve: Some(Turning::Angles([0.4, 1.7, -2.5].map(|angle| {
                let key = |time, angle| Key {
                    time,
                    value: [angle],
                };
                Some(Curve::Linear(vec![key(0.0, 0.0), key(1.0, angle)]))
            }))),
        },
        scale: Channel {
            rest: Some([1.5]),
            curve: None,
        },
    };
    let mut figure = Figure {
        nodes: made::nodes(),
        ..Figure::default()
    };
    // The elbow keeps this turn, because its track has a move alone.
    figure.nodes[2].transform.rotation = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    let tracks = vec![track(SHOULDER, shoulder), track(ELBOW, rising(0.0, 21.0))];
    let motion = sequence(tracks.clone());

    let dir = TempDir::new("figure-reader");
    let (bones, body, file) = (made::file(&figure), made::file(&arm()), kf(tracks));
    let mut app = app(&dir, &[(SKELETON, &bones), (BODY, &body), (BEND, &file)]);
    let arm = put_together(&mut app);
    for time in [-1.0, 0.0, 0.1, 0.4, 0.77, 1.0, 2.0] {
        let expected = figure.places(|_, node| {
            let mut tracks = motion.tracks.iter();
            let track = tracks.find(|track| track.target.node == node.name);
            match track.and_then(|track| track.at(time)) {
                Some(nvdata_nif::motion::Value::Transform(pose)) => pose.over(&node.transform),
                _ => node.transform,
            }
        });
        let places = arm.skeleton.places(&arm.skeleton.pose(&arm.moves, time));
        // A point beside each bone tells its turn and its scale too.
        for point in [[0.0; 3], [70.0, 35.0, 140.0]] {
            let expected: Vec<Vec3> = expected
                .iter()
                .map(|place| to_bevy(place.point(point)))
                .collect();
            let places: Vec<Vec3> = places
                .iter()
                .map(|place| place.point(to_bevy(point)))
                .collect();
            assert_near(&places, &expected);
        }
    }
}

#[test]
fn an_animation_on_another_moves_its_own_bones_only_and_two_go_over_into_each_other() {
    let dir = TempDir::new("figure-two");
    let (bones, body, bend) = (bones(), made::file(&arm()), bend());
    let lift = kf(vec![track(SHOULDER, rising(70.0, 140.0))]);
    let files: [(&str, &[u8]); 4] = [
        (SKELETON, &bones),
        (BODY, &body),
        (BEND, &bend),
        ("meshes/made/lift.kf", &lift),
    ];
    let mut app = app(&dir, &files);
    let arm = put_together(&mut app);
    let lift = load::<Animation>(&mut app, "meshes/made/lift.kf");
    let lift = get(&app, &lift).fit(&arm.skeleton);

    // On the bent arm the shoulder goes up by a metre, and the elbow stays bent.
    let low = arm.skeleton.pose(&arm.moves, 1.0);
    let mut lifted = low.clone();
    lift.play(&mut lifted, 1.0);
    let expected = [
        Vec3::Y * 2.0,
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(1.5, 2.5, 0.0),
    ];
    assert_near(&arm.corners(&lifted), &expected);

    // Half of the way from one pose to the other the arm is half as high.
    let mut half = low;
    half.mix(&lifted, 0.5);
    let expected = expected.map(|corner| corner - Vec3::Y * 0.5);
    assert_near(&arm.corners(&half), &expected);
}

#[test]
fn files_for_other_bones_are_named_with_their_mod_and_stay_as_they_are() {
    let mut other = arm();
    for (node, name) in other.nodes.iter_mut().zip(["", "Made Leg", "Made Knee"]) {
        name.clone_into(&mut node.name);
    }
    let dir = TempDir::new("figure-others");
    let (bones, body) = (bones(), made::file(&other));
    let tail = kf(vec![track("Made Tail", turning())]);
    let mut app = app(&dir, &[(SKELETON, &bones), (BODY, &body), (BEND, &tail)]);
    let arm = put_together(&mut app);
    let pose = arm.skeleton.pose(&arm.moves, 1.0);
    assert_eq!(pose, arm.skeleton.rest());
    assert_near(&arm.corners(&pose), &AT_REST);
    let notes = notes(&app);
    let [animation, model] = &notes[..] else {
        panic!("{notes:?}")
    };
    assert_eq!(animation.path, "meshes/made/bend.kf");
    assert_eq!(model.path, "meshes/made/body.nif");
    assert_eq!(model.from.as_ref().unwrap().mod_name, "Made Mod");
    assert!(
        animation
            .text
            .ends_with(r#"skeleton.nif: not there: "Made Tail""#)
    );
    assert!(
        model
            .text
            .ends_with(r#"not there: "Made Knee", "Made Leg""#)
    );
    assert_eq!(refused(&app), [""; 0]);
}

#[test]
fn files_that_are_missing_or_damaged_cost_what_they_are_and_not_the_figure() {
    let (whole, body, bend) = (bones(), made::file(&arm()), bend());
    // Without its skeleton a body stands in the pose of its file and does not move.
    let dir = TempDir::new("figure-no-skeleton");
    let mut no_bones = app(&dir, &[(BODY, &body), (BEND, &bend)]);
    let arm = put_together(&mut no_bones);
    let pose = arm.skeleton.pose(&arm.moves, 1.0);
    assert!(arm.skeleton.stands_in());
    assert_near(&arm.corners(&pose), &AT_REST);
    assert_eq!(refused(&no_bones), [SKELETON]);
    assert_eq!(notes(&no_bones), []);

    // Without its animation it is at rest, and without its body there is the cube.
    let dir = TempDir::new("figure-damaged");
    let cut = |file: &[u8]| file[..file.len() - 9].to_vec();
    let (body, bend) = (cut(&body), cut(&bend));
    let mut app = app(&dir, &[(SKELETON, &whole), (BODY, &body), (BEND, &bend)]);
    let arm = put_together(&mut app);
    let pose = arm.skeleton.pose(&arm.moves, arm.animation.time(1.0));
    assert_eq!(pose, arm.skeleton.rest());
    assert_eq!(arm.corners(&pose).len(), 24);
    assert!(
        arm.corners(&pose)
            .iter()
            .all(|corner| corner.abs() == Vec3::splat(0.5))
    );
    assert_eq!(
        refused(&app),
        ["meshes/made/bend.kf", "meshes/made/body.nif"]
    );
    assert_eq!(notes(&app), []);
}

/// 40 people of 100 bones, each on the way from one animation to another, with the matrices of five
/// parts of 60 bones.
#[test]
#[ignore = "a measurement: cargo test --release -p nvengine-assets --lib -- --ignored --nocapture people"]
fn the_poses_of_forty_people_fit_into_a_frame() {
    const PEOPLE: u16 = 40;
    const BONES: u16 = 100;
    let name = |bone: u16| format!("Made Bone {bone}");
    let bones = (0..BONES).map(|bone| Bone {
        name: name(bone),
        parent: bone.checked_sub(1),
        rest: Place::default(),
    });
    let skeleton = Skeleton::new(bones.collect()).unwrap();
    // Thirty keys for the turn and the move of every bone.
    let keys = |bone: u16| {
        let key = |at: u16| Key {
            time: f32::from(at) / 29.0,
            value: [1.0, f32::from(at % 7), f32::from(bone % 5), 1.0],
        };
        let turns: Vec<_> = (0..30).map(key).collect();
        let ways = turns.iter().map(|key| Key {
            time: key.time,
            value: [key.value[1], key.value[2], 1.0],
        });
        TransformTrack {
            translation: Channel {
                rest: None,
                curve: Some(Curve::Linear(ways.collect())),
            },
            rotation: Rotation {
                rest: None,
                curve: Some(Turning::Linear(turns)),
            },
            ..TransformTrack::default()
        }
    };
    let animation = Animation {
        tracks: (0..BONES)
            .map(|bone| BoneTrack {
                bone: name(bone),
                track: keys(bone),
            })
            .collect(),
        ..Animation::placeholder(())
    };
    let moves = animation.fit(&skeleton);
    let part = PartFit {
        bones: (0..60).collect(),
        binds: vec![bevy::math::Mat4::IDENTITY; 60],
    };
    let mut sum = Vec3::ZERO;
    let mut times = [0.0; 3];
    for frame in 0..200_u16 {
        for person in 0..PEOPLE {
            let time = f32::from(frame) / 200.0 + f32::from(person) / 400.0;
            let begin = Instant::now();
            let mut pose = skeleton.pose(&moves, time);
            times[0] += begin.elapsed().as_secs_f64();
            pose.mix(&skeleton.pose(&moves, time / 2.0), 0.3);
            times[1] += begin.elapsed().as_secs_f64();
            let places = skeleton.places(&pose);
            for _ in 0..5 {
                sum += part
                    .matrices(&places)
                    .map(|m| m.w_axis.truncate())
                    .sum::<Vec3>();
            }
            times[2] += begin.elapsed().as_secs_f64();
        }
    }
    let [one, two, all] = times.map(|time| time * 1000.0 / 200.0);
    println!("for {PEOPLE} people of {BONES} bones in one frame, on one thread:");
    println!(
        "one animation {one:.2} ms, two mixed {two:.2} ms, with all matrices {all:.2} ms ({sum})"
    );
    // A frame of 60 in a second has 16.7 ms.
    assert!(all < 16.7);
}
