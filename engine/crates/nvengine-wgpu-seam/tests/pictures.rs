// SPDX-License-Identifier: GPL-3.0-only

//! A made-up part shows the normals and the movement of the picture as colours, and each pixel of it is compared with what the
//! places of the things and of the camera give.
//!
//! Joins the seam with the renderer of Bevy, because no function says what a shader draws.

use std::process::ExitCode;
use std::time::Duration;

use bevy::app::{App, Plugin};
use bevy::asset::{Asset, Assets, Handle, embedded_asset};
use bevy::camera::MainPassResolutionOverride;
use bevy::core_pipeline::prepass::{DepthPrepass, MotionVectorPrepass, NormalPrepass};
use bevy::diagnostic::FrameCount;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{Has, With};
use bevy::math::{Quat, UVec2, Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{Material, MaterialPlugin, MeshMaterial3d, StandardMaterial};
use bevy::reflect::TypePath;
use bevy::render::RenderApp;
use bevy::render::camera::ExtractedCamera;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::storage::ShaderBuffer;
use bevy::render::view::Msaa;
use bevy::shader::ShaderRef;
use bevy::shape::{Cuboid, Rectangle};
use bevy::transform::components::Transform;
use nvengine_render::CameraState;
use nvengine_render::place::{Place, WindState};
use nvengine_wgpu_seam::alone::{self, SIDE};
use nvengine_wgpu_seam::pane::{PanePlugin, Shows};
use nvengine_wgpu_seam::{SceneCamera, ViewBuffer};

/// The movement that is as bright as it gets: a quarter of the picture.
const MOST: f32 = 0.25;
/// How long the sides of the box are.
const SIDES: Vec3 = Vec3::new(1.2, 0.8, 1.0);

/// Where everything is at a moment.
#[derive(Debug, Clone, Copy)]
struct Moment {
    eye: CameraState,
    thing: Transform,
}

/// What a pixel shows: the side of the box, or nothing when it is the sky.
type Side = Option<Vec3>;

impl Moment {
    /// The way in which the camera looks at a place of the picture, which goes from 0 to 1 to the right and down.
    fn through(&self, at: Vec2) -> Vec3 {
        let half = (self.eye.field_of_view / 2.0).tan();
        let aside = (at * 2.0 - 1.0) * half;
        self.eye.rotation * Vec3::new(aside.x, -aside.y, -1.0)
    }

    /// Where the camera sees what lies in this direction.
    fn sees(&self, way: Vec3) -> Vec2 {
        let half = (self.eye.field_of_view / 2.0).tan();
        let seen = self.eye.rotation.inverse() * way;
        Vec2::new(seen.x, -seen.y) / -seen.z / half / 2.0 + 0.5
    }

    /// What is at a place of the picture, and where that is as seen from the box.
    fn meets(&self, at: Vec2) -> (Side, Vec3) {
        let back = self.thing.rotation.inverse();
        let from = back * (self.eye.place - self.thing.translation);
        let way = back * self.through(at);
        // Where the way goes in and out between the two sides that lie across each axis.
        let [one, other] = [-0.5, 0.5].map(|side| (SIDES * side - from) / way);
        let (goes_in, goes_out) = (one.min(other), one.max(other));
        let far = goes_in.max_element();
        if far > goes_out.min_element() || far < 0.0 {
            return (None, Vec3::ZERO);
        }
        let axis = Vec3::AXES[goes_in.max_position()];
        (Some(-axis * way.signum()), from + way * far)
    }

    /// The normal and the movement of a place of the picture, when it was that moment in the last one. Nothing at an edge.
    fn expects(&self, last: &Self, at: Vec2, pixel: f32) -> Option<(Side, Vec2)> {
        let (side, on_the_box) = self.meets(at);
        for corner in [
            Vec2::ONE,
            Vec2::NEG_ONE,
            Vec2::new(1.0, -1.0),
            Vec2::new(-1.0, 1.0),
        ] {
            if self.meets(at + corner * pixel).0 != side {
                return None;
            }
        }
        let was = match side {
            Some(_) => last.sees(last.thing * on_the_box - last.eye.place),
            None => last.sees(self.through(at)),
        };
        Some((side.map(|side| self.thing.rotation * side), at - was))
    }
}

/// The part: a surface that moves its corners by itself.
struct Swaying;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Sways {
    #[storage(0, read_only)]
    values: Handle<ShaderBuffer>,
}

impl Material for Sways {
    fn vertex_shader() -> ShaderRef {
        "embedded://pictures/swaying.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://pictures/swaying.wesl".into()
    }

    /// The pixels are Bevy's.
    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://pictures/swaying.wesl".into()
    }
}

