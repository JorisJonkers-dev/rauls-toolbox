// SPDX-License-Identifier: GPL-3.0-only

//! Trees as two crossed pictures, and the light that comes through leaves.

use bevy::app::Update;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::ResMut;
use bevy::light::DirectionalLight;
use bevy::math::{Rect, Vec2, Vec3};
use bevy::transform::components::Transform;
use nvengine_settings::SettingValue;
use nvengine_wgpu_plants::FOLIAGE_QUALITY;
use nvengine_wgpu_seam::alone::SIDE;
use nvengine_wgpu_seam::{PartSystems, ViewValues};

use super::meadow::{CARD, CLEFT, CONE, Meadow, SLOPE, TREES, at, seen, tuft};

pub fn with_its_part() {
    let mut meadow = Meadow::new();
    for (part, expected) in [
        (Rect::new(0.0, 0.0, 0.5, 1.0), [true, false]),
        (Rect::new(0.5, 0.0, 1.0, 1.0), [false, true]),
    ] {
        meadow.tree(part);
        let picture = meadow.picture(Vec3::ZERO);
        let [red, green, blue] = at(&picture, SIDE / 2, SIDE / 2);
        assert_eq!([red > 100, green > 100], expected, "{red} {green} {blue}");
        assert!(blue < 40);
        // It is 4 metres high and 8 metres away, and the side of a picture can come 2 metres nearer. The lowest eighth has a hole.
        let row = |up: f32, away: f32| 64.0 - up / (away * 0.414_214) * 64.0;
        // Where its picture has an edge, half of one of its 16 pixels is soft, which is an eighth of a metre.
        let within = |found: u32, up: f32| {
            let ends = [row(up + 0.125, 6.0), row(up - 0.125, 6.0), row(up, 8.0)];
            let found = f64::from(found) + 0.5;
            let least = f64::from(ends[0].min(ends[2])) - 1.5;
            let most = f64::from(ends[1].max(ends[2])) + 1.5;
            (least..=most).contains(&found)
        };
        let (across, down) = seen(&picture).unwrap();
        assert!(within(down[0], 2.0) && within(down[1], -1.5), "{down:?}");
        // Of two crossed pictures at least one is seen from the front, whichever way they are turned.
        assert!(across[1] - across[0] > 50, "{across:?}");
    }
    meadow.place().trees.clear();
    assert_eq!(seen(&meadow.picture(Vec3::ZERO)), None);
}

/// The whole of a picture.
const WHOLE: Rect = Rect {
    min: Vec2::ZERO,
    max: Vec2::ONE,
};

/// One of the two pictures goes when it is seen from its edge. What is left of it on its way is the middle of the tree, as the other
/// one shows it there.
pub fn with_nothing_in_the_air() {
    let mut meadow = Meadow::new();
    // Each step to the side turns the tree another way.
    for step in 0..24_u8 {
        let right = f32::from(step) * 0.05 - 0.6;
        meadow.tree_with(CLEFT, 1.0, WHOLE, right);
        let picture = meadow.picture(Vec3::ZERO);
        // The middle is 1.5 metres high, and half a metre below the camera. It is a metre wide to each side, which is 9 pixels when the
        // picture is seen from so far aside that it is about to go.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is a column of the picture"
        )]
        let middle = (64.0 + right / (8.0 * 0.414_214) * 64.0) as u32;
        for column in middle - 6..=middle + 6 {
            let top = (0..SIDE).find(|row| at(&picture, column, *row) != [0; 3]);
            assert!(
                top.is_some_and(|top| top > SIDE / 2),
                "{right}: {top:?} in {column}"
            );
        }
    }
}

