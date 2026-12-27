// SPDX-License-Identifier: GPL-3.0-only

use nvsim_world::Ground;

use super::testing::{Land, LandSpec, flat, kind};
use super::*;
use crate::plants::testing::{Data, grass, texture};

/// So many tufts at least stand on so many percent of the spots of a cell, and not more than so many.
#[track_caller]
fn stands_on(tufts: Option<&Vec<Tuft>>, percent: std::ops::RangeInclusive<usize>) {
    let count = tufts.map_or(0, Vec::len);
    let of = 64 * 64;
    assert!(percent.contains(&(count * 100 / of)), "{count} of {of}");
}

/// Four textures on a hill: one with grass, one with another grass, one without any, and rock where it is steep.
#[test]
fn on_a_hill_grass_stands_where_its_texture_lies_and_nowhere_else() {
    #[expect(clippy::cast_precision_loss, reason = "there are 33 points")]
    let steep = |x: usize, _: usize| if x > 24 { (x - 24) as f32 * 160.0 } else { 0.0 };
    let hill = LandSpec {
        height: &steep,
        base: [0x11, 0x11, 0x12, 0x12],
        layers: &[
            // It covers the ground from the points 12 on to 16, all the way to the north.
            (0x13, &|x, _| f32::from(u8::from((12..=16).contains(&x)))),
            (0x14, &|x, _| f32::from(u8::from(x > 28))),
        ],
    };
    let gentle = Data {
        slopes: [0, 30],
        ..Data::default()
    };
    let land = Land::new(
        &[
            grass(1, gentle),
            grass(2, gentle),
            texture(0x11, &[1]),
            texture(0x12, &[2]),
            texture(0x13, &[]),
            texture(0x14, &[1, 2]),
        ],
        &[([0, 0], hill)],
    );
    let grown = land.grass([0, 0], None, 1.0);
    let [south, north] = [&grown[&1], &grown[&2]];
    assert!(south.iter().all(|tuft| tuft.place[1] < 2048.0));
    assert!(north.iter().all(|tuft| tuft.place[1] >= 2048.0));
    for tuft in south.iter().chain(north) {
        let x = tuft.place[0] / Ground::STEP;
        assert!(
            !(12.0..16.0).contains(&x),
            "something grows on the third texture"
        );
        // The slope is 51 degrees from the point 24 on, and no grass wants that, whatever covers it.
        assert!(x < 24.0, "something grows where it is steep");
    }
    // It grows right up to where the ground gets steep.
    let last = south.iter().map(|tuft| tuft.place[0] / Ground::STEP);
    assert!(last.fold(0.0, f32::max) > 23.5);
}

#[test]
fn the_slope_counts_from_the_least_to_the_most_degree() {
    #[expect(clippy::cast_precision_loss, reason = "there are 33 points")]
    let slope = |x: usize, _: usize| x as f32 * 72.0;
    // 72 up on 128 is 29.4 degrees.
    let land = |slopes| {
        let hill = LandSpec {
            height: &slope,
            ..flat(0x11)
        };
        let data = Data {
            slopes,
            ..Data::default()
        };
        let land = Land::new(&[grass(1, data), texture(0x11, &[1])], &[([0, 0], hill)]);
        land.grass([0, 0], None, 1.0).len()
    };
    assert_eq!(
        [[0, 29], [0, 30], [29, 90], [30, 90]].map(land),
        [0, 1, 1, 0]
    );
}

#[test]
fn near_water_grass_keeps_to_its_rule() {
    #[expect(clippy::cast_precision_loss, reason = "there are 33 points")]
    let bank = |x: usize, _: usize| x as f32 * 16.0;
    // The ground goes from 0 up to 512, and the water stands at 256.
    let heights = |number, water| {
        let hill = LandSpec {
            height: &bank,
            ..flat(0x11)
        };
        let data = Data {
            water: (100, number),
            ..Data::default()
        };
        let land = Land::new(&[grass(1, data), texture(0x11, &[1])], &[([0, 0], hill)]);
        let grown = land.grass([0, 0], water, 1.0);
        let heights = grown.values().flatten().map(|tuft| tuft.place[2]);
        let heights: Vec<f32> = heights.collect();
        let least = heights.iter().copied().fold(f32::INFINITY, f32::min);
        let most = heights.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let middle = heights.iter().any(|height| (height - 256.0).abs() < 90.0);
        // To the next five, because no tuft stands at the very edge.
        #[expect(clippy::cast_possible_truncation, reason = "the numbers are small")]
        let to_five = |height: f32| (height / 5.0).round() as i32 * 5;
        (!heights.is_empty()).then(|| (to_five(least), to_five(most), middle))
    };
    let with_water = |number| heights(number, Some(256.0));
    assert_eq!(with_water(0), Some((355, 510, false)));
    assert_eq!(with_water(1), Some((255, 355, true)));
    assert_eq!(with_water(2), Some((0, 155, false)));
    assert_eq!(with_water(3), Some((155, 255, true)));
    assert_eq!(with_water(4), Some((0, 510, false)));
    assert_eq!(with_water(5), Some((155, 355, true)));
    assert_eq!(with_water(6), Some((0, 355, true)));
    assert_eq!(with_water(7), Some((155, 510, true)));
    // A cell without water is far above any.
    let grows = |number| heights(number, None).is_some();
    let dry = [true, false, false, false, true, false, false, true];
    assert_eq!([0, 1, 2, 3, 4, 5, 6, 7].map(grows), dry);
}

