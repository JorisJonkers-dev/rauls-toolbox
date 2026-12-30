// SPDX-License-Identifier: GPL-3.0-only

//! The camera in the water, and on its way into it.

use std::f32::consts::FRAC_PI_2;

use bevy::app::Update;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::ResMut;
use bevy::math::{Quat, Rect, Vec3};
use nvdata_resolve::FormId;
use nvengine_render::place::{WaterId, WaterLook, WaterSurface};
use nvengine_wgpu_seam::alone::SIDE;
use nvengine_wgpu_seam::{PartSystems, ViewValues};

use crate::lake::{Lake, at, id, level, still};

/// Blue water before a red wall under a black sky. A black pixel would be one that nothing was drawn on.
fn lake() -> Lake {
    let look = WaterLook {
        shallow: Vec3::new(0.0, 0.2, 0.6),
        deep: Vec3::new(0.0, 0.1, 0.5),
        ..still()
    };
    let mut lake = Lake::new().with(level(0.0, look));
    lake.wall(8.0, [0.7, 0.0, 0.0]);
    lake
}

/// How much blue is in a row, on the average.
fn blue(picture: &[[u8; 4]], row: u32) -> u32 {
    let row = (0..SIDE).map(|column| u32::from(at(picture, column, row)[2]));
    row.sum::<u32>() / SIDE
}

/// From 30 cm over the surface to 30 cm below it, in steps of 2 cm, with a camera whose picture begins 10 cm ahead. It looks level
/// at the wall, so the surface goes up through the picture.
pub fn on_the_way_in() {
    let mut lake = lake();
    let mut before = None;
    for step in 0_u16..=30 {
        let height = 0.31 - 0.02 * f32::from(step);
        let picture = lake.picture(Vec3::Y * height, Quat::IDENTITY);
        for (pixel, colour) in (0_u32..).zip(&picture) {
            let (column, row) = (pixel % SIDE, pixel / SIDE);
            assert!(
                colour[..3] != [0; 3],
                "{height} m: nothing at {column}, {row}"
            );
        }
        // The lowest row looks 22 degrees down, so it always goes through water, and the highest one never does from above.
        let (top, bottom) = (blue(&picture, 0), blue(&picture, SIDE - 1));
        assert!(bottom > 60, "{height} m: no water at the bottom, {bottom}");
        if height > 0.05 {
            assert_eq!(top, 0, "{height} m: water in the air");
        }
        // Up to the surface the water comes up in the picture and never goes back.
        let rows = (0..SIDE).filter(|row| blue(&picture, *row) > 20).count();
        assert!(
            before.is_none_or(|before| rows + 1 >= before),
            "{height} m: {rows} after {before:?}"
        );
        before = Some(rows);
    }
    assert!(
        before > Some(120),
        "in the water it is all around: {before:?}"
    );
}

/// Through 5 m of water that is thickest at 10 m, 0.5 (2 - 0.5) = 3/4 of the wall is hidden. The light is 0.8 and level ahead the
/// water has its colour of deep water. They are mixed by their numbers: a quarter of the 218 of 0.7 is 54 of red, and three quarters
/// of the 80 of 0.8 * 0.1 and of the 170 of 0.8 * 0.5 are 60 of green and 127 of blue.
pub fn through_the_fog() {
    let mut lake = lake();
    let picture = lake.picture(Vec3::new(0.0, -20.0, -3.0), Quat::IDENTITY);
    let seen = at(&picture, SIDE / 2, SIDE / 2);
    let near = seen
        .iter()
        .zip([54, 60, 127])
        .all(|(a, b)| a.abs_diff(b) <= 3);
    assert!(near, "{seen:?}");
}

/// From in the water one sees out only in a circle straight above, 48.8 degrees to each side. Beside it the surface mirrors the
/// water. The camera is 2 m down and looks straight up at a red wall that hangs over the water. So much water hides 0.2 (2 - 0.2) of
/// it, and 0.64 of its number of 218 is 139.
pub fn from_below() {
    let mut lake = lake();
    let ceiling = bevy::transform::components::Transform::from_xyz(0.0, 3.0, 0.0);
    lake.block(Vec3::new(90.0, 0.1, 90.0), ceiling, [0.7, 0.0, 0.0]);
    let look = |lake: &mut Lake, side: f32| {
        let picture = lake.picture(
            Vec3::Y * -2.0,
            Quat::from_rotation_x(FRAC_PI_2 - side.to_radians()),
        );
        at(&picture, SIDE / 2, SIDE / 2)
    };
    let (above, inside, outside) = (
        look(&mut lake, 0.0),
        look(&mut lake, 45.0),
        look(&mut lake, 53.0),
    );
    assert!(
        above[0] > 130 && inside[0] > 100,
        "one sees out: {above:?} {inside:?}"
    );
    assert!(
        outside[0] < 5 && outside[2] > 100,
        "one sees water: {outside:?}"
    );
}

/// Light that clouds send down is light around for water: with half of the light around in its place the picture stays the same, seen
/// from the air, in the water and at the surface from below.
pub fn under_clouds() {
    let pictures = |are_clouds: bool| {
        let mut lake = lake();
        if are_clouds {
            let send_down = |mut values: ResMut<'_, ViewValues>| {
                values.around *= 0.5;
                values.above = values.around;
            };
            lake.0.add_systems(Update, send_down.after(PartSystems));
        }
        [(10.0, -FRAC_PI_2), (-2.0, 0.0), (-2.0, FRAC_PI_2 - 0.93)]
            .map(|(height, up)| lake.picture(Vec3::Y * height, Quat::from_rotation_x(up)))
    };
    let [clear, cloudy] = [false, true].map(pictures);
    for (from, (clear, cloudy)) in ["the air", "in it", "below"]
        .into_iter()
        .zip(clear.iter().zip(&cloudy))
    {
        assert!(
            at(clear, SIDE / 2, SIDE / 2)[2] > 60,
            "water is seen from {from}"
        );
        let most = clear.iter().flatten().zip(cloudy.iter().flatten());
        let most = most.map(|(a, b)| a.abs_diff(*b)).max();
        assert!(most <= Some(1), "{most:?} from {from}");
    }
}

/// Far water is seen where a lake goes on behind the near cells. A water in the hills is over the eye, and far away there is always
/// land before it, or it lies at another height than the lake. That of a cell can be over somebody who stands in a hole beside it.
pub fn far_away() {
    let far = WaterId::Far(FormId::from_parts(0, 1).unwrap());
    let is_seen = |of: WaterId, height: f32, near: f32| {
        let mut lake = Lake::new();
        // The near water is behind the eye.
        let mut behind = level(near, still());
        behind.surface = WaterSurface::Level {
            height: near,
            area: Rect::new(-50.0, 10.0, 50.0, 100.0),
        };
        lake.place().waters.insert(id(2), behind);
        let mut water = level(height, still());
        // It begins 10 m ahead, so nobody is in it.
        water.surface = WaterSurface::Level {
            height,
            area: Rect::new(-50.0, -100.0, 50.0, -10.0),
        };
        lake.place().waters.insert(of, water);
        let picture = lake.picture(Vec3::Y, Quat::IDENTITY);
        picture.iter().any(|pixel| pixel[..3] != [0; 3])
    };
    assert!(is_seen(far, 0.0, 0.0), "the lake goes on");
    assert!(!is_seen(far, 0.0, -1.0), "another water");
    assert!(!is_seen(far, 3.0, 3.0), "far water over the eye");
    assert!(is_seen(id(1), 3.0, 0.0), "near water over the eye");
}