/// A picture on its way out is cut from its sides, and close to a tree everybody would see a straight cut. Here the two pictures of a
/// tree face different ways, so in the light of the sun one is darker than the other, and the side of the one before the other shows.
pub fn without_a_straight_side() {
    let mut meadow = Meadow::new();
    meadow.place().light.as_mut().unwrap().around *= 0.1;
    let sun = DirectionalLight {
        illuminance: 1500.0,
        ..DirectionalLight::default()
    };
    let way = Transform::from_xyz(1.0, 0.3, 0.4).looking_at(Vec3::ZERO, Vec3::Y);
    meadow.app.world_mut().spawn((sun, way));
    let mut longest = 0;
    // Each step to the side turns the tree another way.
    for step in 0..24_u8 {
        let right = f32::from(step) * 0.05 - 0.6;
        meadow.tree_with(CONE, 1.0, WHOLE, right);
        let picture = meadow.picture(Vec3::new(right, 0.0, -2.0));
        let red = |column, row| at(&picture, column, row)[0];
        // The two pictures cross in the middle, and there is a line too.
        let beside = (2..SIDE - 1).filter(|column| column.abs_diff(SIDE / 2) > 4);
        for column in beside {
            let is_side = |row: &u32| {
                let [far, one, other, last] =
                    [column - 2, column - 1, column, column + 1].map(|column| red(column, *row));
                let step = one.abs_diff(other);
                // It is one pixel wide. Where the light goes over into the shade, many pixels differ a little.
                let is_sharp = far.abs_diff(one).max(other.abs_diff(last)) < step / 2;
                one > 0 && other > 0 && step > 12 && is_sharp
            };
            let rows: Vec<_> = (0..SIDE).map(|row| is_side(&row)).collect();
            let runs = rows.chunk_by(|one, next| one == next);
            let sides = runs.filter(|run| run[0]).map(<[bool]>::len);
            longest = longest.max(sides.max().unwrap_or(0));
        }
    }
    assert!(longest < 16, "a side is straight for {longest} pixels");
}

/// In the outline of a crown near the player nobody counts the points of its picture.
pub fn without_stairs() {
    let mut meadow = Meadow::new();
    meadow.tree_with(SLOPE, 1.0, WHOLE, 0.0);
    // 5 metres away a point of the picture is 7.7 pixels large. Along straight lines between the points the outline would be flat for 10
    // pixels again and again, and along the curve it is for 5.
    let picture = meadow.picture(Vec3::new(0.0, 0.0, -3.0));
    let (across, _) = seen(&picture).unwrap();
    let top = |column| (0..SIDE).find(|row| at(&picture, column, *row) != [0; 3]);
    let outline: Vec<_> = (across[0] + 8..across[1] - 8).filter_map(top).collect();
    let flat = outline.chunk_by(|one, next| one == next).map(<[u32]>::len);
    let flat = flat.max().unwrap();
    assert!(outline.len() > 40 && flat < 8, "{flat}: {outline:?}");
}

/// The picture of a tree can be darker than its leaves, and then the scene says so.
pub fn as_bright_as_its_leaves() {
    let mut meadow = Meadow::new();
    // What is brighter than white stays white, so there is less light.
    meadow.place().light.as_mut().unwrap().around *= 0.2;
    let mut red = |bright| {
        meadow.tree_with(TREES, bright, Rect::new(0.0, 0.0, 0.5, 1.0), 0.0);
        at(&meadow.picture(Vec3::ZERO), SIDE / 2, SIDE / 2)[0]
    };
    let [dark, bright] = [0.25, 1.0].map(&mut red);
    assert!(dark > 0 && dark + 40 < bright, "{dark} and {bright}");
}

/// A lamp between the player and a plant, as a fire is one. What it reaches gets brighter, and none of it gets black.
pub fn in_the_light_of_a_lamp() {
    let mut meadow = Meadow::new();
    meadow.place().light.as_mut().unwrap().around *= 0.1;
    // The tuft is on the left of the middle of the picture and the tree on the right.
    meadow.grass(1, CARD, vec![tuft(Vec3::new(-0.6, -0.5, -4.0))]);
    meadow.tree_with(TREES, 1.0, Rect::new(0.0, 0.0, 0.5, 1.0), 1.5);
    let mut red = || {
        let picture = meadow.picture(Vec3::ZERO);
        let found = [44, 88].map(|column| at(&picture, column, SIDE / 2)[0]);
        meadow.lamp(Vec3::new(0.0, 0.0, -2.0));
        found
    };
    let (without, with) = (red(), red());
    for (without, with) in without.into_iter().zip(with) {
        assert!(without > 0 && without + 40 < with, "{without} and {with}");
    }
}

