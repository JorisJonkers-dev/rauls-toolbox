// SPDX-License-Identifier: GPL-3.0-only

//! The figures without a graphics card: what is made is read from the entities.

use std::fs;
use std::time::{Duration, Instant};

use bevy::app::Last;
use bevy::asset::AssetApp;
use bevy::diagnostic::FrameCountPlugin;
use bevy::ecs::hierarchy::Children;
use bevy::ecs::query::Changed;
use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvdata_testkit::TempDir;
use nvengine_assets::{
    AssetPlugins, AssetReport, AssetSource, FaceColours, FaceShapes, GameFiles, Layers, Loads,
};
use nvengine_render::{PartsOf, RenderBackend, SceneFrame};
use nvengine_testkit::person::{ARMS, Clothes, Stance, body, body_with, person, plain, skeleton};

use super::*;

const BODY: &str = "meshes/made/body.nif";
const COAT: &str = "meshes/made/coat.nif";
const LOST: &str = "meshes/made/lost.nif";
const DAMAGED: &str = "meshes/made/damaged.nif";
/// It has the name of a texture that is in no file.
const PRINTED: &str = "meshes/made/printed.nif";

struct Drawing {
    app: App,
    backend: WgpuBackend,
    frame: SceneFrame,
    /// Stands for the camera, which only Bevy's renderer moves.
    eye: Entity,
    _folder: TempDir,
}

impl Drawing {
    fn new() -> Self {
        let folder = TempDir::new("figures");
        let grey = [0.5; 3];
        let clothes = Clothes {
            hair: grey,
            skin: grey,
            shirt: grey,
            sleeves: grey,
            trousers: grey,
            shoes: grey,
        };
        let printed = body_with("printed", &clothes, |figure| {
            let part = &mut figure.parts[0].part;
            part.uv = Some(vec![[0.0; 2]; part.positions.len()]);
            part.textures = vec!["textures\\made\\gone.dds".to_owned()];
        });
        let damaged = (DAMAGED.to_owned(), b"no model".to_vec());
        let files = [
            skeleton(),
            body("body", &clothes),
            body("coat", &clothes),
            printed,
            damaged,
        ];
        for (path, bytes) in files {
            let path = path
                .split('/')
                .fold(folder.path().to_owned(), |all, part| all.join(part));
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
        let layers = Layers {
            folders: vec![("Made".to_owned(), folder.path().to_owned())],
            ..Layers::default()
        };
        let mut app = App::new();
        let backend = WgpuBackend::default();
        app.add_plugins(AssetPlugins)
            .add_plugins(FrameCountPlugin)
            .init_asset::<SurfaceMaterial>()
            .insert_resource(ViewBuffer(Handle::default()))
            .insert_resource(GameFiles(Arc::new(AssetSource::mount(&layers))));
        add(&mut app, &backend);
        let count = |boxes: Query<'_, '_, (), Changed<Aabb>>, mut boxed: ResMut<'_, Boxed>| {
            boxed.0 = boxes.iter().count();
        };
        app.init_resource::<Boxed>().add_systems(Last, count);
        let eye = app
            .world_mut()
            .spawn((SceneCamera, VisibleEntities::default()))
            .id();
        Self {
            app,
            backend,
            frame: SceneFrame::default(),
            eye,
            _folder: folder,
        }
    }

    /// One frame with these people and nobody else.
    fn frame(&mut self, people: &[(u32, &FigureState)]) {
        let figures = &mut self.frame.figures;
        figures.begin();
        let gone: Vec<_> = figures.keys().collect();
        for one in gone {
            if !people.iter().any(|(local, _)| id(*local) == one) {
                figures.remove(one);
            }
        }
        for (local, state) in people {
            figures.set(id(*local), (*state).clone(), (*state).clone());
        }
        self.backend.submit(&self.frame);
        self.app.update();
    }