impl Plugin for Swaying {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "tests", "swaying.wesl");
        app.add_plugins(MaterialPlugin::<Sways>::default());
    }
}

struct Shown {
    app: App,
    camera: Entity,
    thing: Entity,
    last: Moment,
    /// How many pixels the scene has along a side.
    side: u32,
}

impl Shown {
    fn new() -> Self {
        let mut app = alone::app();
        app.add_plugins((PanePlugin, Swaying));
        app.finish();
        app.cleanup();
        app.update();
        let last = Moment {
            eye: *app.world().resource::<CameraState>(),
            thing: Transform::from_xyz(0.0, 0.0, -4.0),
        };
        let world = app.world_mut();
        let mesh = Mesh::from(Cuboid::from_size(SIDES));
        let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
        let material = world.resource_mut::<Assets<StandardMaterial>>();
        let material = material.into_inner().add(StandardMaterial::default());
        let thing = (Mesh3d(mesh), MeshMaterial3d(material), last.thing);
        let thing = world.spawn(thing).id();
        let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
        let camera = cameras.single(world).unwrap();
        Self {
            app,
            camera,
            thing,
            last,
            side: SIDE,
        }
    }

    /// Whether the camera has the depths, the normals and the movement.
    fn has(&mut self) -> [bool; 3] {
        let world = self.app.world_mut();
        let mut cameras = world.query::<(
            Has<DepthPrepass>,
            Has<NormalPrepass>,
            Has<MotionVectorPrepass>,
        )>();
        cameras.get(world, self.camera).unwrap().into()
    }

    /// The picture of the next frame with this on the pane, and with everything there where it is at this moment.
    fn picture(&mut self, now: Moment, shows: Shows) -> Vec<(Vec2, [u8; 4])> {
        let world = self.app.world_mut();
        world.insert_resource(shows);
        world.insert_resource(now.eye);
        world.entity_mut(self.thing).insert(now.thing);
        let pixels = alone::picture(&mut self.app);
        #[expect(clippy::cast_precision_loss, reason = "a picture has few pixels")]
        let size = self.side as f32;
        let rows = pixels.chunks(SIDE as usize).take(self.side as usize);
        let rows = (0_u8..).zip(rows).flat_map(|(y, row)| {
            let row = (0_u8..).zip(row).take(self.side as usize);
            row.map(move |(x, pixel)| {
                let at = Vec2::new(f32::from(x), f32::from(y)) + 0.5;
                (at / size, *pixel)
            })
        });
        rows.collect()
    }

    /// The next frame is at this moment. Each pixel has moved as it has to, and there are so many of the box at least.
    fn moves(&mut self, what: &str, now: Moment) {
        let frames = |app: &App| app.world().resource::<FrameCount>().0;
        let before = frames(&self.app);
        let pixels = self.picture(now, Shows::Movement(MOST));
        assert_eq!(frames(&self.app), before + 1, "{what}: it is the next one");
        let mut of_the_box = 0;
        for (at, pixel) in pixels {
            let Some((side, want)) = now.expects(&self.last, at, 0.51 / 64.0) else {
                continue;
            };
            of_the_box += usize::from(side.is_some());
            let is = Shows::movement(MOST, pixel);
            assert!(
                is.distance(want) < 0.002,
                "{what}: {is} and not {want} at {at}, on {side:?}"
            );
        }
        self.is_seen(what, of_the_box);
        self.last = now;
    }

    /// Each pixel faces where it has to, at the last moment.
    fn faces(&mut self, what: &str) {
        let now = self.last;
        let mut of_the_box = 0;
        for (at, pixel) in self.picture(now, Shows::Normals) {
            let Some((side, _)) = now.expects(&now, at, 0.51 / 64.0) else {
                continue;
            };
            of_the_box += usize::from(side.is_some());
            let (is, want) = (Shows::normal(pixel), side.unwrap_or(Vec3::ZERO));
            assert!(
                is.distance(want) < 0.012,
                "{what}: {is} and not {want} at {at}"
            );
        }
        self.is_seen(what, of_the_box);
    }

