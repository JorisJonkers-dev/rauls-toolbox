// SPDX-License-Identifier: GPL-3.0-only

//! SYNTHETIC. A made-up figure for the tests: a hip a metre above the ground, two feet on it and a head. Everything is made
//! by code, and the numbers here have the axes and the unit of a file, where a metre is 70 and Y is ahead.

use std::sync::Arc;
use std::thread;

use bevy::app::App;
use bevy::asset::{Assets, Handle};
use bevy::ecs::system::SystemState;
use nvdata_nif::figure::{Figure, Node};
use nvdata_nif::model::Transform;
use nvdata_nif::motion::{
    Channel, Curve, Key, Motion, Movement, Repeat, Sequence, Target, Track, TransformTrack, Turning,
};
use nvdata_testkit::TempDir;
use nvdata_testkit::modfolder::ModFolder;
use nvengine_assets::{
    Animation, AssetLoader, AssetPlugins, AssetSource, EngineAsset, GameFiles, Layers, Loads,
    Skeleton,
};

use super::does::Does;
use super::files::MoveFiles;
use super::rig::Rig;

pub const ROOT: &str = "Made Root";
pub const HIP: &str = "Made Hip";
pub const LEFT: &str = "Made Left Foot";
pub const RIGHT: &str = "Made Right Foot";
pub const HEAD: &str = "Made Head";
const SKELETON: &str = "meshes/made/skeleton.nif";
/// A metre in the unit of a file.
const METRE: f32 = 70.0;

fn node(name: &str, parent: Option<usize>, translation: [f32; 3]) -> Node {
    Node {
        name: name.to_owned(),
        parent,
        transform: Transform {
            translation: translation.map(|along| along * METRE),
            ..Transform::default()
        },
        hidden: false,
    }
}

/// The bones of the figure, in metres.
pub fn nodes() -> Vec<Node> {
    vec![
        node(ROOT, None, [0.0; 3]),
        node(HIP, Some(0), [0.0, 0.0, 1.0]),
        node(LEFT, Some(1), [-0.1, 0.0, -1.0]),
        node(RIGHT, Some(1), [0.1, 0.0, -1.0]),
        node(HEAD, Some(1), [0.0, 0.0, 0.6]),
    ]
}

/// The way of a bone: where it is beside the bone above it, in metres, at each of these shares of the animation.
pub fn way(bone: &str, seconds: f32, places: &[(f32, [f32; 3])]) -> Track {
    let keys = places.iter().map(|(share, place)| Key {
        time: share * seconds,
        value: place.map(|along| along * METRE),
    });
    let translation = Channel {
        rest: None,
        curve: Some(Curve::Linear(keys.collect())),
    };
    Track {
        target: Target {
            node: bone.to_owned(),
            ..Target::default()
        },
        movement: Some(Movement::Transform(TransformTrack {
            translation,
            ..TransformTrack::default()
        })),
        ..Track::default()
    }
}

/// An animation that repeats. Its hip is the bone that walks away.
pub fn sequence(seconds: f32, tracks: Vec<Track>) -> Sequence {
    Sequence {
        frequency: 1.0,
        repeat: Repeat::Loop,
        stop: seconds,
        accumulation_root: HIP.to_owned(),
        tracks,
        ..Sequence::default()
    }
}

/// An animation in which only the head goes up and down.
pub fn still(seconds: f32) -> Sequence {
    let head = [
        (0.0, [0.0, 0.0, 0.6]),
        (0.5, [0.0, 0.0, 0.7]),
        (1.0, [0.0, 0.0, 0.6]),
    ];
    sequence(seconds, vec![way(HEAD, seconds, &head)])
}

/// An animation in which nothing moves and the head is so many metres beside the hip. So a pose tells which one it is of.
pub fn marked(seconds: f32, aside: f32) -> Sequence {
    let head = [(0.0, [aside, 0.0, 0.6]), (1.0, [aside, 0.0, 0.6])];
    sequence(seconds, vec![way(HEAD, seconds, &head)])
}

/// A walk that goes so many metres ahead in one run. The left foot stands on the ground in the first half, a quarter of the
/// way ahead of where the walk began, and the right one in the second half, three quarters of it ahead.
pub fn walk(metres: f32, seconds: f32) -> Sequence {
    let far = metres / 4.0;
    let left = [
        (0.0, [-0.1, far, -1.0]),
        (0.5, [-0.1, -far, -1.0]),
        (1.0, [-0.1, far, -1.0]),
    ];
    let right = [
        (0.0, [0.1, -far, -1.0]),
        (0.5, [0.1, far, -1.0]),
        (1.0, [0.1, -far, -1.0]),
    ];
    let hip = [(0.0, [0.0, 0.0, 1.0]), (1.0, [0.0, metres, 1.0])];
    let tracks = vec![
        way(HIP, seconds, &hip),
        way(LEFT, seconds, &left),
        way(RIGHT, seconds, &right),
    ];
    sequence(seconds, tracks)
}

