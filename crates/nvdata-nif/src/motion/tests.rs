// SPDX-License-Identifier: GPL-3.0-only
//! Animations that are made here, with made-up names. The numbers that a curve has to give are worked out by hand.

use nvdata_testkit::{covers, ids};

use super::*;

mod files;
mod values;

fn key<const N: usize>(time: f32, value: [f32; N]) -> Key<N> {
    Key { time, value }
}

fn tbc_key<const N: usize>(
    time: f32,
    value: [f32; N],
    [tension, bias, continuity]: [f32; 3],
) -> TbcKey<N> {
    TbcKey {
        time,
        value,
        tension,
        bias,
        continuity,
    }
}

/// A turn about Z by these degrees.
fn about_z(degrees: f32) -> [f32; 4] {
    let half = (degrees / 2.0).to_radians();
    [half.cos(), 0.0, 0.0, half.sin()]
}