    /// Frames with these people until every file was read.
    fn load(&mut self, people: &[(u32, &FigureState)]) {
        self.frame(people);
        let waits = |app: &App| {
            let world = app.world();
            world.resource::<Loads<Skeleton>>().pending()
                + world.resource::<Loads<SkinnedModel>>().pending()
                + world.resource::<Loads<FaceShapes>>().pending()
                + world.resource::<Loads<FaceColours>>().pending()
                + world.resource::<Loads<Image>>().pending()
        };
        while waits(&self.app) > 0 {
            std::thread::yield_now();
            self.frame(people);
        }
    }

    /// The camera saw every part of a skin in the last picture, and Bevy drew the one that is so many before it with every
    /// shader that it needs.
    fn seen(&mut self, behind: u32) {
        let world = self.app.world_mut();
        let last = world.resource::<FrameCount>().0;
        let whole = &world.resource::<LastWhole>().0;
        whole.store(last - behind, Ordering::Relaxed);
        let mut skins = world.query_filtered::<Entity, With<SkinnedMesh>>();
        let skins: Vec<_> = skins.iter(world).collect();
        let mut eye = world.get_mut::<VisibleEntities>(self.eye).unwrap();
        *eye.get_mut(TypeId::of::<Mesh3d>()) = skins;
    }

    /// How many parts of the plain figure and of a skin somebody has.
    fn parts(&self, local: u32) -> [usize; 2] {
        let world = self.app.world();
        let figure = &world.resource::<Crowd>().figures[&id(local)];
        let parts = world.get::<Children>(figure.entity);
        let parts = parts.map_or(&[][..], |parts| parts);
        let skins = parts
            .iter()
            .filter(|part| world.get::<SkinnedMesh>(**part).is_some());
        let skins = skins.count();
        [parts.len() - skins, skins]
    }

    /// Where a bone of somebody is.
    fn bone(&self, local: u32, bone: usize) -> Vec3 {
        let world = self.app.world();
        let figure = &world.resource::<Crowd>().figures[&id(local)];
        let bone = u16::try_from(bone).unwrap();
        let bone = figure.worn.as_ref().unwrap().bones[&bone];
        world.get::<GlobalTransform>(bone).unwrap().translation()
    }

    /// How many parts are drawn when the camera does not see them too.
    fn always_drawn(&mut self) -> usize {
        let world = self.app.world_mut();
        let mut parts = world.query_filtered::<(), With<NoFrustumCulling>>();
        parts.iter(world).count()
    }

    /// Entities, meshes, materials, bind poses, skeletons, models and textures.
    fn everything(&self) -> [usize; 7] {
        let world = self.app.world();
        [
            usize::try_from(world.entities().count_spawned()).unwrap(),
            world.resource::<Assets<Mesh>>().len(),
            world.resource::<Assets<SurfaceMaterial>>().len(),
            world
                .resource::<Assets<SkinnedMeshInverseBindposes>>()
                .len(),
            world.resource::<Assets<Skeleton>>().len(),
            world.resource::<Assets<SkinnedModel>>().len(),
            world.resource::<Assets<Image>>().len(),
        ]
    }
}

/// How many boxes were written in the last frame.
#[derive(Resource, Default)]
// state: presentation
struct Boxed(usize);

fn id(local: u32) -> InstanceId {
    InstanceId(FormId::from_parts(0, local).unwrap())
}

fn dressed(metres: f32, models: &[&str]) -> FigureState {
    person(Vec3::X * metres, 0.0, models, &Stance::default())
}

