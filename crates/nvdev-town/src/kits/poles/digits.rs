// SPDX-License-Identifier: GPL-3.0-only

//! The numbers on the plates of poles, as strips on the metal. A number is all that is ever written there.

use super::shape::{Corner, Point, cross, plus, point, times, triangle};
use crate::kit::Part;

/// The seven strips of a digit: its middle to the right and up, and half of its size, for a digit that is 1 wide and 2 high.
const STRIPS: [([f32; 2], [f32; 2]); 7] = [
    ([0.0, 0.9], [0.42, 0.1]),
    ([0.42, 0.45], [0.1, 0.45]),
    ([0.42, -0.45], [0.1, 0.45]),
    ([0.0, -0.9], [0.42, 0.1]),
    ([-0.42, -0.45], [0.1, 0.45]),
    ([-0.42, 0.45], [0.1, 0.45]),
    ([0.0, 0.0], [0.42, 0.1]),
];

/// Which strips each digit has, the first strip in the lowest bit.
const DIGITS: [u8; 10] = [
    0b011_1111, 0b000_0110, 0b101_1011, 0b100_1111, 0b110_0110, 0b110_1101, 0b111_1101, 0b000_0111,
    0b111_1111, 0b110_1111,
];

/// Writes the three last digits of a number below each other, each so high, around a point.
pub(super) fn down(part: &mut Part, number: u32, at: Point, right: Point, high: f32, out: Point) {
    let up = cross(out, right);
    let size = high * 0.42;
    for (row, digit) in [(1.0, number / 100), (0.0, number / 10), (-1.0, number)] {
        let bits = DIGITS[(digit % 10) as usize];
        let middle = plus(at, times(up, row * high * 1.12));
        for (n, ([x, y], [wide, tall])) in STRIPS.into_iter().enumerate() {
            if (bits >> n) & 1 == 0 {
                continue;
            }
            let corner = |a: f32, b: f32| {
                let on = [(x + a * wide) * size * 0.62, (y + b * tall) * size];
                Corner {
                    at: plus(middle, plus(times(right, on[0]), times(up, on[1]))),
                    normal: out,
                    on,
                    tint: [44, 42, 40, 255],
                }
            };
            let four = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
            let four = four.map(|(a, b)| point(part, corner(a, b)));
            triangle(part, [four[0], four[1], four[2]]);
            triangle(part, [four[0], four[2], four[3]]);
        }
    }
}