/// Neighbours do not ask each other, so each tuft has to stand in one of them and in no other.
#[test]
fn two_cells_beside_each_other_have_no_seam() {
    let data = Data {
        ranges: [200.0, 0.5, 0.5],
        ..Data::default()
    };
    let records = [grass(1, data), texture(0x11, &[1])];
    let land = Land::new(&records, &[([-1, 2], flat(0x11)), ([0, 2], flat(0x11))]);
    let grown = [[-1, 2], [0, 2]].map(|grid| land.grass(grid, None, 1.0).remove(&1).unwrap());
    let [west, east] = &grown;
    assert!(
        west.iter()
            .all(|tuft| (-4096.0..0.0).contains(&tuft.place[0]))
    );
    assert!(
        east.iter()
            .all(|tuft| (0.0..4096.0).contains(&tuft.place[0]))
    );
    let all = || west.iter().chain(east);
    assert!(all().all(|tuft| (8192.0..12288.0).contains(&tuft.place[1])));
    // In a strip of the width of a spot on each side of the border stand as many as in any other strip.
    let strips = (-8..8).map(|strip| {
        let from = f32::from(i8::try_from(strip).unwrap()) * 2.0 * SPOT;
        let is_in = |tuft: &&Tuft| (from..from + 2.0 * SPOT).contains(&tuft.place[0]);
        all().filter(is_in).count()
    });
    let strips: Vec<usize> = strips.collect();
    // 128 are expected in each.
    assert!(
        strips.iter().all(|count| (90..170).contains(count)),
        "{strips:?}"
    );
}

#[test]
fn the_same_cell_grows_the_same_grass_and_another_one_other_grass() {
    let data = Data {
        density: 50,
        ranges: [60.0, 0.5, 0.5],
        ..Data::default()
    };
    let records = [grass(1, data), grass(2, data), texture(0x11, &[1, 2])];
    let land = Land::new(&records, &[([3, 4], flat(0x11)), ([4, 4], flat(0x11))]);
    let once = land.grass([3, 4], None, 1.0);
    assert_eq!(once, land.grass([3, 4], None, 1.0));
    stands_on(once.get(&1), 47..=53);
    // Where one of them stands says nothing about the other one.
    let place =
        |tuft: &Tuft, corner: f32| [tuft.place[0] - corner, tuft.place[1]].map(f32::to_bits);
    let places = |tufts: &[Tuft], corner| -> Vec<_> {
        tufts.iter().map(|tuft| place(tuft, corner)).collect()
    };
    let first = places(&once[&1], 3.0 * 4096.0);
    assert!(
        !places(&once[&2], 3.0 * 4096.0)
            .iter()
            .any(|one| first.contains(one))
    );
    let beside = land.grass([4, 4], None, 1.0);
    assert!(
        !places(&beside[&1], 4.0 * 4096.0)
            .iter()
            .any(|one| first.contains(one))
    );
}

/// The machines of a session show the same grass, and the tests run on three systems.
#[test]
fn a_cell_has_the_same_grass_on_every_system() {
    #[expect(clippy::cast_precision_loss, reason = "there are 33 points")]
    let hill = |x: usize, y: usize| ((x * x + 3 * y) % 7) as f32 * 8.0;
    let data = Data {
        density: 70,
        slopes: [0, 25],
        ranges: [48.0, 0.3, 0.4],
        flags: 6,
        ..Data::default()
    };
    let spec = LandSpec {
        height: &hill,
        ..flat(0x11)
    };
    let land = Land::new(&[grass(1, data), texture(0x11, &[1])], &[([-2, 5], spec)]);
    let tufts = &land.grass([-2, 5], None, 1.0)[&1];
    let numbers = tufts.iter().flat_map(|tuft| {
        let Tuft {
            place,
            up,
            turn,
            width,
            height,
            ground,
            light,
        } = *tuft;
        let alone = [turn, width, height, light];
        [place, up, ground].concat().into_iter().chain(alone)
    });
    let sum = numbers.fold(0_u64, |sum, number| stir(sum ^ u64::from(number.to_bits())));
    assert_eq!((tufts.len(), sum), (2899, 14_968_831_775_129_471_489));
}

