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
    Channel, Curve, Key, Motion, Movement, Repeat, Sequence, Target, Track, TransformTrack,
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

/// The files of the figure with these animations: where they are, and how they are called.
pub fn files(dir: &TempDir, animations: &[(Does, Sequence)]) -> (GameFiles, MoveFiles) {
    let bones = Figure {
        nodes: nodes(),
        ..Figure::default()
    };
    let bones = bones.to_file().unwrap().write().unwrap();
    let mut folder = ModFolder::new(dir.path().join("Made Mod")).file(SKELETON, &bones);
    let mut files = MoveFiles {
        skeleton: SKELETON.to_owned(),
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
    let dir = TempDir::new("made-rig");
    let (game, files) = files(&dir, animations);
    let mut app = App::new();
    app.add_plugins(AssetPlugins).insert_resource(game);
    let skeleton: Skeleton = load(&mut app, &files.skeleton);
    let animations = files.animations.iter().map(|(does, path)| {
        let animation: Animation = load(&mut app, path);
        let moves = animation.fit(&skeleton);
        (*does, animation, moves)
    });
    let animations: Vec<_> = animations.collect();
    Rig::new(animations)
}
