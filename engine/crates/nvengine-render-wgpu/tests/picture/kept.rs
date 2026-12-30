// SPDX-License-Identifier: GPL-3.0-only

//! The step with the bindings by which the graphics card finds out what is seen. They are kept from frame to frame, and every
//! picture with them has to be the one in which all of them are new, to the last bit.

use std::time::Duration;

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::camera::{Camera, Camera3d, PerspectiveProjection, Projection, RenderTarget};
use bevy::color::Color;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::image::Image;
use bevy::math::{Quat, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{MeshMaterial3d, PreprocessBindGroups, StandardMaterial};
use bevy::prelude::{AlphaMode, Cuboid};
use bevy::render::RenderApp;
use bevy::render::render_resource::{PipelineCache, TextureFormat, TextureUsages};
use bevy::render::view::Msaa;
use bevy::transform::components::Transform;
use nvengine_loop::Frame;
use nvengine_render::CameraState;
use nvengine_render_wgpu::{Picture, Work};
use nvengine_testkit::places::yard::BOX;
use nvengine_testkit::places::{Hills, Place, Room, Yard};
use nvengine_wgpu_seam::SceneCamera;
use nvengine_world::axes::to_plugin;
use nvsim_world::commands::place;

use super::flow::{self, EachFrame, last};
use super::ground::{sky, to_the_west};
use super::pages::late;
use super::sky::civil;
use super::{HEIGHT, Shown, WIDTH, area, magenta};

/// So many frames are looked at after each change. In the first ones everything is made that something new needs.
const FRAMES: u8 = 5;

pub fn bindings(shown: &mut Shown) {
    shown.go(Yard.space(), Yard.stands()[0].camera());
    // The shadows are three more lists.
    shown.sky_at(0, civil(2281, 10, 19, 10.0));
    shown.picture();
    flow::draw_each_frame(shown);
    let is_kept = nothing_new(shown);

    // The first time is for the shaders.
    changes(shown, How::WithShaders);
    let before = Work::bindings(&shown.app);
    let kept = changes(shown, How::Kept);
    let between = Work::bindings(&shown.app);
    let new = changes(shown, How::New);
    let after = Work::bindings(&shown.app);
    let [few, all] = [between - before, after - between];
    println!("{few} bindings instead of {all} in {} frames", kept.len());
    assert_eq!(kept.len(), new.len());
    for (number, (kept, new)) in kept.iter().zip(&new).enumerate() {
        assert!(kept == new, "picture {number}");
    }
    if is_kept {
        assert!(few > 0 && few < all / 2, "{few} instead of {all}");
    }

    let on_hills = Hills.stands()[0].camera();
    let from_door = Room.stands()[0].camera();
    let outside = Yard.stands()[0].camera();
    for (space, camera) in [
        (Hills.space(), on_hills),
        (Room.space(), from_door),
        (Yard.space(), outside),
    ] {
        shown.go(space, camera);
        is_as_new(shown);
    }
    let [pages, _] = Work::pages(&shown.app);
    let late = place::Command {
        base: late(),
        space: Yard.space(),
        at: to_plugin(Vec3::new(0.0, 0.7, 2.0)),
    };
    shown.send(late.into());
    shown.pass(Duration::from_millis(50));
    is_as_new(shown);
    assert_eq!(Work::pages(&shown.app)[0], pages + 1, "a page came");

    shown.app.world_mut().remove_resource::<EachFrame>();
    shown.real_sky(false);
}

/// Somebody goes over the borders of cells and back. The ground that comes is there in its first frame, with the bindings that are kept
/// and with new ones, and it is the same in all that follow.
pub fn over_a_border(shown: &mut Shown) {
    let sky = sky(shown);
    let no_ground = |picture: &Picture| {
        let holes = picture.pixels().filter(|(_, colour)| *colour == sky);
        holes.count()
    };
    flow::draw_each_frame(shown);
    let [kept, new] = [How::Kept, How::New].map(|how| {
        shown.go(Hills.space(), to_the_west(0.0));
        shown.picture();
        let mut pictures = Vec::new();
        for (cells, grounds) in [(2.0, 6), (0.0, 9), (-2.0, 6), (0.0, 9)] {
            shown.go(Hills.space(), to_the_west(cells));
            let frames = [(); FRAMES as usize].map(|()| {
                if how == How::New {
                    forget(shown);
                }
                shown.app.update();
                assert_eq!(shown.grounds(), grounds);
                (shown.wanted() == 0, last(shown))
            });
            let at_rest = shown.picture();
            for (number, (is_read, frame)) in frames.iter().enumerate() {
                let name = format!("frame {number} in cell {cells}");
                assert_eq!(no_ground(frame), no_ground(&at_rest), "{name}");
                // A stone comes when its file has been read.
                assert!(!is_read || *frame == at_rest, "{name}");
            }
            pictures.push(at_rest);
        }
        pictures
    });
    let are_equal = kept == new;
    assert!(are_equal, "new bindings draw something else");
    shown.app.world_mut().remove_resource::<EachFrame>();
}

/// While things only move and the camera turns nothing is made. Gives whether anything is made at all, which it is not when the
/// processor finds out what is seen.
///
/// The diagnostic of zz-task-4: it prints every frame of 40 rounds there and back, and panics at the end so that the output is
/// shown. This is never merged.
fn nothing_new(shown: &mut Shown) -> bool {
    // Another step left the box beside the picture. It is in it from the first count on, or it would be something new.
    shown.send(BOX.moved_to(BOX.middle));
    shown.picture();
    let mut trial = Trial {
        camera: Yard.stands()[0].camera(),
        tick: 0,
        previous: Work::bindings(&shown.app),
        seen: Work::diary(&shown.app).len(),
        anew: Vec::new(),
    };
    // The box is still on its way for a tick.
    trial.round(shown, "settle");
    trial.round(shown, "settle");
    let made = trial.round(shown, "made");
    assert!(made > 0 || Work::parts(&shown.app) == 0);
    // The table at the end is only of the 40 rounds below.
    trial.anew.clear();
    for number in 0..40 {
        let there = number % 2 == 0;
        let to = if there {
            BOX.middle + Vec3::X
        } else {
            BOX.middle
        };
        shown.send(BOX.moved_to(to));
        let name = format!("round {number} {}", if there { "there" } else { "back" });
        trial.round(shown, &name);
    }
    // The table of all differences.
    println!("table of all differences:");
    for line in &trial.anew {
        println!("  {line}");
    }
    panic!(
        "the diagnostic is done: {} rounds with bindings made anew, see the table above",
        trial.anew.len()
    );
}

/// What the diagnostic gathers while the rounds run. Never merged.
struct Trial {
    camera: CameraState,
    /// Ticks of the game so far.
    tick: u64,
    /// How many bindings were made before the last frame.
    previous: u64,
    /// How many lines of the diary were already printed.
    seen: usize,
    /// The rounds in which bindings were made anew, with how many.
    anew: Vec<String>,
}

impl Trial {
    /// One frame of a round, with everything the diagnostic prints about it.
    fn frame(&mut self, shown: &mut Shown, round: &str, number: u8) {
        self.camera.rotation *= Quat::from_rotation_y(0.01);
        shown.app.insert_resource(self.camera);
        shown.pass(Duration::from_millis(10));
        self.tick += u64::from(shown.app.world().resource::<Frame>().ticks);
        let made = Work::bindings(&shown.app);
        let work = Work::of(&shown.app);
        let lists = Work::lists(&shown.app);
        let waiting = shown
            .app
            .get_sub_app(RenderApp)
            .and_then(|app| app.world().get_resource::<PipelineCache>())
            .map_or(0, |cache| cache.waiting_pipelines().count());
        let to_come = Work::textures_to_come(&shown.app);
        println!(
            "[{round} frame {number}] work={work:?} lists={lists} waiting={waiting} to_come={to_come} tick={} made+={}",
            self.tick,
            made - self.previous
        );
        self.previous = made;
        let diary = Work::diary(&shown.app);
        let new = &diary[self.seen..];
        self.seen = diary.len();
        if new.is_empty() {
            return;
        }
        println!("  {} bindings made anew in this frame:", new.len());
        let mut passes: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        for line in new {
            *passes
                .entry(line.split(' ').next().unwrap_or("?"))
                .or_default() += 1;
        }
        for (pass, how_many) in passes {
            println!("  pass {pass}: {how_many}");
        }
        for line in new {
            println!("  {line}");
        }
    }

    /// A round of frames. Notes it when bindings were made anew in it.
    fn round(&mut self, shown: &mut Shown, name: &str) -> u64 {
        let before = Work::bindings(&shown.app);
        for number in 0..FRAMES {
            self.frame(shown, name, number);
        }
        let made = Work::bindings(&shown.app);
        if made != before {
            self.anew
                .push(format!("{name}: {} bindings made anew", made - before));
        }
        made
    }
}

#[derive(Clone, Copy, PartialEq)]
enum How {
    /// Each picture waits for its shaders.
    WithShaders,
    Kept,
    /// All bindings are made anew for each frame.
    New,
}

/// Things come and go, the picture gets another size, and another camera wakes and sleeps. At the end everything is as it was. Gives
/// what each camera drew in every frame.
fn changes(shown: &mut Shown, how: How) -> Vec<Picture> {
    let camera = Yard.stands()[0].camera();
    let mut turned = camera;
    let mut pictures = Vec::new();
    let mut frames = |shown: &mut Shown, other: Option<&Handle<Image>>| {
        if how == How::WithShaders {
            shown.picture();
        }
        for _ in 0..FRAMES {
            turned.rotation *= Quat::from_rotation_y(0.002);
            shown.app.insert_resource(turned);
            if how == How::New {
                forget(shown);
            }
            shown.app.update();
            pictures.push(last(shown));
            pictures.extend(other.map(|paper| Picture::copy_of(&shown.app, paper)));
        }
        area(pictures.last().unwrap(), magenta).map_or(0, |area| area.pixels)
    };
    shown.app.insert_resource(camera);
    let without = frames(shown, None);
    let solid = cube(shown, &camera, -0.4, AlphaMode::Opaque);
    let one = frames(shown, None);
    let cut = cube(shown, &camera, 0.4, AlphaMode::Mask(0.5));
    let two = frames(shown, None);
    assert!(without + CUBE < one && one + CUBE < two, "they are seen");

    let small = turn_to(shown, None);
    let large = paper(shown, WIDTH * 2, HEIGHT * 3 / 2);
    turn_to(shown, Some(large));
    frames(shown, None);
    turn_to(shown, Some(small));
    frames(shown, None);

    let other = paper(shown, WIDTH / 2, HEIGHT / 2);
    let eye = Camera {
        order: -1,
        ..Camera::default()
    };
    let beside = Transform::from_translation(camera.place + camera.rotation * Vec3::X);
    let lens = PerspectiveProjection {
        fov: camera.field_of_view,
        ..PerspectiveProjection::default()
    };
    let eye = (
        Camera3d::default(),
        eye,
        RenderTarget::Image(other.clone().into()),
        Projection::Perspective(lens),
        Msaa::Off,
        beside.with_rotation(camera.rotation),
    );
    let eye = shown.app.world_mut().spawn(eye).id();
    let seen = frames(shown, Some(&other));
    assert!(seen > CUBE / 8, "the other camera sees them too: {seen}");
    for is_awake in [false, true] {
        let mut camera = shown.app.world_mut().get_mut::<Camera>(eye).unwrap();
        camera.is_active = is_awake;
        frames(shown, is_awake.then_some(&other));
    }
    for one in [eye, solid, cut] {
        shown.app.world_mut().despawn(one);
        frames(shown, None);
    }
    pictures
}

/// Each cube is more pixels than this.
const CUBE: usize = 300;

/// A cube of 30 cm before the camera that no plugin knows, with a mesh and a material of its own.
fn cube(shown: &mut Shown, camera: &CameraState, aside: f32, alpha_mode: AlphaMode) -> Entity {
    let world = shown.app.world_mut();
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let mesh = meshes.add(Cuboid::from_length(0.3));
    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
    let material = materials.add(StandardMaterial {
        unlit: true,
        alpha_mode,
        ..Color::srgb(0.9, 0.05, 0.9).into()
    });
    let place = camera.place + camera.rotation * Vec3::new(aside, 0.2, -2.0);
    let thing = (
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(place),
    );
    world.spawn(thing).id()
}

/// Something of this size to draw on.
fn paper(shown: &mut Shown, width: u32, height: u32) -> Handle<Image> {
    let mut image = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let mut images = shown.app.world_mut().resource_mut::<Assets<Image>>();
    images.add(image)
}

/// Lets the camera draw on this from now on, and gives what it drew on.
fn turn_to(shown: &mut Shown, to: Option<Handle<Image>>) -> Handle<Image> {
    let world = shown.app.world_mut();
    let mut eyes = world.query_filtered::<&mut RenderTarget, With<SceneCamera>>();
    let mut target = eyes.single_mut(world).unwrap();
    let RenderTarget::Image(before) = &*target else {
        unreachable!("the check draws into memory")
    };
    let before = before.handle.clone();
    if let Some(to) = to {
        *target = RenderTarget::Image(to.into());
    }
    before
}

/// Lets everything be made anew for the next frame.
fn forget(shown: &mut Shown) {
    let world = shown.app.sub_app_mut(RenderApp).world_mut();
    let mut views = world.query_filtered::<Entity, With<PreprocessBindGroups>>();
    let views: Vec<_> = views.iter(world).collect();
    for view in views {
        world.entity_mut(view).remove::<PreprocessBindGroups>();
    }
}

/// When everything was read, the picture is the one in which all of it is new.
fn is_as_new(shown: &mut Shown) {
    shown.picture();
    for _ in 0..FRAMES {
        shown.app.update();
    }
    let kept = last(shown);
    let before = Work::bindings(&shown.app);
    forget(shown);
    shown.app.update();
    assert!(last(shown) == kept, "the same with all of it new");
    let made = Work::bindings(&shown.app) - before;
    assert_eq!(made > 0, before > 0, "all of it was made");
}