/// The files of the figure with these animations: where they are, and how they are called.
pub fn files(dir: &TempDir, animations: &[(Does, Sequence)]) -> (GameFiles, MoveFiles) {
    files_on(dir, nodes(), animations)
}

fn files_on(
    dir: &TempDir,
    nodes: Vec<Node>,
    animations: &[(Does, Sequence)],
) -> (GameFiles, MoveFiles) {
    let bones = Figure {
        nodes,
        ..Figure::default()
    };
    let bones = bones.to_file().unwrap().write().unwrap();
    let mut folder = ModFolder::new(dir.path().join("Made Mod")).file(SKELETON, &bones);
    let mut files = MoveFiles {
        skeleton: SKELETON.to_owned(),
        head: HEAD.to_owned(),
        ..MoveFiles::default()
    };
    for (number, (does, sequence)) in animations.iter().enumerate() {
        let motion = Motion {
            sequences: vec![sequence.clone()],
            left_out: Vec::new(),
        };
        let path = format!("meshes/made/{number}.kf");
        folder = folder.file(&path, &motion.to_file().unwrap().write().unwrap());
        files.animations.insert(*does, path);
    }
    let source = AssetSource::mount(&Layers {
        folders: vec![("Made Mod".to_owned(), folder.write())],
        ..Layers::default()
    });
    (GameFiles(Arc::new(source)), files)
}

fn load<A: EngineAsset<Kind = ()> + Clone>(app: &mut App, path: &str) -> A {
    let mut state = SystemState::<AssetLoader<A>>::new(app.world_mut());
    let handle: Handle<A> = state.get_mut(app.world_mut()).unwrap().load(path, ());
    while app.world().resource::<Loads<A>>().pending() > 0 {
        app.update();
        thread::yield_now();
    }
    let assets = app.world().resource::<Assets<A>>();
    assets.get(&handle).unwrap().clone()
}

/// The figure with these animations.
pub fn rig(animations: &[(Does, Sequence)]) -> Rig {
    rig_on(nodes(), animations)
}

/// Another figure with these animations.
pub fn rig_on(nodes: Vec<Node>, animations: &[(Does, Sequence)]) -> Rig {
    let dir = TempDir::new("made-rig");
    let (game, files) = files_on(&dir, nodes, animations);
    let mut app = App::new();
    app.add_plugins(AssetPlugins).insert_resource(game);
    let skeleton: Skeleton = load(&mut app, &files.skeleton);
    let animations = files.animations.iter().map(|(does, path)| {
        let animation: Animation = load(&mut app, path);
        let moves = animation.fit(&skeleton);
        (*does, animation, moves)
    });
    let animations: Vec<_> = animations.collect();
    Rig::new(Arc::new(files), skeleton, animations)
}

fn name(bone: usize) -> String {
    format!("Made Bone {bone}")
}

/// So many bones, each on the one before it, and a head at the end.
pub fn chain(bones: usize) -> Vec<Node> {
    let bone = |bone: usize| node(&name(bone), bone.checked_sub(1), [0.0, 0.0, 0.01]);
    let head = node(HEAD, bones.checked_sub(1), [0.0, 0.0, 0.01]);
    (0..bones).map(bone).chain([head]).collect()
}

/// An animation of a second in which every bone of a [`chain`] turns and moves, with so many keys for each.
pub fn busy(bones: usize, keys: u16) -> Sequence {
    let bone = |bone: usize| {
        let time = |key: u16| f32::from(key) / f32::from(keys - 1);
        let turn = |key: u16| Key {
            time: time(key),
            value: [1.0, f32::from(key % 7), 0.5, 1.0],
        };
        let places = |key: u16| (time(key), [f32::from(key % 3), time(key) * 1.4, 0.01]);
        let mut track = way(&name(bone), 1.0, &(0..keys).map(places).collect::<Vec<_>>());
        if let Some(Movement::Transform(track)) = &mut track.movement {
            track.rotation.curve = Some(Turning::Linear((0..keys).map(turn).collect()));
        }
        track
    };
    Sequence {
        accumulation_root: name(0),
        ..sequence(1.0, (0..bones).map(bone).collect())
    }
}
