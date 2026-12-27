// SPDX-License-Identifier: GPL-3.0-only

//! The village at the lake in the whole engine, as the example draws it.

#[path = "../../examples/lake/made_up.rs"]
mod made_up;
#[path = "../../examples/lake/shore.rs"]
mod shore;

use bevy::app::App;
use bevy::camera::Projection;
use bevy::light::cluster::ClusterConfig;
use bevy::math::{Quat, Vec3};
use nvengine_render::CameraState;
use nvengine_render_wgpu::Picture;
use nvengine_settings::SettingValue;
use nvengine_testkit::places::Size;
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
