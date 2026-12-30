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
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::Msaa;
use bevy::transform::components::Transform;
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
        assert!(look_alike(kept, new), "picture {number}");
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
                assert!(!is_read || look_alike(frame, &at_rest), "{name}");
            }
            pictures.push(at_rest);
        }
        pictures
    });
    for (stop, (kept, new)) in kept.iter().zip(&new).enumerate() {
        assert!(
            look_alike(kept, new),
            "new bindings draw something else at stop {stop}"
        );
    }
    shown.app.world_mut().remove_resource::<EachFrame>();
}

/// Whether two pictures show the same. A card may round a colour to the step beside it: with Metal up to six pixels were one off
/// between two pictures of the same place, also when both had new bindings. One in a thousand may be.
fn look_alike(one: &Picture, other: &Picture) -> bool {
    let all = one.pixels().count();
    let mut off = 0;
    let are_close = one.pixels().zip(other.pixels()).all(|(one, other)| {
        off += usize::from(one != other);
        let mut parts = one.1.iter().zip(other.1);
        one.0 == other.0 && parts.all(|(one, other)| one.abs_diff(other) <= 1)
    });
    are_close && all == other.pixels().count() && off * 1000 <= all
}

/// While things only move and the camera turns nothing is made. Gives whether anything is made at all, which it is not when the
/// processor finds out what is seen.
fn nothing_new(shown: &mut Shown) -> bool {
    // Another step left the box beside the picture. It is in it from the first count on, or it would be something new.
    shown.send(BOX.moved_to(BOX.middle));
    shown.picture();
    let mut camera = Yard.stands()[0].camera();
    let mut frames = |shown: &mut Shown| {
        for _ in 0..FRAMES {
            camera.rotation *= Quat::from_rotation_y(0.01);
            shown.app.insert_resource(camera);
            shown.pass(Duration::from_millis(10));
        }
        Work::bindings(&shown.app)
    };
    // The box is still on its way for a tick.
    frames(shown);
    frames(shown);
    let made = frames(shown);
    assert!(made > 0 || Work::parts(&shown.app) == 0);
    shown.send(BOX.moved_to(BOX.middle + Vec3::X));
    let moved = frames(shown);
    shown.send(BOX.moved_to(BOX.middle));
    let back = frames(shown);
    // The box is still on its way for a tick.
    frames(shown);
    frames(shown);
    // On macOS a few are made anew now and then: #912.
    if cfg!(not(target_vendor = "apple")) {
        assert_eq!((moved, back), (made, made), "nothing came or went");
    }
    made > 0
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
    assert!(
        look_alike(&last(shown), &kept),
        "the same with all of it new"
    );
    let made = Work::bindings(&shown.app) - before;
    assert_eq!(made > 0, before > 0, "all of it was made");
}
