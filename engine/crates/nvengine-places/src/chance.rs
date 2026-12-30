// SPDX-License-Identifier: GPL-3.0-only

//! Numbers that nobody can foresee and that are the same on every machine.

/// A number from 0 to 1 from the upper bits, which are the best mixed ones.
pub fn unit(bits: u64) -> f32 {
    let bits = u16::try_from(bits >> 48).expect("sixteen bits are left");
    f32::from(bits) / f32::from(u16::MAX)
}

/// Makes numbers that lie side by side into numbers that have nothing in common: it multiplies by the golden ratio, as a whole
/// number of 64 bits, and folds the upper half on the lower one.
pub const fn mix(number: u64) -> u64 {
    const RATIO: u64 = 0x9e37_79b9_7f4a_7c15;
    let number = number.wrapping_add(1).wrapping_mul(RATIO);
    let number = (number ^ (number >> 32)).wrapping_mul(RATIO);
    let number = (number ^ (number >> 32)).wrapping_mul(RATIO);
    number ^ (number >> 32)
}