pub fn against_the_sun() {
    let mut meadow = Meadow::new();
    // Little light around it, so that the one through its leaves has room.
    meadow.place().light.as_mut().unwrap().around *= 0.1;
    meadow.tree(Rect::new(0.0, 0.0, 0.5, 1.0));
    // The sun is behind the tree, low over the ground.
    let sun = Transform::from_xyz(0.0, 0.15, -1.0).looking_at(Vec3::ZERO, Vec3::Y);
    let sun = (
        DirectionalLight {
            illuminance: 1200.0,
            ..DirectionalLight::default()
        },
        sun,
    );
    meadow.app.world_mut().spawn(sun);
    let mut brightness = |word: &str| {
        meadow.set(FOLIAGE_QUALITY.name(), SettingValue::Text(word.to_owned()));
        let picture = meadow.picture(Vec3::ZERO);
        picture.iter().map(|pixel| u64::from(pixel[0])).sum::<u64>()
    };
    let (low, high) = (brightness("low"), brightness("high"));
    assert!(high * 2 > low * 3, "{low} without it and {high} with it");
}

/// The two pictures of a tree are not both there when it is seen from one side. Its shadow has to be there all the same.
pub fn with_its_shadow() {
    let [open, shaded] = in_the_open_and_shaded(1200.0, 0.0);
    assert!(
        shaded + 15 < open,
        "{open} in the sun and {shaded} behind the tree"
    );
}

/// The light that clouds send down is on grass in the open, and where the sun does not come it does not come either. This sun gives
/// nearly no light of its own, and the clouds eight times as much as is around.
pub fn under_clouds() {
    let [open, shaded] = in_the_open_and_shaded(0.01, 8.0);
    assert!(
        shaded + 15 < open,
        "{open} under the clouds and {shaded} behind the tree"
    );
}

/// How bright a tuft is with nothing before the sun, and how bright with a tree there. `above` is how much light the clouds send
/// down, for each part of that around.
fn in_the_open_and_shaded(illuminance: f32, above: f32) -> [u32; 2] {
    let mut meadow = Meadow::new();
    meadow.place().light.as_mut().unwrap().around *= 0.1;
    let send_down = move |mut values: ResMut<'_, ViewValues>| values.above = values.around * above;
    meadow.app.add_systems(Update, send_down.after(PartSystems));
    // The sun is on the right, so it sees the tree from another side than the camera.
    let to_sun = Vec3::new(1.0, 0.5, 0.3);
    let sun = DirectionalLight {
        illuminance,
        shadow_maps_enabled: true,
        ..DirectionalLight::default()
    };
    let way = Transform::from_translation(to_sun).looking_at(Vec3::ZERO, Vec3::Y);
    meadow.app.world_mut().spawn((sun, way));
    // 2.5 metres behind the tree as the sun sees it, and 1.2 metres to the side of the middle of its shadow.
    let card = Vec3::new(-2.5, -0.5, -8.0 - 2.5 * 0.3 + 1.2);
    meadow.grass(1, CARD, vec![tuft(card)]);
    // It is 7.55 metres away, where the picture reaches 3.13 metres to each side.
    let column = 13;
    let open = at(&meadow.picture(Vec3::ZERO), column, SIDE / 2)[0];
    meadow.tree(Rect::new(0.0, 0.0, 0.5, 1.0));
    let shaded = at(&meadow.picture(Vec3::ZERO), column, SIDE / 2)[0];
    [open, shaded].map(u32::from)
}
