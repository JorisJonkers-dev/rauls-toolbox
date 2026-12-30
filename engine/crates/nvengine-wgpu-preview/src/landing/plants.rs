// SPDX-License-Identifier: GPL-3.0-only

//! The grass beside the road and in the meadow between the two houses, and the bushes with leaves in it.
//!
//! In a game whoever lets the grass grow makes it as dense as the player chose. Nobody does that here, so [`Meadow::grass`]
//! gives as many tufts as the setting asks for. How far grass is seen is up to who draws it.

use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_3, TAU};

use bevy::image::{ImageAddressMode, ImageSampler};
use bevy::math::{Quat, Rect, Vec2, Vec3};
use nvengine_assets::{Edges, TextureKind};
use nvengine_render::CellId;
use nvengine_render::place::{
    GrassId, GrassState, Shared, TreeState, TreesId, TreesState, TuftState,
};

use super::paint::{Tone, between, chance, rough, texture, times};
use super::shape::Shape;
use super::textures::Textures;
use super::{CUT, Piece, file, height, id, on, smooth};

/// The names of the model and of the two pictures.
pub const TUFT: &str = "tuft";
const BLADES: &str = "blades";
pub const LEAVES: &str = "leaves";

/// How dense the grass is at most, in percent of what is usual here. The setting goes no further.
const DENSEST: u8 = 200;
/// How far one tuft is from the next one where it is that dense, in metres.
const APART: f32 = 0.46;
/// The tufts lie in a grid with so many rows and columns, whose middle row is this far south.
const ROWS: i32 = 350;
const COLUMNS: i32 = 176;
const MIDDLE: f32 = -24.0;

/// The bushes: where each stands, and how many times as large as usual it is.
const BUSHES: [[f32; 3]; 11] = [
    [-7.6, -5.2, 1.0],
    [-8.4, 3.6, 0.8],
    [-14.5, -1.6, 1.25],
    [-20.5, 5.4, 1.1],
    [-24.5, -5.0, 1.4],
    [-33.0, 1.5, 1.3],
    [8.6, 9.5, 0.9],
    [9.8, 21.0, 1.2],
    [-7.8, 33.0, 1.1],
    [8.2, -44.0, 1.2],
    [-9.4, -62.0, 1.3],
];

/// Everything that grows here and moves in the wind.
#[derive(Debug, Default)]
pub struct Meadow {
    /// Each tuft with the lowest density at which it is there, in percent.
    tufts: Vec<(f32, TuftState)>,
    pub bushes: BTreeMap<TreesId, TreesState>,
}

/// How much of the ground there is under grass, from 0 to 1. None grows on the road, where people walk, below a house and in the
/// water, and there is less of it the farther away from the road one is.
fn covered(x: f32, z: f32) -> f32 {
    let is_walked_on = x > 0.0 && (-22.0..6.0).contains(&z);
    let edge = if is_walked_on { 9.6 } else { 4.8 };
    let verge = smooth(edge, edge + 1.8, x.abs()) * (1.0 - smooth(13.0, 25.0, x.abs()));
    let between_the_houses = smooth(-12.0, -8.0, z) * (1.0 - smooth(6.0, 10.0, z));
    let meadow = smooth(4.8, 6.6, -x) * (1.0 - smooth(27.0, 40.0, -x)) * between_the_houses;
    // It is thin in some places, but nowhere bare.
    let waves =
        (x * 0.31 + (z * 0.17).sin() * 1.9).sin() * (z * 0.23 + (x * 0.11).cos() * 2.3).sin();
    let is_dry = height(x, z) > -0.9;
    let share = verge.max(meadow) * (0.72 + 0.4 * waves).clamp(0.3, 1.0);
    if is_dry && super::is_free(x, z) {
        share
    } else {
        0.0
    }
}

