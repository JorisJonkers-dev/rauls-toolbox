// SPDX-License-Identifier: GPL-3.0-only

//! Numbers that have the same bits on every system. The plain operations and the square root do, because IEEE 754 says
//! how they round. The sine, the powers and the logarithm of the standard library do not, so none of them is used.

/// A colour as a screen has it: red, green and blue from 0 to 1.
pub(crate) type Rgb = [f32; 3];

/// A colour as it is written in a picture.
pub(crate) const fn rgb(red: u8, green: u8, blue: u8) -> Rgb {
    [
        red as f32 / 255.0,
        green as f32 / 255.0,
        blue as f32 / 255.0,
    ]
}

/// From one number to another; 0 is the first and 1 the second.
pub(crate) fn mix(from: f32, to: f32, part: f32) -> f32 {
    from + (to - from) * part
}

/// From one colour to another; a part beyond 0 or 1 stays at that end.
pub(crate) fn blend(from: Rgb, to: Rgb, part: f32) -> Rgb {
    let part = part.clamp(0.0, 1.0);
    [0, 1, 2].map(|c| mix(from[c], to[c], part))
}

/// A colour with more or less light.
pub(crate) fn lit(colour: Rgb, light: f32) -> Rgb {
    colour.map(|part| part * light)
}

/// How bright a colour looks.
pub(crate) fn light_of([red, green, blue]: Rgb) -> f32 {
    0.30 * red + 0.59 * green + 0.11 * blue
}

/// A colour that lost so much of what makes it more than a grey.
pub(crate) fn faded(colour: Rgb, part: f32) -> Rgb {
    blend(colour, [light_of(colour); 3], part)
}

/// From 0 to 1 between the two, without a corner. The first may be the larger one, and then it goes down.
pub(crate) fn smooth(at: f32, from: f32, to: f32) -> f32 {
    let part = ((at - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// 1 at the middle, and 0 from so far away on.
pub(crate) fn bell(at: f32, middle: f32, reach: f32) -> f32 {
    1.0 - smooth((at - middle).abs(), 0.0, reach)
}

/// The sine of so many whole turns, by the series of Taylor.
pub(crate) fn wave(turns: f32) -> f32 {
    let turns = turns - turns.round();
    // The sine of a half goes up and down again, so a quarter is enough.
    let near = if turns.abs() > 0.25 {
        turns.signum() * 0.5 - turns
    } else {
        turns
    };
    let angle = near * std::f32::consts::TAU;
    let square = angle * angle;
    let rest = 1.0 - square / 42.0 * (1.0 - square / 72.0);
    angle * (1.0 - square / 6.0 * (1.0 - square / 20.0 * rest))
}

/// A number from 0 to 1 for a place on a grid. It looks like chance and is always the same.
pub(crate) fn chance(x: i32, y: i32, seed: u32) -> f32 {
    part_of(bits(x, y, seed))
}

/// Bits for a place on a grid, each as good as the others.
pub(crate) fn bits(x: i32, y: i32, seed: u32) -> u32 {
    let mut bits = x.cast_unsigned().wrapping_mul(0x9e37_79b1)
        ^ y.cast_unsigned().wrapping_mul(0x85eb_ca77)
        ^ seed.wrapping_mul(0xc2b2_ae3d);
    bits = (bits ^ (bits >> 15)).wrapping_mul(0x2c1b_3c6d);
    bits = (bits ^ (bits >> 12)).wrapping_mul(0x297a_2d39);
    bits ^ (bits >> 15)
}

/// The upper bits as a number from 0 to 1.
pub(crate) fn part_of(bits: u32) -> f32 {
    (bits >> 8) as f32 / 16_777_216.0
}

/// Numbers one after another that look like chance.
#[derive(Debug, Clone)]
pub(crate) struct Dice {
    seed: u32,
    thrown: i32,
}

impl Dice {
    pub(crate) fn new(seed: u32) -> Self {
        Self { seed, thrown: 0 }
    }

    /// The next one, from 0 to 1.
    pub(crate) fn part(&mut self) -> f32 {
        self.thrown += 1;
        chance(self.thrown, 77, self.seed)
    }

    /// The next one, between two numbers.
    pub(crate) fn between(&mut self, from: f32, to: f32) -> f32 {
        mix(from, to, self.part())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wave_is_the_sine() {
        for step in -300_i16..=300 {
            let turns = f32::from(step) / 100.0;
            let sine = (turns * std::f32::consts::TAU).sin();
            assert!((wave(turns) - sine).abs() < 3e-4, "{turns}");
        }
    }

    #[test]
    fn a_step_goes_up_or_down() {
        assert_eq!([smooth(0.0, 1.0, 3.0), smooth(4.0, 1.0, 3.0)], [0.0, 1.0]);
        assert_eq!([smooth(0.0, 3.0, 1.0), smooth(4.0, 3.0, 1.0)], [1.0, 0.0]);
        assert!((smooth(2.0, 1.0, 3.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn chance_is_spread_evenly() {
        let mut tenths = [0; 10];
        for x in 0..100 {
            for y in 0..100 {
                tenths[(chance(x, y, 5) * 10.0) as usize] += 1;
            }
        }
        assert!(tenths.iter().all(|count| (850..1150).contains(count)));
    }
}
