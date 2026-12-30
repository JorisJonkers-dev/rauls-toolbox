// SPDX-License-Identifier: GPL-3.0-only

//! [`Luck`]: the random numbers of a person.

use nvbase_digest::Sha256Hasher;

/// Random numbers that follow from the tick, the person and what he does, as those of a conversation in `nvsim-dialogue`
/// do. Every machine draws the same, and so does a game that was saved: there is nothing to keep.
#[derive(Debug, Clone)]
pub struct Luck {
    from: [u64; 3],
    count: u64,
}

impl Luck {
    /// The numbers that follow from these three.
    #[must_use]
    pub const fn new(from: [u64; 3]) -> Self {
        Self { from, count: 0 }
    }

    /// The next one.
    pub fn draw(&mut self) -> u32 {
        let mut hasher = Sha256Hasher::new();
        for number in self.from.iter().chain([&self.count]) {
            hasher.update(&number.to_le_bytes());
        }
        self.count += 1;
        let [a, b, c, d, ..] = *hasher.finish().as_bytes();
        u32::from_le_bytes([a, b, c, d])
    }

    /// The next one, less than `count`. Of 0 it is 0.
    pub fn below(&mut self, count: u32) -> u32 {
        // Both have 32 bits, so the product fits, and the upper half of it is less than `count`.
        let drawn = u64::from(self.draw()) * u64::from(count);
        u32::try_from(drawn >> 32).unwrap_or_default()
    }

    /// The next one from 0 to nearly 1.
    pub fn share(&mut self) -> f64 {
        f64::from(self.draw()) / 4_294_967_296.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_three_numbers_give_the_same_row_and_others_another() {
        let row = |from| {
            let mut luck = Luck::new(from);
            [(); 4].map(|()| luck.draw())
        };
        assert_eq!(row([1, 2, 3]), row([1, 2, 3]));
        for other in [[2, 2, 3], [1, 3, 3], [1, 2, 4]] {
            assert_ne!(row([1, 2, 3]), row(other));
        }
        let [a, b, ..] = row([1, 2, 3]);
        assert_ne!(a, b);
    }

    #[test]
    fn a_number_is_below_its_bound_and_every_one_comes() {
        let mut luck = Luck::new([0; 3]);
        let mut counts = [0; 5];
        for _ in 0..1000 {
            counts[luck.below(5) as usize] += 1;
            assert!((0.0..1.0).contains(&luck.share()));
        }
        assert!(counts.iter().all(|count| *count > 150), "{counts:?}");
        assert_eq!(luck.below(0), 0);
    }
}
