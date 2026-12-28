// SPDX-License-Identifier: GPL-3.0-only

//! The village at the lake in the whole engine, as the example draws it.

#[path = "../../examples/lake/made_up.rs"]
mod made_up;
#[path = "../../examples/lake/shore.rs"]
mod shore;

use bevy::app::App;
use bevy::asset::Assets;
use bevy::camera::Projection;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::light::DirectionalLight;
use bevy::light::cluster::ClusterConfig;
use bevy::math::{Quat, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{MeshMaterial3d, ShadowView, StandardMaterial};
use bevy::render::RenderApp;
use bevy::shape::Cuboid;
use bevy::transform::components::Transform;
use nvengine_render::CameraState;
use nvengine_render_wgpu::Picture;
use nvengine_settings::SettingValue;
use nvengine_testkit::places::Size;
use nvengine_wgpu_seam::{SceneSun, SharesShadows};
use nvengine_wgpu_water::WaterPlugins;

use made_up::MadeUp;

const SIZE: [u32; 2] = [160, 90];
const REFLECTIONS: &str = "graphics.water-reflections";

/// So many of the 14,400 pixels may differ between two pictures of the same: where the wall of a house meets the ground both are
/// equally far away, and some drivers draw now one and now the other. On the macOS runner 9 did, and this is about twice as many.
/// Water changes thousands. A higher number would hide a rest of water at the shore.
const BY_THE_DRIVER: usize = 20;

/// From the south shore, over the lake to the village.
fn made_up(parts: impl FnOnce(&mut App)) -> MadeUp {
    let size = Size {
        cells_around: 2,
        pixels: 16,
    };
    let mut made_up = MadeUp::new(SIZE, size, parts);
    made_up.at([10, 19], [12, 0]);
    let mut camera = made_up.app.world_mut().resource_mut::<CameraState>();
    camera.place = Vec3::new(0.0, 1.6, 108.0);
    camera.rotation = Quat::from_rotation_x(-0.05);
    made_up
}

fn differ(one: &Picture, other: &Picture) -> usize {
    let both = one.pixels().zip(other.pixels());
    both.filter(|(one, other)| one != other).count()
}

fn is_same(one: &Picture, other: &Picture, when: &str) {
    let differ = differ(one, other);
    assert!(differ <= BY_THE_DRIVER, "{differ} pixels differ: {when}");
}

fn set(made_up: &mut MadeUp, name: &str, word: &str) {
    let word = SettingValue::Text(word.to_owned());
    made_up.set(name, word).unwrap();
}

/// A place without water looks as it did before there was this crate, also after there was water, and with all of it switched on.
pub fn without_water() {
    let want = made_up(|_| ()).picture();
    let mut with = made_up(|app| {
        app.add_plugins(WaterPlugins);
    });
    set(&mut with, REFLECTIONS, "everything");
    set(&mut with, "graphics.water-quality", "ultra");
    is_same(&with.picture(), &want, "everything is on");
    with.fill(true);
    let of_the_lake = differ(&with.picture(), &want);
    assert!(of_the_lake > 160 * 90 / 8, "{of_the_lake} pixels of water");
    // The second camera sees as far as the first one, and finds the lamps as it does.
    let world = with.app.world_mut();
    let mut cameras = world.query::<(&Projection, &ClusterConfig)>();
    let how = cameras.iter(world);
    let how: Vec<_> = how
        .map(|(lens, boxes)| (lens.far(), format!("{boxes:?}")))
        .collect();
    assert_eq!(how.len(), 2);
    assert_eq!(how[0], how[1]);
    with.fill(false);
    is_same(&with.picture(), &want, "it left something");
}

/// A wall stands behind the lake, and at noon a beam before it throws its shadow there. The mirror image has it from the maps of the
/// picture, and none are drawn for it. With maps of its own an edge can be another one.
pub fn the_shadows_of_the_picture() {
    let mut made_up = made_up(|app| {
        app.add_plugins(WaterPlugins);
    });
    let mut camera = made_up.app.world_mut().resource_mut::<CameraState>();
    camera.place = Vec3::new(0.0, 1.6, 75.0);
    camera.rotation = Quat::from_rotation_x(-0.2);
    let mut block = |sides: Vec3, at: Vec3| {
        let world = made_up.app.world_mut();
        let block = world
            .resource_mut::<Assets<Mesh>>()
            .add(Cuboid::from_size(sides));
        let white = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let at = Transform::from_translation(at);
        world.spawn((Mesh3d(block), MeshMaterial3d(white), at));
    };
    block(Vec3::new(40.0, 20.0, 0.5), Vec3::new(0.0, 0.0, 50.0));
    block(Vec3::new(20.0, 2.0, 1.0), Vec3::new(0.0, 8.0, 54.0));
    set(&mut made_up, REFLECTIONS, "everything");
    set(&mut made_up, "graphics.water-quality", "ultra");
    made_up.fill(true);
    let picture = |made_up: &mut MadeUp| {
        let picture = made_up.picture();
        let render = made_up.app.sub_app_mut(RenderApp).world_mut();
        let mut maps = render.query_filtered::<(), With<ShadowView>>();
        (picture, maps.iter(render).count())
    };
    let (shared, maps) = picture(&mut made_up);
    assert_eq!(maps, 3);
    let world = made_up.app.world_mut();
    let mut guests = world.query_filtered::<Entity, With<SharesShadows>>();
    let guest = guests.single(world).unwrap();
    world.entity_mut(guest).remove::<SharesShadows>();
    let (own, maps) = picture(&mut made_up);
    assert_eq!(maps, 6);
    let world = made_up.app.world_mut();
    let mut suns = world.query_filtered::<&mut DirectionalLight, With<SceneSun>>();
    suns.single_mut(world).unwrap().shadow_maps_enabled = false;
    let (without, _) = picture(&mut made_up);
    // The water is in the lower half.
    let differ = |one: &Picture, other: &Picture| {
        let both = one.pixels().zip(other.pixels()).skip(160 * 45);
        let far = both.filter(|((_, one), (_, other))| {
            let mut colours = one.iter().zip(other);
            colours.any(|(one, other)| one.abs_diff(*other) > 8)
        });
        far.count()
    };
    let (edges, shadows) = (differ(&shared, &own), differ(&without, &own));
    println!("{edges} pixels at the edges of shadows, {shadows} in them");
    assert!(shadows > 200 && edges * 10 < shadows, "{edges} {shadows}");
}