#[test]
fn with_less_density_the_tufts_that_are_left_stay_where_they_were() {
    let data = Data {
        ranges: [40.0, 0.5, 0.0],
        ..Data::default()
    };
    let land = Land::new(
        &[grass(1, data), texture(0x11, &[1])],
        &[([0, 0], flat(0x11))],
    );
    let of = |density| {
        land.grass([0, 0], None, density)
            .remove(&1)
            .unwrap_or_default()
    };
    let [half, usual, double] = [0.5, 1.0, 2.0].map(of);
    for (some, percent) in [(&half, 45..=55), (&usual, 98..=102), (&double, 197..=203)] {
        stands_on(Some(some), percent);
    }
    let holds = |all: &[Tuft], some: &[Tuft]| some.iter().all(|tuft| all.contains(tuft));
    assert!(holds(&usual, &half) && holds(&double, &usual));
    assert_eq!(of(0.0), []);
}

#[test]
fn grass_gets_thinner_where_its_texture_fades() {
    #[expect(clippy::cast_precision_loss, reason = "there are 33 points")]
    let fades = |x: usize, _: usize| x as f32 / 32.0;
    let spec = LandSpec {
        layers: &[(0x12, &fades)],
        ..flat(0x11)
    };
    let land = Land::new(
        &[
            grass(1, Data::default()),
            grass(2, Data::default()),
            texture(0x11, &[1]),
            texture(0x12, &[2]),
        ],
        &[([0, 0], spec)],
    );
    let grown = land.grass([0, 0], None, 1.0);
    let quarter = |kind, number: f32| {
        let from = number * 1024.0;
        let is_in = |tuft: &&Tuft| (from..from + 1024.0).contains(&tuft.place[0]);
        // One in a hundred of the 1024 spots there.
        grown[&kind].iter().filter(is_in).count() * 100 / 1024
    };
    let new = [0.0, 1.0, 2.0, 3.0].map(|number| quarter(2, number));
    let old = [0.0, 1.0, 2.0, 3.0].map(|number| quarter(1, number));
    for (percent, expected) in new
        .into_iter()
        .chain(old)
        .zip([12, 37, 62, 87, 87, 62, 37, 12])
    {
        assert!(percent.abs_diff(expected) <= 6, "{new:?} {old:?}");
    }
}

#[test]
fn a_tuft_stands_on_the_ground_and_as_its_record_says() {
    #[expect(clippy::cast_precision_loss, reason = "there are 33 points")]
    let hill = |x: usize, y: usize| (x * 24 + y * 16) as f32;
    let data = Data {
        ranges: [0.0, 0.5, 0.25],
        ..Data::default()
    };
    let with = |flags| {
        let spec = LandSpec {
            height: &hill,
            ..flat(0x11)
        };
        let data = Data { flags, ..data };
        let land = Land::new(&[grass(1, data), texture(0x11, &[1])], &[([0, 0], spec)]);
        land.grass([0, 0], None, 1.0).remove(&1).unwrap()
    };
    let plain = with(0);
    for tuft in &plain {
        let [x, y, z] = tuft.place;
        assert!((z - (x * 24.0 + y * 16.0) / 128.0).abs() < 0.01);
        assert_eq!(
            (tuft.up, tuft.width.to_bits()),
            ([0.0, 0.0, 1.0], 1.0_f32.to_bits())
        );
        assert!((0.5..=1.5).contains(&tuft.height) && (0.75..=1.0).contains(&tuft.light));
        assert_eq!(tuft.ground, [1.0; 3]);
    }
    let differs = |number: fn(&Tuft) -> f32| {
        let all = plain.iter().map(number);
        all.clone().fold(0.0, f32::max) - all.fold(9.0, f32::min)
    };
    assert!(differs(|tuft| tuft.height) > 0.9 && differs(|tuft| tuft.turn) > 0.9);
    for tuft in with(6) {
        assert_eq!(tuft.width.to_bits(), tuft.height.to_bits());
        let [east, north, up] = tuft.up;
        assert!(
            (east / up + 24.0 / 128.0).abs() < 1e-5 && (north / up + 16.0 / 128.0).abs() < 1e-5
        );
    }
}

#[test]
fn a_grass_that_no_plugin_has_is_named() {
    let records = [grass(1, Data::default()), texture(0x11, &[1, 9])];
    let land = Land::new(&records, &[([0, 0], flat(0x11))]);
    let stores = land.stores();
    let grasses = Grasses::of(stores.forms());
    let missing: Vec<_> = grasses.missing().collect();
    assert_eq!(missing, [(kind(0x11), kind(9))]);
    assert_eq!(land.grass([0, 0], None, 1.0).len(), 1);
}

#[test]
fn the_slope_in_degrees_is_the_cosine() {
    for degrees in 0..=90 {
        let exact = f64::from(degrees).to_radians().cos();
        assert!(
            (f64::from(up_of(degrees)) - exact).abs() < 1e-6,
            "{degrees}"
        );
    }
    assert_eq!(up_of(200).to_bits(), up_of(90).to_bits());
}
