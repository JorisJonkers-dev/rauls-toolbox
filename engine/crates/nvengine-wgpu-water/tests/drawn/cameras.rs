// SPDX-License-Identifier: GPL-3.0-only

//! Water before cameras that draw in another way.

use bevy::camera::{Camera, MainPassResolutionOverride};
use bevy::core_pipeline::prepass::{MotionVectorPrepass, NormalPrepass};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{Has, With};
use bevy::ecs::system::{Commands, Query};
use bevy::math::{Quat, UVec2, Vec3};
use bevy::render::camera::ExtractedCamera;
use bevy::render::view::Msaa;
use bevy::render::{ExtractSchedule, RenderApp};
use bevy::transform::components::Transform;
use nvengine_render::place::WaterLook;
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};
use nvengine_wgpu_seam::alone::SIDE;
use nvengine_wgpu_seam::{CameraNeeds, SceneCamera};

use crate::lake::{Lake, QUALITIES, QUALITY, at, level, still};

/// A shore on the left, deep water on the right, and a red post behind it with its image in the water.
fn lake() -> Lake {
    let look = WaterLook {
        mirrored: 0.5,
        ..still()
    };
    let mut lake = Lake::new().with(level(0.0, look));
    let slope = Quat::from_rotation_z(-0.25_f32.atan());
    let ground = Transform::from_rotation(slope) * Transform::from_xyz(0.0, -0.5, 0.0);
    lake.block(Vec3::new(40.0, 1.0, 40.0), ground, [0.5, 0.25, 0.1]);
    lake.post(1.0, 0.0, 2.0, [0.7, 0.0, 0.0]);
    lake.set("graphics.water-reflections", "land-and-buildings");
    lake
}

fn camera(lake: &mut Lake) -> Entity {
    let world = lake.0.world_mut();
    let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
    cameras.single(world).unwrap()
}

fn picture(lake: &mut Lake) -> Vec<[u8; 4]> {
    lake.picture(Vec3::Y * 2.0, Quat::from_rotation_x(-0.4))
}

/// With several samples for each pixel, only the edges of things change. A picture with several of them never has numbers, so the
/// lowest quality is compared with a camera that has light too.
pub fn with_samples() {
    let mut lake = lake();
    lake.0
        .world_mut()
        .resource_mut::<CameraNeeds>()
        .brighter_than_white = false;
    // The camera comes with the first picture.
    let _ = picture(&mut lake);
    let camera = camera(&mut lake);
    // The finer ones differ from the second in numbers alone.
    for quality in ["low", "medium"] {
        lake.set(QUALITY, quality);
        lake.0.world_mut().entity_mut(camera).insert(Msaa::Off);
        let want = picture(&mut lake);
        lake.0.world_mut().entity_mut(camera).insert(Msaa::Sample4);
        let have = picture(&mut lake);
        let others = want.iter().zip(&have);
        let others = others.filter(|(a, b)| is_other(**a, **b)).count();
        assert!(others * 40 < want.len(), "{quality}: {others}");
    }
}

/// The scene is drawn into a corner of the picture, half as high and wide, until somebody makes it larger. The effects of the screen
/// do it so. The same is seen there, and it is that of the lowest quality, because there is no copy of it that could be bent.
pub fn in_half_the_size() {
    let mut lake = lake();
    let about = "How large the scene is drawn.";
    let scale = SettingDef::number(RENDER_SCALE, "Render scale", about, 50..=100, 100);
    declare(&mut lake.0, [scale]);
    let want = picture(&mut lake);
    let half = SettingValue::Integer(50);
    let mut settings = lake.0.world_mut().resource_mut::<Settings>();
    settings.set(RENDER_SCALE.name(), half).unwrap();
    let render = lake.0.sub_app_mut(RenderApp);
    render.add_systems(ExtractSchedule, draw_smaller);
    for quality in QUALITIES {
        lake.set(QUALITY, quality);
        let have = picture(&mut lake);
        let others = (0..SIDE * SIDE / 4).filter(|pixel| {
            let (column, row) = (pixel % (SIDE / 2), pixel / (SIDE / 2));
            let [red, green, blue] = at(&have, column, row);
            let same = [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(right, down)| {
                let [r, g, b] = at(&want, 2 * column + right, 2 * row + down);
                !is_other([r, g, b, 0], [red, green, blue, 0])
            });
            !same.contains(&true)
        });
        let others = others.count();
        // The mirror image is finer with the higher ones, so its edges are not the same.
        assert!(others * 20 < want.len() / 4, "{quality}: {others}");
    }
}

/// Whether it is that of the scene, and whether it draws the normals and the movement.
type Pictures = (
    Has<SceneCamera>,
    Has<NormalPrepass>,
    Has<MotionVectorPrepass>,
);

/// The camera of the mirror image draws neither the normals nor the movement when a part asks for them, because nobody reads them
/// there. And the water looks the same.
pub fn with_the_normals_and_the_movement() {
    let mut lake = lake();
    let want = picture(&mut lake);
    let mut needs = lake.0.world_mut().resource_mut::<CameraNeeds>();
    (needs.normals, needs.movement) = (true, true);
    let have = picture(&mut lake);
    assert!(want == have, "it looks the same");
    let world = lake.0.world_mut();
    let mut cameras = world.query_filtered::<Pictures, With<Camera>>();
    let mut cameras: Vec<_> = cameras.iter(world).collect();
    cameras.sort_unstable();
    assert_eq!(cameras.first(), Some(&(false, false, false)));
    assert_eq!(cameras.last(), Some(&(true, true, true)));
    let both = cameras
        .iter()
        .filter(|(_, normals, movement)| *normals || *movement);
    assert_eq!(both.count(), 1);
}

const RENDER_SCALE: SettingKey<i64> = SettingKey::new("graphics.render-scale");

fn draw_smaller(
    mut commands: Commands<'_, '_>,
    cameras: Query<'_, '_, (Entity, &ExtractedCamera)>,
) {
    // The camera of the mirror image comes before the first one.
    for (camera, _) in cameras.iter().filter(|(_, camera)| camera.order == 0) {
        let half = MainPassResolutionOverride(UVec2::splat(SIDE / 2));
        commands.entity(camera).insert(half);
    }
}

fn is_other(a: [u8; 4], b: [u8; 4]) -> bool {
    a.iter().zip(b).any(|(a, b)| a.abs_diff(b) > 12)
}
