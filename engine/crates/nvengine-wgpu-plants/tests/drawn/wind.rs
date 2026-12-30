// SPDX-License-Identifier: GPL-3.0-only

//! Grass in the wind.

use std::time::Duration;

use bevy::core_pipeline::prepass::{DepthPrepass, MotionVectorPrepass};
use bevy::math::{Vec2, Vec3};
use bevy::render::view::Msaa;
use nvengine_wgpu_seam::alone::SIDE;

use super::meadow::{CARD, HOLES, Meadow, seen, tuft};

const FROM: Vec3 = Vec3::new(0.0, 0.5, 0.0);

/// The first and the last column of each row in which something is seen, from the top.
fn rows(picture: &[[u8; 4]]) -> Vec<[u32; 2]> {
    let rows = picture.chunks(SIDE as usize);
    let ends = rows.map(seen_in);
    ends.flatten().collect()
}

fn seen_in(row: &[[u8; 4]]) -> Option<[u32; 2]> {
    let there = (0..).zip(row).filter(|(_, pixel)| pixel[..3] != [0, 0, 0]);
    let columns = there.map(|(column, _)| column);
    Some([columns.clone().min()?, columns.max()?])
}

pub fn bends() {
    let mut meadow = Meadow::new();
    meadow.grass(1, CARD, vec![tuft(Vec3::new(0.0, 0.0, -2.5))]);
    let still = rows(&meadow.picture(FROM));
    let mut lean = |strength: f32| {
        meadow.blow(Vec2::X, strength, Duration::from_millis(500));
        let rows = rows(&meadow.picture(FROM));
        // How far the tip is to the right of the foot, in half columns, and how many rows there are. The upper edge flutters by a
        // pixel, so the middle of the tip is that of a row a little below it.
        let (tip, foot) = (rows[3], rows[rows.len() - 1]);
        let middle = |[first, last]: [u32; 2]| first + last;
        (middle(tip).saturating_sub(middle(foot)), rows.len(), foot)
    };
    let foot = still[still.len() - 1];
    assert_eq!(still[0], foot, "in still air they are upright");
    let (weak, strong) = (lean(0.4), lean(1.0));
    assert!(weak.0 >= 4 && strong.0 > weak.0, "{weak:?} {strong:?}");
    // What leans keeps its length, so its tip comes down. Its foot stays.
    assert!(
        strong.1 < still.len(),
        "{} rows of {}",
        strong.1,
        still.len()
    );
    for (_, _, found) in [weak, strong] {
        let far = found[0].abs_diff(foot[0]).max(found[1].abs_diff(foot[1]));
        assert!(far <= 1, "the foot is at {found:?} and not at {foot:?}");
    }
}

pub fn is_still() {
    let mut meadow = Meadow::new();
    meadow.grass(1, CARD, vec![tuft(Vec3::new(0.0, 0.0, -2.5))]);
    let before = meadow.picture(FROM);
    // The weather has a wind with no strength, and time goes by.
    meadow.blow(Vec2::X, 0.0, Duration::from_millis(1300));
    assert!(meadow.picture(FROM) == before, "it moved without wind");
    // In a wind it is somewhere else a moment later.
    meadow.blow(Vec2::X, 0.7, Duration::from_millis(1400));
    let first = meadow.picture(FROM);
    meadow.blow(Vec2::X, 0.7, Duration::from_millis(1900));
    assert!(first != before && meadow.picture(FROM) != first);
}

/// Then all plants are drawn once before their colours, by another shader. Both have to put them at the same places, and in the same
/// samples of a pixel when it has several.
pub fn with_movements() {
    let mut meadow = Meadow::new();
    let camera = meadow.camera();
    let tufts = (0..40_u8).map(|n| tuft(Vec3::new(f32::from(n) * 0.1 - 2.0, 0.0, -4.0)));
    meadow.grass(1, HOLES, tufts.collect());
    meadow.tree(bevy::math::Rect::new(0.0, 0.0, 0.5, 1.0));
    meadow.blow(Vec2::new(0.6, 0.8), 0.8, Duration::from_millis(700));
    for samples in [Msaa::Off, Msaa::Sample4] {
        let [plain, with] = [false, true].map(|wants| {
            let mut camera = meadow.app.world_mut().entity_mut(camera);
            camera.insert(samples);
            if wants {
                camera.insert((DepthPrepass, MotionVectorPrepass));
            } else {
                camera.remove::<(DepthPrepass, MotionVectorPrepass)>();
            }
            meadow.picture(FROM)
        });
        assert!(seen(&plain).is_some());
        assert!(
            plain == with,
            "the pictures are not the same with {samples:?}"
        );
    }
}
