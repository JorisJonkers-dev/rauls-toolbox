// SPDX-License-Identifier: GPL-3.0-only

//! Grass in still air.

use bevy::math::{Quat, Vec3};
use bevy::render::view::Msaa;
use nvengine_render::place::TuftState;
use nvengine_settings::SettingValue;
use nvengine_wgpu_plants::{Field, GRASS_DISTANCE};
use nvengine_wgpu_seam::alone::SIDE;

use super::meadow::{CARD, HOLES, Meadow, at, seen, tuft};

/// A picture is as high as 0.83 metres that are one metre away.
const HIGH: f32 = 0.828_427;

/// The column or the row of something so many metres from the middle, when it is so far away.
fn pixel(metres: f32, away: f32) -> f32 {
    #[expect(clippy::cast_precision_loss, reason = "it is 128")]
    let side = SIDE as f32;
    side * (0.5 + metres / (HIGH * away))
}

#[track_caller]
fn assert_ends(found: [u32; 2], expected: [f32; 2]) {
    let found = found.map(|end| f64::from(end) + 0.5);
    let far = found
        .iter()
        .zip(expected)
        .map(|(end, to)| (end - f64::from(to)).abs());
    assert!(
        far.fold(0.0, f64::max) < 1.6,
        "{found:?} and not {expected:?}"
    );
}

pub fn where_it_is() {
    let mut meadow = Meadow::new();
    let from = Vec3::new(0.0, 0.5, 0.0);
    // Turned by a half, one and a half times as wide as in its file and twice as high.
    let one = TuftState {
        rotation: Quat::from_rotation_y(std::f32::consts::PI),
        width: 1.5,
        height: 2.0,
        colour: Vec3::new(1.0, 0.5, 0.0),
        ..tuft(Vec3::new(0.5, -0.5, -4.0))
    };
    meadow.grass(1, CARD, vec![one]);
    let picture = meadow.picture(from);
    let (across, down) = seen(&picture).expect("there is a tuft");
    assert_ends(across, [pixel(0.125, 4.0), pixel(0.875, 4.0)]);
    assert_ends(down, [pixel(-1.0, 4.0), pixel(1.0, 4.0)]);
    // It has the light around, by its colour.
    let [red, green, blue] = at(&picture, across[0] + 5, SIDE / 2);
    assert!(
        red > green && green > 100 && blue < 60,
        "{red} {green} {blue}"
    );
    // From behind it is the same tuft.
    let mut place = meadow.place();
    let state = place.grasses.values_mut().next().unwrap();
    state.tufts = nvengine_render::place::Shared(
        vec![TuftState {
            rotation: Quat::IDENTITY,
            ..one
        }]
        .into(),
    );
    let behind = meadow.picture(from);
    assert_eq!(seen(&behind), Some((across, down)));
}

pub fn with_holes() {
    let mut meadow = Meadow::new();
    let from = Vec3::new(0.0, 0.5, 0.0);
    meadow.grass(1, HOLES, vec![tuft(Vec3::new(0.0, 0.0, -3.0))]);
    let (_, down) = seen(&meadow.picture(from)).expect("the lower half is there");
    assert_ends(down, [pixel(0.0, 3.0), pixel(0.5, 3.0)]);
}

pub fn by_cells() {
    let mut meadow = Meadow::new();
    let from = Vec3::new(0.0, 0.5, 0.0);
    // Enough for the buffer to grow twice, all behind the camera but for one in front of it.
    let many = |x: f32| {
        let mut tufts: Vec<TuftState> = (0..5000_u16)
            .map(|n| {
                tuft(Vec3::new(
                    f32::from(n % 100) * 0.3,
                    0.0,
                    5.0 + f32::from(n / 100),
                ))
            })
            .collect();
        tufts.push(tuft(Vec3::new(x, 0.0, -4.0)));
        tufts
    };
    let columns = |meadow: &mut Meadow| {
        let picture = meadow.picture(from);
        let columns = [-1.0, 0.0, 1.0].map(|x| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a pixel"
            )]
            let column = pixel(x, 4.0) as u32;
            at(&picture, column, SIDE / 2) != [0; 3]
        });
        (columns, meadow.app.world().resource::<Field>().plants())
    };
    meadow.grass(1, CARD, many(-1.0));
    assert_eq!(columns(&mut meadow), ([true, false, false], 5001));
    meadow.grass(2, CARD, many(0.0));
    assert_eq!(columns(&mut meadow), ([true, true, false], 10_002));
    // One goes, and another one comes into its place in the buffer.
    let first = *meadow.place().grasses.keys().next().unwrap();
    meadow.place().grasses.remove(&first);
    assert_eq!(columns(&mut meadow), ([false, true, false], 5001));
    meadow.grass(3, CARD, many(1.0));
    assert_eq!(columns(&mut meadow), ([false, true, true], 10_002));
    meadow.place().grasses.clear();
    assert_eq!(columns(&mut meadow), ([false; 3], 0));
}