#[test]
fn somebody_is_the_plain_figure_until_a_picture_had_the_skin_in_it() {
    let mut drawing = Drawing::new();
    let one = dressed(1.0, &[BODY]);
    drawing.frame(&[(1, &one)]);
    assert_eq!(drawing.parts(1), [2, 0]);
    drawing.load(&[(1, &one)]);
    // The skin is there, and both are drawn, because the shaders of the first one may take a while. It asks for them
    // wherever the camera looks.
    assert_eq!(drawing.parts(1), [2, 1]);
    assert_eq!(drawing.always_drawn(), 1);
    drawing.frame(&[(1, &one)]);
    assert_eq!(drawing.parts(1), [2, 1]);
    // The last whole picture is the one before the skin was seen, also when the news of it come late.
    for behind in [1, 2] {
        drawing.seen(behind);
        drawing.frame(&[(1, &one)]);
        assert_eq!(drawing.parts(1), [2, 1]);
    }
    drawing.seen(0);
    drawing.frame(&[(1, &one)]);
    assert_eq!(drawing.parts(1), [0, 1]);
    assert_eq!(drawing.always_drawn(), 0);
    // Everybody after that changes from one frame to the next, also with another file, and somebody who comes when the
    // files are there has a skin at once.
    let (two, three) = (dressed(2.0, &[COAT]), dressed(3.0, &[BODY]));
    let all = [(1, &one), (2, &two), (3, &three)];
    drawing.frame(&all);
    assert_eq!([2, 3].map(|local| drawing.parts(local)), [[2, 0], [0, 1]]);
    drawing.load(&all);
    assert_eq!(drawing.parts(2), [0, 1]);
}

#[test]
fn a_frame_without_time_dresses_one_and_a_face_is_worked_out_beside_the_frames() {
    let mut drawing = Drawing::new();
    let one = dressed(0.0, &[BODY]);
    drawing.load(&[(1, &one)]);
    drawing
        .app
        .insert_resource(Portion::of(Some(Duration::ZERO)));
    let left = |drawing: &Drawing| drawing.app.world().resource::<StillToCome>().people;
    let [two, three] = [2.0, 3.0].map(|metres| dressed(metres, &[BODY]));
    let all = [(1, &one), (2, &two), (3, &three)];
    for people in [1, 0] {
        drawing.frame(&all);
        assert_eq!(left(&drawing), people);
    }
    assert!([2, 3].iter().all(|local| drawing.parts(*local)[1] == 1));

    // Numbers of their own, for a file that does not say anything.
    let mut four = dressed(4.0, &[BODY]);
    let numbers = Arc::new(FaceNumbers::default());
    let changes = ModelChanges {
        shade: Some((PartsOf::All, numbers)),
        ..ModelChanges::default()
    };
    let skin = four.skin.as_mut().unwrap();
    skin.models = skin
        .models
        .iter()
        .map(|model| SkinModel {
            changes: Some(Arc::new(changes.clone())),
            ..model.clone()
        })
        .collect();
    drawing.frame(&[(4, &four)]);
    assert_eq!((left(&drawing), drawing.parts(4)), (1, [2, 0]));
    let begins = Instant::now();
    while left(&drawing) > 0 {
        assert!(
            begins.elapsed() < Duration::from_secs(30),
            "nobody works it out"
        );
        drawing.frame(&[(4, &four)]);
    }
    assert_eq!(drawing.parts(4), [2, 1]);
}

#[test]
fn who_loses_the_skin_is_the_plain_figure_in_the_same_frame() {
    let mut drawing = Drawing::new();
    let one = dressed(1.0, &[BODY]);
    drawing.load(&[(1, &one)]);
    drawing.seen(0);
    drawing.frame(&[(1, &one)]);
    assert_eq!(drawing.parts(1), [0, 1]);
    let without = FigureState {
        skin: None,
        ..one.clone()
    };
    drawing.frame(&[(1, &without)]);
    assert_eq!(drawing.parts(1), [2, 0]);
    // Files that nobody names are no skin either.
    drawing.frame(&[(1, &dressed(1.0, &[]))]);
    assert_eq!(drawing.parts(1), [2, 0]);
}