impl Meadow {
    /// Lets it grow. A tuft stands in each square of a grid, and never in its middle.
    pub fn new() -> Self {
        let squares = (0..ROWS).flat_map(|row| (0..COLUMNS).map(move |column| [column, row]));
        let tufts = squares.filter_map(|[column, row]| {
            let own = |seed: u32| chance(column, row, seed);
            #[allow(clippy::cast_precision_loss, reason = "there are some hundred squares")]
            let at = |square: i32, all: i32, seed: u32| {
                (square as f32 - all as f32 / 2.0 + own(seed)) * APART
            };
            let [x, z] = [at(column, COLUMNS, 201), at(row, ROWS, 202) + MIDDLE];
            if own(203) >= covered(x, z) {
                return None;
            }
            let green = own(207);
            let tuft = TuftState {
                place: on(x, z),
                rotation: Quat::from_rotation_y(own(205) * TAU),
                width: 0.8 + 0.5 * own(206),
                height: 0.65 + 0.7 * own(208) * own(209),
                colour: Vec3::new(0.86 + 0.24 * green, 0.92 + 0.1 * green, 0.9 - 0.2 * green),
            };
            Some((own(204) * f32::from(DENSEST), tuft))
        });
        let bush = |[x, z, large]: [f32; 3]| TreeState {
            place: Vec3::new(x, height(x, z) - 0.05, z),
            size: Vec2::new(2.3, 1.75) * large,
            part: Rect::new(0.0, 0.0, 1.0, 1.0),
        };
        let bushes = TreesState {
            picture: file(LEAVES).into(),
            bright: 1.0,
            trees: BUSHES.map(bush).to_vec().into(),
        };
        let kind = TreesId {
            cell: CellId(id(0x3000)),
            kind: id(0x3001),
        };
        Self {
            tufts: tufts.collect(),
            bushes: BTreeMap::from([(kind, bushes)]),
        }
    }

    /// The grass at this density, in percent. Denser grass has all tufts of the thinner one.
    pub fn grass(&self, density: i64) -> BTreeMap<GrassId, GrassState> {
        let density = f32::from(u8::try_from(density.clamp(0, 200)).unwrap_or(DENSEST));
        let tufts = self.tufts.iter().filter(|(from, _)| *from < density);
        let tufts: Vec<_> = tufts.map(|(_, tuft)| *tuft).collect();
        if tufts.is_empty() {
            return BTreeMap::new();
        }
        let kind = GrassId {
            cell: CellId(id(0x3000)),
            kind: id(0x3002),
        };
        let grass = GrassState {
            model: super::model(TUFT),
            period: 3.0,
            tufts: Shared::from(tufts),
        };
        BTreeMap::from([(kind, grass)])
    }
}

/// A tuft: three crossed pictures of its blades.
pub fn tuft() -> Vec<Piece> {
    let mut blades = Shape::default();
    for turn in 0..3u8 {
        let turned = Quat::from_rotation_y(f32::from(turn) * FRAC_PI_3);
        let corner = |x: f32, y: f32| turned * Vec3::new(x, y, 0.0);
        blades.whole([
            corner(-0.36, -0.03),
            corner(0.36, -0.03),
            corner(0.36, 0.5),
            corner(-0.36, 0.5),
        ]);
    }
    vec![(blades, BLADES, CUT)]
}

/// The pictures of a tuft and of a bush.
pub fn pictures() -> Textures {
    let to_its_edges = TextureKind::colours(Edges {
        across: false,
        down: false,
    });
    let mut leaves = texture(true, leaves);
    if let ImageSampler::Descriptor(sampler) = &mut leaves.sampler {
        sampler.address_mode_u = ImageAddressMode::ClampToEdge;
        sampler.address_mode_v = ImageAddressMode::ClampToEdge;
    }
    vec![
        (BLADES, TextureKind::Colour, texture(true, blades())),
        (LEAVES, to_its_edges, leaves),
    ]
}

/// One blade of a tuft: where it comes out of the ground, how far its tip leans, how high and how wide it is, and its own tone.
struct Blade {
    foot: f32,
    lean: f32,
    high: f32,
    wide: f32,
    tone: Tone,
}

/// The blades of a tuft, which bend to the outside and get thinner to their tips.
fn blades() -> impl Fn([f32; 2]) -> [f32; 4] {
    const DRY: Tone = [0.71, 0.63, 0.38];
    const GREEN: Tone = [0.42, 0.47, 0.21];
    let all: Vec<_> = (0..54)
        .map(|number| {
            let own = |seed: u32| chance(number, 0, seed);
            let foot = own(211) - 0.5;
            Blade {
                foot: 0.5 + foot * 0.46,
                lean: foot * 0.36 + (own(212) - 0.5) * 0.18,
                high: 0.5 + 0.48 * own(213),
                wide: 0.011 + 0.008 * own(214),
                tone: between(GREEN, DRY, own(215) * own(216) * 1.7),
            }
        })
        .collect();
    move |[u, v]| {
        let up = 1.0 - v;
        // The last one stands before the others.
        let on = all.iter().rev().find_map(|blade| {
            let along = up / blade.high;
            let middle = blade.foot + blade.lean * along * along;
            let half = blade.wide * (1.0 - along).max(0.0).sqrt();
            ((u - middle).abs() < half).then(|| times(blade.tone, 0.6 + 0.5 * along))
        });
        // What is between them has their colour too, because the smaller sizes mix both.
        let ([r, g, b], alpha) = on.map_or_else(
            || (times(between(GREEN, DRY, 0.4), 0.6 + 0.5 * up), 0.0),
            |tone| (tone, 1.0),
        );
        [r, g, b, alpha]
    }
}