pub fn from_afar() {
    let mut meadow = Meadow::new();
    meadow.set(GRASS_DISTANCE.name(), SettingValue::Integer(40));
    // Ten rows across the whole picture, one tuft every 10 centimetres, so it is one wall from near.
    let rows = |away: f32| -> Vec<TuftState> {
        let row = |n: u16| (0..120_u16).map(move |x| [f32::from(x) * 0.1 - 6.0, f32::from(n)]);
        let places = (0..10).flat_map(row);
        places
            .map(|[x, n]| tuft(Vec3::new(x, 0.0, -away - n * 0.05)))
            .collect()
    };
    let mut share = |away: f32| {
        meadow.place().grasses.clear();
        meadow.grass(1, CARD, rows(away));
        let picture = meadow.picture(Vec3::new(0.0, 0.5, 0.0));
        let Some((across, down)) = seen(&picture) else {
            return 0;
        };
        let all = (across[1] - across[0] + 1) * (down[1] - down[0] + 1);
        let there = picture.iter().filter(|pixel| pixel[..3] != [0, 0, 0]);
        there.count() * 100 / all as usize
    };
    let shares = [6.0, 20.0, 32.0, 41.0].map(&mut share);
    assert!(shares[0] > 98, "{shares:?}");
    // The tufts that are left are wider, so half of them still hide most of what is behind them.
    assert!((40..=100).contains(&shares[1]), "{shares:?}");
    assert!(shares[2] < shares[1] && shares[2] > 0, "{shares:?}");
    assert_eq!(shares[3], 0);
    meadow.set(GRASS_DISTANCE.name(), SettingValue::Integer(0));
    meadow.place().grasses.clear();
    meadow.grass(1, CARD, rows(6.0));
    assert_eq!(seen(&meadow.picture(Vec3::new(0.0, 0.5, 0.0))), None);
}

pub fn without_a_model() {
    let mut meadow = Meadow::new();
    let from = Vec3::new(0.0, 0.5, 0.0);
    meadow.grass(
        1,
        "meshes\\made\\gone.nif",
        vec![tuft(Vec3::new(0.0, 0.0, -3.0))],
    );
    assert_eq!(seen(&meadow.picture(from)), None);
}

/// The card asks once for each pixel whether a picture has a hole there. So the edges of blades need more than MSAA alone.
pub fn with_samples() {
    let mut meadow = Meadow::new();
    let camera = meadow.camera();
    let leaning = TuftState {
        rotation: Quat::from_rotation_z(0.2),
        ..tuft(Vec3::new(0.0, -0.4, -1.5))
    };
    meadow.grass(1, HOLES, vec![leaning]);
    // How many pixels at the upper edge, which is cut out of the picture, are neither the card nor what is behind it.
    let mut soft = |samples: Msaa| {
        meadow.app.world_mut().entity_mut(camera).insert(samples);
        let picture = meadow.picture(Vec3::ZERO);
        let columns = SIDE / 2 - 6..SIDE / 2 + 6;
        let upper = columns.map(|column| {
            let reds = (0..SIDE).map(|row| at(&picture, column, row)[0]);
            let mut reds = reds.skip_while(|red| *red == 0);
            [reds.next().unwrap(), reds.nth(4).unwrap()]
        });
        upper
            .filter(|[edge, within]| u32::from(*edge) + 20 < u32::from(*within))
            .count()
    };
    assert_eq!(soft(Msaa::Off), 0);
    let with = soft(Msaa::Sample4);
    assert!(with >= 4, "only {with} of 12 columns have a soft edge");
}
