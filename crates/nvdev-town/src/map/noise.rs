// SPDX-License-Identifier: GPL-3.0-only

//! Numbers that look like chance and are the same on every system.

/// From 0 to 1 between the two, without a corner.
pub(crate) fn smooth(at: f32, from: f32, to: f32) -> f32 {
    let part = ((at - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// A number from 0 to 1 for a place on a grid.
pub(crate) fn chance(x: i32, y: i32, seed: u32) -> f32 {
    let mut bits = x.cast_unsigned().wrapping_mul(0x9e37_79b1)
        ^ y.cast_unsigned().wrapping_mul(0x85eb_ca77)
        ^ seed.wrapping_mul(0xc2b2_ae3d);
    bits = (bits ^ (bits >> 15)).wrapping_mul(0x2c1b_3c6d);
    bits = (bits ^ (bits >> 12)).wrapping_mul(0x297a_2d39);
    bits ^= bits >> 15;
    #[allow(clippy::cast_precision_loss, reason = "24 bits fit into a float")]
    let part = (bits >> 8) as f32 / 16_777_215.0;
    part
}

/// A number from 0 to 1 that goes up and down without a corner, about once in two units of the place.
pub(crate) fn noise([x, y]: [f32; 2], seed: u32) -> f32 {
    let [left, low] = [x.floor(), y.floor()];
    let [right, up] = [smooth(x - left, 0.0, 1.0), smooth(y - low, 0.0, 1.0)];
    #[allow(clippy::cast_possible_truncation, reason = "a place is small")]
    let [column, row] = [left as i32, low as i32];
    let at = |x: i32, y: i32| chance(column + x, row + y, seed);
    let below = at(0, 0) + (at(1, 0) - at(0, 0)) * right;
    let above = at(0, 1) + (at(1, 1) - at(0, 1)) * right;
    below + (above - below) * up
}

/// The same with smaller hills on the large ones, so many times.
pub(crate) fn hills(at: [f32; 2], times: u32, seed: u32) -> f32 {
    let (mut sum, mut all, mut size, mut part) = (0.0, 0.0, 1.0, 1.0);
    for time in 0..times {
        sum += part * noise(at.map(|n| n * size), seed + time * 101);
        all += part;
        size *= 2.03;
        part *= 0.5;
    }
    sum / all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_stays_between_0_and_1_and_differs_by_place_and_seed() {
        let all: Vec<f32> = (0..500_u16)
            .map(|n| noise([f32::from(n) * 0.37 - 90.0, f32::from(n) * -0.71], 3))
            .collect();
        assert!(all.iter().all(|n| (0.0..=1.0).contains(n)));
        let mean = all.iter().sum::<f32>() / 500.0;
        assert!((0.42..0.58).contains(&mean), "{mean}");
        assert!((chance(3, 4, 1) - chance(4, 3, 1)).abs() > 1e-3);
        assert!((chance(3, 4, 1) - chance(3, 4, 2)).abs() > 1e-3);
        assert!((0.0..=1.0).contains(&hills([4.3, -2.2], 4, 9)));
    }
}
