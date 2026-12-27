// SPDX-License-Identifier: GPL-3.0-only

//! The far trees, whose pictures are cut by their alpha.

use bevy::math::{Quat, Rect, Vec2, Vec3};
use nvengine_render::CameraState;
use nvengine_render::place::{TreeState, TreesState};
use nvengine_wgpu_far::Trees;

use crate::plain::{ALL, Plain, TREES, block, count};

/// Somebody looks at a wood 200 metres away from each side.
pub fn cut_by_their_pictures() {
    let mut plain = Plain::new();
    let trees: Vec<TreeState> = (0..4_u8)
        .map(|number| TreeState {
            place: Vec3::new(f32::from(number) * 7.0, 0.0, 0.0),
            size: Vec2::new(20.0, 40.0),
            // Up to the middle of its last column, so nothing of its neighbour is mixed in.
            part: Rect::new(0.0, 0.0, 3.5 / 8.0, 1.0),
        })
        .collect();
    let state = TreesState {
        picture: TREES.into(),
        bright: 1.0,
        trees: trees.into(),
    };
    plain.place().far_trees.insert(block(0, 0), state);
    for quarter in 0..4_u8 {
        let rotation =
            Quat::from_rotation_y(f32::from(quarter) * std::f32::consts::FRAC_PI_2 + 0.1);
        let from = |up: f32| CameraState {
            place: Vec3::new(10.0, up, 0.0) + rotation * Vec3::Z * 200.0,
            rotation,
            field_of_view: 0.04,
        };
        let [white, red, green, black, other] = count(&plain.from(from(30.0)));
        assert!(green > ALL / 2, "{quarter}: {green}");
        assert_eq!([white, red, other], [0; 3], "{quarter}");
        assert_eq!(green + black, ALL);
        let below = count(&plain.from(from(10.0)));
        assert_eq!(below[3], ALL, "{quarter}: the lower half has no alpha");
    }
    let drawn = |plain: &Plain| plain.app.world().resource::<Trees>().drawn();
    assert_eq!(drawn(&plain), 4);
    plain.place().far_trees.clear();
    plain.app.update();
    assert_eq!(drawn(&plain), 0);
}