#[test]
fn who_changes_clothes_keeps_the_old_ones_until_the_new_ones_are_there() {
    let mut drawing = Drawing::new();
    let (one, other) = (dressed(1.0, &[BODY]), dressed(4.0, &[BODY, COAT]));
    drawing.load(&[(1, &one)]);
    drawing.seen(0);
    drawing.frame(&[(1, &one)]);
    drawing.frame(&[(1, &other)]);
    assert_eq!(drawing.parts(1), [0, 1]);
    // They go on moving in them.
    assert_eq!(drawing.bone(1, 0), Vec3::X * 4.0);
    drawing.load(&[(1, &other)]);
    assert_eq!(drawing.parts(1), [0, 2]);
    // The pose is for the bones of another skeleton, so the old skin cannot stay.
    let mut stranger = other.clone();
    stranger.skin.as_mut().unwrap().skeleton = LOST.into();
    drawing.frame(&[(1, &stranger)]);
    assert_eq!(drawing.parts(1), [2, 0]);
}

#[test]
fn a_bone_is_where_the_pose_of_this_frame_has_it() {
    let mut drawing = Drawing::new();
    let hand = ARMS[1] + 2;
    let at = |metres: f32, bent: f32| {
        let turn = bevy::math::Quat::from_rotation_x(bent);
        let stance = Stance::default().with(ARMS[1], turn);
        let mut state = person(Vec3::X * metres, 1.0, &[BODY], &stance);
        let hand = Affine3A::from_rotation_translation(state.rotation, state.place)
            * stance.places()[hand];
        state.place = Vec3::X * metres;
        (state, Vec3::from(hand.translation))
    };
    let (state, _) = at(0.0, 0.0);
    drawing.load(&[(1, &state)]);
    for (metres, bent) in [(0.0, 0.0), (0.0, 1.0), (2.0, 1.0), (3.0, 0.5)] {
        let (state, there) = at(metres, bent);
        drawing.frame(&[(1, &state)]);
        assert!(drawing.bone(1, hand).distance(there) < 1e-5);
    }
    // A bone that has no place, or one that is no number, is at rest.
    let (mut state, _) = at(0.0, 1.0);
    let rest = at(0.0, 0.0).1;
    for bones in [vec![], vec![Affine3A::from_scale(Vec3::NAN); 18]] {
        state.skin.as_mut().unwrap().bones = bones.into();
        drawing.frame(&[(1, &state)]);
        assert!(drawing.bone(1, hand).distance(rest) < 1e-5);
    }
}

#[test]
fn a_box_is_written_only_when_somebody_has_another_pose_or_place() {
    let mut drawing = Drawing::new();
    let there: Vec<_> = (0..3_u8)
        .map(|metres| dressed(f32::from(metres), &[BODY, COAT]))
        .collect();
    let mut people: Vec<_> = (1..).zip(&there).collect();
    drawing.load(&people);
    drawing.frame(&people);
    let boxed = |drawing: &Drawing| drawing.app.world().resource::<Boxed>().0;
    assert_eq!(boxed(&drawing), 0);
    let around = |drawing: &mut Drawing, local: u32| {
        let world = drawing.app.world();
        let worn = world.resource::<Crowd>().figures[&id(local)].worn.as_ref();
        let part = worn.unwrap().parts().next().unwrap();
        *world.get::<Aabb>(part).unwrap()
    };
    let before = around(&mut drawing, 2);
    // The body of the testkit is as high as a person, and the box has all of it.
    assert!(before.half_extents.y > 0.8, "{before:?}");
    // Somebody lifts an arm to the side: two parts, and the others only stand there.
    let turn = bevy::math::Quat::from_rotation_z(1.5);
    let stance = Stance::default().with(ARMS[1], turn);
    let lifted = person(Vec3::X, 0.0, &[BODY, COAT], &stance);
    people[1].1 = &lifted;
    drawing.frame(&people);
    assert_eq!(boxed(&drawing), 2);
    let after = around(&mut drawing, 2);
    assert!(
        after.half_extents.x > before.half_extents.x + 0.1,
        "{after:?}"
    );
    drawing.frame(&people);
    assert_eq!(boxed(&drawing), 0);
}

