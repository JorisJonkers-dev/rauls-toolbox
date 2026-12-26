// SPDX-License-Identifier: GPL-3.0-only
//! Numbers that look like chance and are the same on every machine.

/// The next number of a row that starts from a seed.
#[derive(Debug, Clone)]
pub struct Chance(u64);

/// Mixes one more number into a seed.
pub const fn stir(seed: u64, with: u64) -> u64 {
    let mixed = (seed ^ with).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    mixed ^ (mixed >> 32)
}

impl Chance {
    /// The row of the thing with this number in the plant with this seed.
    pub const fn new(seed: u64, number: u64) -> Self {
        Self(stir(seed, number.wrapping_mul(0xd1b5_4a32_d192_ed03)))
    }

    fn bits(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        u32::try_from(mixed >> 32).unwrap_or(0)
    }

    /// From 0 to just below 1.
    pub fn share(&mut self) -> f64 {
        f64::from(self.bits()) / 4_294_967_296.0
    }

    /// From one number to another.
    pub fn between(&mut self, from: f64, to: f64) -> f64 {
        from + (to - from) * self.share()
    }

    /// One side or the other: -1 or 1.
    pub fn side(&mut self) -> f64 {
        if self.bits() & 1 == 0 { -1.0 } else { 1.0 }
    }
}

/// The numbers from -1 to 1 for the things 0, 1, 2 and so on, so that neighbours are far from each other and no two are close.
///
/// It is the golden section, in whole numbers.
pub fn spread(seed: u64, number: usize) -> f64 {
    let start = u32::try_from(seed >> 32).unwrap_or(0);
    let step = u32::try_from(number & 0xffff).unwrap_or(0);
    let at = start.wrapping_add(step.wrapping_mul(0x9e37_79b9));
    f64::from(at) / 2_147_483_648.0 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_spread_over_the_whole_range() {
        for seed in [0, 1 << 40, u64::MAX] {
            let mut all: Vec<f64> = (0..12).map(|number| spread(seed, number)).collect();
            assert!(all.windows(2).all(|two| (two[0] - two[1]).abs() > 0.7));
            all.sort_by(f64::total_cmp);
            assert!(all[0] < -0.6 && all[11] > 0.6);
            assert!(all.windows(2).all(|two| two[1] - two[0] > 0.08));
        }
    }

    #[test]
    fn chance_stays_in_its_range_and_differs_from_thing_to_thing() {
        let mut one = Chance::new(7, 0);
        let mut other = Chance::new(7, 1);
        let mut middle = 0.0;
        for _ in 0..1000 {
            let number = one.between(2.0, 4.0);
            assert!((2.0..4.0).contains(&number));
            assert!((number - other.between(2.0, 4.0)).abs() > 1e-9);
            middle += number / 1000.0;
        }
        assert!((middle - 3.0).abs() < 0.1, "{middle}");
        let sides: f64 = (0..1000).map(|_| one.side()).sum();
        assert!(sides.abs() < 100.0, "{sides}");
    }
}
