// SPDX-License-Identifier: GPL-3.0-only

//! The random numbers of this domain.

use nvbase_digest::Sha256;
use nvsim_core::{HashState, StateHash};

/// Which random number comes next. The numbers follow from the seed and from how many were drawn, through SHA-256, so
/// they are the same on every system.
///
/// The core of the simulation has no random numbers for all domains yet. When it has some, they take the place of this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Luck {
    /// What two games differ by.
    pub seed: u64,
    /// How many numbers were drawn.
    pub drawn: u64,
    /// The level that counts when a list is drawn from.
    pub level: u32,
}

/// The luck of a game that nobody gave a seed. The level is 1, the lowest of a player. `[hypothesis]`: which level
/// counts for the things of a container is not known, see the open questions of `specs/inventory/leveled-lists.md` and
/// the request `leveled-zone-level`. No domain knows the level of a player yet.
impl Default for Luck {
    fn default() -> Self {
        Self {
            seed: 0,
            drawn: 0,
            level: 1,
        }
    }
}

impl Luck {
    /// The next number that is below `end`, each with the same chance. For 0 it is 0.
    pub(crate) fn below(&mut self, end: u32) -> u32 {
        let mut place = [0; 16];
        place[..8].copy_from_slice(&self.seed.to_le_bytes());
        place[8..].copy_from_slice(&self.drawn.to_le_bytes());
        self.drawn = self.drawn.wrapping_add(1);
        let digest = Sha256::of(&place);
        let first = digest.as_bytes().first_chunk().copied();
        let number = u64::from_le_bytes(first.unwrap_or_default());
        // The part of `end` that the number is of the whole range. What it favours is less than one in 2^32.
        let part = (u128::from(number) * u128::from(end)) >> 64;
        u32::try_from(part).unwrap_or_default()
    }
}

impl HashState for Luck {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.seed);
        hash.put(&self.drawn);
        hash.put(&self.level);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers are written down here, so that a system that draws others is found. `sha256sum` gives them as well.
    #[test]
    fn a_seed_gives_the_same_numbers_on_every_system() {
        let mut luck = Luck::default();
        let numbers: Vec<_> = (0..8).map(|_| luck.below(100)).collect();
        assert_eq!(numbers, [83, 46, 87, 6, 21, 84, 35, 80]);
        assert_eq!(luck.drawn, 8);
    }

    #[test]
    fn every_number_below_the_end_comes_about_as_often() {
        let mut luck = Luck::default();
        let mut times = [0; 7];
        for _ in 0..7000 {
            times[luck.below(7) as usize] += 1;
        }
        assert!(
            times.iter().all(|times| (850..1150).contains(times)),
            "{times:?}"
        );
        assert_eq!((luck.below(1), luck.below(0)), (0, 0));
        luck.drawn = u64::MAX;
        luck.below(1);
        assert_eq!(luck.drawn, 0);
    }
}