    /// The box takes a large part of the picture, and the sky another one.
    fn is_seen(&self, what: &str, of_the_box: usize) {
        let all = (self.side * self.side) as usize;
        assert!(
            (all / 12..all / 2).contains(&of_the_box),
            "{what}: {of_the_box} of {all}"
        );
    }

    /// The box turns and is carried, the camera turns and walks, and between those everything stands still.
    fn everything_moves(&mut self, how: &str) {
        let what = |what: &str| format!("{what}, {how}");
        // The shaders come with these two.
        let start = self.last;
        let _ = self.picture(start, Shows::Normals);
        let _ = self.picture(start, Shows::Movement(MOST));

        self.moves(&what("nothing moves"), start);
        self.faces(&what("the box is straight ahead"));
        let mut now = start;
        now.thing.rotation = Quat::from_rotation_y(0.2);
        self.moves(&what("the box turns"), now);
        self.moves(&what("the box rests after its turn"), now);
        now.thing.rotation = Quat::from_rotation_x(0.3) * now.thing.rotation;
        now.thing.translation += Vec3::new(0.3, -0.2, 0.4);
        self.moves(&what("the box is carried and turned"), now);
        self.faces(&what("the box is turned"));
        now.eye.rotation = Quat::from_rotation_y(0.12) * Quat::from_rotation_x(-0.07);
        self.moves(&what("the camera turns fast"), now);
        self.moves(&what("the camera rests"), now);
        now.eye.place += Vec3::new(0.2, 0.1, -0.3);
        now.eye.rotation = Quat::from_rotation_y(0.05);
        now.thing.translation.x -= 0.1;
        self.moves(&what("both move"), now);
        self.faces(&what("the camera has turned"));
        self.moves(&what("back to the start"), start);
    }
}

/// A surface in the place of the box that moves its corners by itself. When the time and the wind stand still it does too.
fn a_material_moves_its_corners(shown: &mut Shown) {
    let now = shown.last;
    let world = shown.app.world_mut();
    world.despawn(shown.thing);
    let values = world.resource::<ViewBuffer>().0.clone();
    let material = world.resource_mut::<Assets<Sways>>();
    let material = material.into_inner().add(Sways { values });
    let mesh = Mesh::from(Rectangle::from_length(1.0));
    let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
    let thing = (Mesh3d(mesh), MeshMaterial3d(material), now.thing);
    shown.thing = world.spawn(thing).id();
    let blows = |strength| WindState {
        direction: Vec2::X,
        strength,
    };
    // In metres, 4 metres away.
    let half = (now.eye.field_of_view / 2.0).tan();
    let on_the_picture = |metres: Vec2| Vec2::new(metres.x, -metres.y) / (2.0 * half * 4.0);
    let _ = shown.picture(now, Shows::Movement(MOST));
    for (seconds, strength, metres) in [
        (0.0, 0.0, Vec2::ZERO),
        (1.0, 0.0, Vec2::new(0.0, 0.1)),
        (3.0, 0.25, Vec2::new(0.25, 0.2)),
        (3.0, 0.125, Vec2::new(-0.125, 0.0)),
        (3.0, 0.125, Vec2::ZERO),
        (3.0, 0.125, Vec2::ZERO),
    ] {
        let mut place = shown.app.world_mut().resource_mut::<Place>();
        place.time = Duration::from_secs_f32(seconds);
        place.wind = Some(blows(strength));
        let pixels = shown.picture(now, Shows::Movement(MOST));
        let middle = on_the_picture(Vec2::new(strength, seconds * 0.1)) + 0.5;
        let near = |at: Vec2| (at - middle).abs().max_element() < 0.1;
        let mut near: Vec<_> = pixels.into_iter().filter(|(at, _)| near(*at)).collect();
        assert!(near.len() > 100, "{} pixels", near.len());
        let want = on_the_picture(metres);
        near.retain(|(_, pixel)| Shows::movement(MOST, *pixel).distance(want) > 0.002);
        assert!(
            near.is_empty(),
            "{seconds}, {strength}: {near:?} not {want}"
        );
        let pixels = shown.picture(now, Shows::Normals).into_iter();
        let other = |(at, pixel): &(Vec2, _)| {
            (at - middle).abs().max_element() < 0.1
                && Shows::normal(*pixel).distance(Vec3::Z) > 0.012
        };
        assert_eq!(pixels.filter(other).count(), 0, "it faces the camera");
    }
}