/// The round parts of the crown of a bush: the middle of each and how far it reaches.
const CROWN: [[f32; 3]; 5] = [
    [0.50, 0.34, 0.31],
    [0.27, 0.52, 0.23],
    [0.74, 0.50, 0.24],
    [0.38, 0.70, 0.19],
    [0.64, 0.71, 0.19],
];

/// How deep in the crown a place is. Below 0 it is outside.
fn deep([u, v]: [f32; 2]) -> f32 {
    let of_one = |[x, y, reach]: [f32; 3]| 1.0 - (u - x).hypot(v - y) / reach;
    CROWN.map(of_one).into_iter().fold(f32::MIN, f32::max)
}

/// A bush with small leaves: stems that go to each part of its crown, and two layers of leaves.
fn leaves(at: [f32; 2]) -> [f32; 4] {
    const LEAF: Tone = [0.42, 0.49, 0.25];
    const PALE: Tone = [0.61, 0.64, 0.38];
    /// So many leaves are side by side.
    const BESIDE: i32 = 26;
    let [u, v] = at;
    let mut found: Option<(f32, Tone)> = None;
    for seed in [220, 230] {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "there are few squares, and each has one leaf"
        )]
        let square = at.map(|part| (part * 26.0).floor() as i32);
        for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
            let [x, y] = [square[0] + dx, square[1] + dy];
            if !(0..BESIDE).contains(&x) || !(0..BESIDE).contains(&y) {
                continue;
            }
            let own = |more: u32| chance(x, y, seed + more);
            #[allow(clippy::cast_precision_loss, reason = "there are few squares")]
            let middle = [
                (x as f32 + own(0)) / BESIDE as f32,
                (y as f32 + own(1)) / BESIDE as f32,
            ];
            if deep(middle) < 0.12 * own(2) || own(3) < 0.14 {
                continue;
            }
            let (sine, cosine) = (own(4) * TAU).sin_cos();
            let [right, down] = [u - middle[0], v - middle[1]];
            let along = (right * cosine + down * sine) / 0.034;
            let across = (down * cosine - right * sine) / 0.017;
            // The one with the highest number lies before the others.
            let front = own(5);
            if along.hypot(across) < 1.0 && found.is_none_or(|(before, _)| before < front) {
                let rib = 0.86 + 0.14 * (across.abs() * 6.0).min(1.0);
                let light = (1.12 - 0.5 * v) * (0.8 + 0.3 * front) * rib;
                found = Some((front, times(between(LEAF, PALE, own(6)), light)));
            }
        }
    }
    if let Some((_, [r, g, b])) = found {
        return [r, g, b, 1.0];
    }
    // From the foot to the middle of each part, in a bow.
    let on_a_stem = CROWN.iter().any(|[x, y, _]| {
        let up = (1.0 - v) / (1.0 - y);
        let middle = 0.5 + (x - 0.5) * up.powf(0.7) + 0.01 * (rough(at, 5, 240) - 0.5);
        up < 1.0 && (u - middle).abs() < 0.011 - 0.006 * up
    });
    if on_a_stem {
        return [0.40, 0.33, 0.24, 1.0];
    }
    let [r, g, b] = times(between(LEAF, PALE, 0.4), 1.05 - 0.5 * v);
    [r, g, b, 0.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denser_grass_has_all_tufts_of_the_thinner_one_and_none_grows_where_something_is() {
        let meadow = Meadow::new();
        let tufts = |density: i64| {
            let grass = meadow.grass(density);
            grass
                .values()
                .flat_map(|one| one.tufts.to_vec())
                .collect::<Vec<_>>()
        };
        let [none, usual, most] = [0, 100, 200].map(tufts);
        assert!(none.is_empty() && usual.len() > 1000 && most.len() > usual.len() * 3 / 2);
        let mut left = most.iter();
        assert!(usual.iter().all(|tuft| left.any(|other| other == tuft)));
        for TuftState { place, .. } in &most {
            assert!(
                place.x.abs() > 4.0 && super::super::is_free(place.x, place.z),
                "{place}"
            );
        }
    }
}