#[test]
fn whatever_is_wrong_with_the_files_somebody_is_there() {
    let mut drawing = Drawing::new();
    let mut boneless = dressed(1.0, &[BODY]);
    boneless.skin.as_mut().unwrap().skeleton = LOST.into();
    let people = [
        boneless,
        dressed(2.0, &[LOST]),
        dressed(3.0, &[DAMAGED]),
        dressed(4.0, &[PRINTED]),
        dressed(5.0, &["no path at all"]),
    ];
    let people: Vec<_> = (1..).zip(&people).collect();
    drawing.load(&people);
    // Without bones a body stands as its file has it, and in the place of a body is the cube.
    for (local, _) in &people {
        assert_eq!(drawing.parts(*local), [2, 1], "{local}");
    }
    let report = drawing.app.world().resource::<AssetReport>();
    let mut paths: Vec<_> = report.problems().map(|problem| &*problem.path).collect();
    paths.sort_unstable();
    let expected = [DAMAGED, LOST, "no path at all", "textures/made/gone.dds"];
    assert_eq!(paths, expected);
}

#[test]
fn a_texture_that_is_on_its_way_leaves_no_hole() {
    let mut drawing = Drawing::new();
    let one = dressed(1.0, &[PRINTED]);
    drawing.frame(&[(1, &one)]);
    while drawing.parts(1) == [2, 0] {
        std::thread::yield_now();
        drawing.frame(&[(1, &one)]);
    }
    // In the first frame with the skin its texture is there. Here that is the one for a file that is missing.
    let world = drawing.app.world();
    let mut models = world.resource::<Assets<SkinnedModel>>().iter();
    let (_, model) = models.next().unwrap();
    let texture = model.parts[0].colour.as_ref().unwrap();
    assert!(world.resource::<Assets<Image>>().contains(texture));
}

/// Forty people come, walk and go for a thousand frames, with and without a skin.
#[test]
fn nothing_is_kept_of_who_left() {
    let mut drawing = Drawing::new();
    drawing.frame(&[]);
    let empty = drawing.everything();
    let models: [&[&str]; 5] = [&[BODY], &[BODY, COAT], &[], &[LOST], &[PRINTED]];
    let mut most = [0; 7];
    for frame in 0..1000_u16 {
        let along = f32::from(frame) / 40.0;
        let stance = Stance::walks(along.fract());
        let people: Vec<_> = (0..40_u16)
            // Each is away for a part of the time, and comes back in other clothes.
            .filter(|local| (frame / 8 + local * 7) % 50 < 30)
            .map(|local| {
                let models = models[usize::from(local + frame / 400) % 5];
                let place = Vec3::new(f32::from(local), 0.0, along);
                (u32::from(local) + 1, person(place, 0.0, models, &stance))
            })
            .collect();
        let people: Vec<_> = people
            .iter()
            .map(|(local, state)| (*local, state))
            .collect();
        drawing.frame(&people);
        if frame % 100 == 50 {
            drawing.load(&people);
            drawing.seen(0);
        }
        for (most, now) in most.iter_mut().zip(drawing.everything()) {
            *most = now.max(*most);
        }
    }
    // Two plain parts, three models and the cube share theirs, however many people wear them. What nobody wears any more
    // goes a frame after the new one came, so for that frame there are more.
    assert!(most[1..4].iter().all(|most| *most <= 10), "{most:?}");
    assert!(most[6] > empty[6], "somebody had a texture: {most:?}");
    // Some go in each frame. Three more, because Bevy lets go of an asset in the frame after nobody holds it.
    (0..40 / GO_IN_A_FRAME + 3).for_each(|_| drawing.frame(&[]));
    assert_eq!(drawing.everything(), empty);
    let crowd = drawing.app.world().resource::<Crowd>();
    assert!(crowd.figures.is_empty() && crowd.fits.0.is_empty() && crowd.shapes.0.is_empty());
    assert!(crowd.ready.len() <= 4);
}