fn both_pictures_are_right() {
    let mut shown = Shown::new();
    let _ = shown.picture(shown.last, Shows::Nothing);
    assert_eq!(shown.has(), [false; 3], "nobody asks");
    let _ = shown.picture(shown.last, Shows::Normals);
    assert_eq!(shown.has(), [false, true, false]);
    let _ = shown.picture(shown.last, Shows::Movement(MOST));
    assert_eq!(shown.has(), [false, true, true]);

    shown.everything_moves("with one sample");
    let camera = shown.camera;
    let sample = |shown: &mut Shown, samples: Msaa| {
        shown.app.world_mut().entity_mut(camera).insert(samples);
    };
    sample(&mut shown, Msaa::Sample4);
    shown.everything_moves("with four samples");
    // The scene has a quarter of the pixels, in the corner of the picture, as with a render scale of 50 percent.
    shown.side = SIDE / 2;
    let world = shown.app.sub_app_mut(RenderApp).world_mut();
    let mut cameras = world.query_filtered::<Entity, With<ExtractedCamera>>();
    let drawn = cameras.single(world).unwrap();
    let half = MainPassResolutionOverride(UVec2::splat(SIDE / 2));
    world.entity_mut(drawn).insert(half);
    shown.everything_moves("with four samples in half the size");
    sample(&mut shown, Msaa::Off);
    shown.everything_moves("in half the size");
    let world = shown.app.sub_app_mut(RenderApp).world_mut();
    world
        .entity_mut(drawn)
        .remove::<MainPassResolutionOverride>();
    shown.side = SIDE;
    a_material_moves_its_corners(&mut shown);
}

/// Only for a trial: which pictures after a change of the samples are black, with and without a mark on the same material.
fn trial() {
    use bevy::render::render_resource::{CachedPipelineState, PipelineCache};
    use std::fmt::Write as _;
    let mut out = String::from("black pixels of all / frames / pipelines, waiting, broken\n");
    for round in 0..16 {
        let always = round % 2 == 0;
        nvengine_wgpu_seam::pane::ALWAYS.store(always, std::sync::atomic::Ordering::Relaxed);
        let mut shown = Shown::new();
        let start = shown.last;
        let _ = write!(out, "round {round} always {always}:");
        for samples in [Msaa::Off, Msaa::Sample4] {
            let camera = shown.camera;
            shown.app.world_mut().entity_mut(camera).insert(samples);
            let _ = write!(out, " | {samples:?}");
            for shows in [
                Shows::Normals,
                Shows::Movement(MOST),
                Shows::Movement(MOST),
                Shows::Movement(MOST),
                Shows::Normals,
                Shows::Movement(MOST),
                Shows::Movement(MOST),
            ] {
                let frames = |app: &App| app.world().resource::<FrameCount>().0;
                let before = frames(&shown.app);
                let pixels = shown.picture(start, shows);
                let black = pixels.iter().filter(|(_, one)| one[0] == 0 && one[1] == 0);
                let black = black.count();
                let drawn = frames(&shown.app) - before;
                let world = shown.app.sub_app_mut(RenderApp).world_mut();
                let cache = world.resource::<PipelineCache>();
                let waiting = cache.waiting_pipelines().count();
                let broken = cache
                    .pipelines()
                    .filter(|one| matches!(one.state, CachedPipelineState::Err(_)));
                let _ = write!(
                    out,
                    " {black}/{drawn}/{},{waiting},{}",
                    cache.pipelines().count(),
                    broken.count()
                );
            }
        }
        out.push('\n');
    }
    panic!("{out}");
}

fn main() -> ExitCode {
    let name = "drawn::a_made_up_part_shows_the_normals_and_the_movement";
    let _ = both_pictures_are_right;
    alone::main(name, trial)
}
