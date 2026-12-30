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
use bevy::math::{Quat, Rect, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{
    MeshMaterial3d, ScreenSpaceTransmission, ShadowView, StandardMaterial, Transmissive3d,
};
use bevy::render::RenderApp;
use bevy::render::render_phase::ViewSortedRenderPhases;
use bevy::shape::Cuboid;
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_render::place::{Place, Shared, WaterId, WaterState, WaterSurface};
use nvengine_render::{CameraState, CellId};
use nvengine_render_wgpu::{Picture, Work};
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

/// The cells of a game have a sheet of water each. The card gets twelve of them ready in as many parts as a single one, because it
/// finishes each part before it begins the next.
pub fn in_one_go() {
    let mut made_up = made_up(|app| {
        app.add_plugins(WaterPlugins);
    });
    set(&mut made_up, "graphics.water-quality", "ultra");
    made_up.fill(true);
    let parts = |made_up: &mut MadeUp| {
        made_up.picture();
        let render = made_up.app.sub_app(RenderApp).world();
        let lists = render.resource::<ViewSortedRenderPhases<Transmissive3d>>();
        let sheets = lists.values().map(|list| list.items.len()).max();
        (sheets, Work::parts(&made_up.app))
    };
    let (sheets, one) = parts(&mut made_up);
    assert_eq!(sheets, Some(1));
    let world = made_up.app.world_mut();
    let waters = &mut world.resource_mut::<Place>().waters;
    let (_, whole) = waters.pop_first().unwrap();
    let WaterSurface::Level { height, area } = whole.surface else {
        unreachable!("a lake is level");
    };
    let wide = area.width() / 12.0;
    for number in 0..12_u16 {
        let left = area.min.x + wide * f32::from(number);
        let strip = Rect::new(left, area.min.y, left + wide, area.max.y);
        let surface = WaterSurface::Level {
            height,
            area: strip,
        };
        let id = WaterId::Cell(CellId(
            FormId::from_parts(0, 1 + u32::from(number)).unwrap(),
        ));
        let look = whole.look.clone();
        waters.insert(id, WaterState { surface, look });
    }
    let (sheets, twelve) = parts(&mut made_up);
    println!("{sheets:?} sheets in {twelve} parts, and one in {one}");
    assert!(sheets > Some(6));
    assert_eq!(twelve, one);
}

/// Twelve sheets in four strips and three heights, so that one sees the upper ones over the lower ones. With one look they are one call.
/// With looks of which nobody sees the difference each is a call of its own, and the picture is the same. So it is for a camera that
/// draws the water in several steps, because no call may reach from one step into the next.
pub fn over_each_other() {
    let mut made_up = made_up(|app| {
        app.add_plugins(WaterPlugins);
    });
    set(&mut made_up, "graphics.water-quality", "ultra");
    made_up.fill(true);
    let lake = made_up
        .app
        .world_mut()
        .resource_mut::<Place>()
        .waters
        .pop_first();
    let (_, lake) = lake.expect("the lake is there");
    let WaterSurface::Level { height, area } = lake.surface else {
        unreachable!("a lake is level");
    };
    let with = |made_up: &mut MadeUp, looks: u16| {
        let waters = &mut made_up.app.world_mut().resource_mut::<Place>().waters;
        for number in 0..12_u16 {
            let (strip, floor) = (f32::from(number % 4), f32::from(number / 4));
            // They reach over each other to the side too.
            let left = area.min.x + area.width() * 0.15 * strip;
            let near = area.max.y - area.height() * 0.25 * floor;
            let area = Rect::new(left, area.min.y, left + area.width() * 0.5, near);
            let surface = WaterSurface::Level {
                height: height + 0.2 * floor,
                area,
            };
            let mut look = (*lake.look).clone();
            // The camera is over the water.
            look.fog_below.far += f32::from(number % looks);
            let id = FormId::from_parts(0, 1 + u32::from(number)).expect("a small number");
            let state = WaterState {
                surface,
                look: Shared(look.into()),
            };
            waters.insert(WaterId::Cell(CellId(id)), state);
        }
        let picture = made_up.picture();
        let render = made_up.app.sub_app(RenderApp).world();
        let lists = render.resource::<ViewSortedRenderPhases<Transmissive3d>>();
        let sheets = lists.values().map(|list| list.items.len()).max();
        (picture, sheets, Work::of(&made_up.app).mixed)
    };
    let (together, sheets, calls) = with(&mut made_up, 1);
    assert_eq!(sheets, Some(12));
    let (apart, _, calls_apart) = with(&mut made_up, 12);
    println!("{calls} calls in place of {calls_apart}");
    is_same(&together, &apart, "the sheets are one call");
    // Where the processor finds out what is seen, each sheet is drawn by itself.
    let less = if Work::parts(&made_up.app) > 0 { 11 } else { 0 };
    assert_eq!(calls + less, calls_apart);
    let world = made_up.app.world_mut();
    let mut cameras = world.query::<&mut ScreenSpaceTransmission>();
    for mut camera in cameras.iter_mut(world) {
        camera.steps = 3;
    }
    let (_, _, in_steps) = with(&mut made_up, 1);
    assert_eq!(in_steps, calls_apart);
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