#[test]
fn a_crowd_that_leaves_is_not_seen_from_then_on_and_goes_before_somebody_new_comes() {
    let mut drawing = Drawing::new();
    drawing.frame(&[]);
    let empty = drawing.everything();
    let state = dressed(1.0, &[BODY]);
    let count = 2 * u32::try_from(GO_IN_A_FRAME).unwrap() + 1;
    let all: Vec<_> = (1..=count).map(|local| (local, &state)).collect();
    drawing.load(&all);
    drawing.seen(0);
    drawing.frame(&all);
    let entity = |drawing: &Drawing| {
        let crowd = drawing.app.world().resource::<Crowd>();
        crowd.figures.get(&id(count)).map(|figure| figure.entity)
    };
    let last = entity(&drawing).unwrap();

    // The figures that still have an entity, and how many of them can be seen.
    let figures = |drawing: &mut Drawing| {
        let mut parts = drawing.app.world_mut().query::<(&ChildOf, &Mesh3d)>();
        let world = drawing.app.world();
        let figures: HashSet<_> = parts.iter(world).map(|(of, _)| of.parent()).collect();
        let seen = |figure: &&Entity| world.get(**figure) != Some(&Visibility::Hidden);
        [figures.len(), figures.iter().filter(seen).count()]
    };
    assert_eq!(figures(&mut drawing), [2 * GO_IN_A_FRAME + 1; 2]);
    drawing.frame(&[]);
    assert_eq!(figures(&mut drawing), [GO_IN_A_FRAME + 1, 0]);
    drawing.frame(&[]);
    assert_eq!(figures(&mut drawing), [1, 0]);

    // They leave again, and one of them comes back at once, with another body. None of the old ones is there then.
    drawing.frame(&all);
    drawing.frame(&[]);
    assert_eq!(figures(&mut drawing), [GO_IN_A_FRAME + 1, 0]);
    drawing.frame(&[(count, &state)]);
    assert_ne!(entity(&drawing), Some(last));
    assert_eq!(figures(&mut drawing), [1, 1]);
    (0..4).for_each(|_| drawing.frame(&[]));
    assert_eq!(drawing.everything(), empty);
}

#[test]
fn a_backend_that_is_switched_off_takes_everybody_with_it() {
    let mut drawing = Drawing::new();
    drawing.frame(&[]);
    let empty = drawing.everything();
    let (one, two) = (dressed(1.0, &[BODY]), dressed(2.0, &[]));
    drawing.load(&[(1, &one), (2, &two)]);
    assert_ne!(drawing.everything(), empty);
    let Drawing {
        mut app, backend, ..
    } = drawing;
    drop(backend);
    (0..3).for_each(|_| app.update());
    let mut parts = app.world_mut().query_filtered::<(), With<Mesh3d>>();
    assert_eq!(parts.iter(app.world()).count(), 0);
    assert!(app.world().resource::<Crowd>().figures.is_empty());
    let entities = usize::try_from(app.world().entities().count_spawned()).unwrap();
    assert_eq!(entities, empty[0]);
}

#[test]
fn a_part_of_the_plain_figure_turns_without_a_new_entity() {
    let mut drawing = Drawing::new();
    let mut one = dressed(1.0, &[]);
    drawing.frame(&[(1, &one)]);
    let entities = |drawing: &Drawing| {
        let world = drawing.app.world();
        let figure = &world.resource::<Crowd>().figures[&id(1)];
        world.get::<Children>(figure.entity).unwrap().to_vec()
    };
    let before = entities(&drawing);
    let mut turned = plain().to_vec();
    turned[1].rotation = bevy::math::Quat::from_rotation_x(0.5);
    one.plain = turned.into();
    drawing.frame(&[(1, &one)]);
    assert_eq!(entities(&drawing), before);
    let head = drawing.app.world().get::<Transform>(before[1]).unwrap();
    assert_eq!(head.rotation, one.plain[1].rotation);
}
