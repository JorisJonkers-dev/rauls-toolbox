// SPDX-License-Identifier: GPL-3.0-only

//! The aim: the size each texture in sight should hold, as a pure function of what is wanted and of the
//! limit in bytes.
//!
//! [`aim`] takes the textures in sight — each with the need that goes into it and the bytes of each of its
//! sizes — and a limit, and gives the level each should hold. No history goes into this function: given the
//! same needs and limit, the order the textures are given in cannot matter and nothing can swing. History
//! enters only through the needs, which are already banded — [`banded_need`](super::need::banded_need)
//! keeps the last need of each thing. Everyone begins at the smallest size; then the sizes
//! are raised one at a time, the texture with the largest lack first — the lack is the need divided by the
//! size it has, and equal lacks go by the number of the texture — as long as the next size fits into the
//! limit. A texture whose next size does not fit any more is finished and the others go on, and nobody gets
//! more than the smallest size that covers its need. With a heap the whole is O(n log n) for n textures
//! with a bounded number of sizes. When the smallest sizes alone are more than the limit, nobody is raised
//! and the shortfall is reported.
//!
//! The need that goes in is already banded ([`banded_need`](super::need::banded_need)): the band lives in
//! the need, not in this function, which stays pure.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::fmt;

/// The largest size a chain may have, in pixels across.
pub const MAX_SIZE: u32 = 1 << 24;

/// Which texture a size belongs to. The caller maps its own names to these numbers; their order is the
/// order of the plans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextureId(pub u32);

/// One size of a texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    /// Pixels across.
    pub size: u32,
    /// Bytes the size takes where it is held.
    pub bytes: u64,
}

/// Why a chain is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BadChain {
    /// No sizes at all.
    Empty,
    /// A size that is no power of two.
    Size(u32),
    /// A size above [`MAX_SIZE`].
    Large(u32),
    /// A size that is not half the one before it.
    Halving {
        /// The place of the size in the chain.
        at: usize,
        /// The size before it.
        before: u32,
        /// The size itself.
        size: u32,
    },
    /// A size that costs more bytes than the larger size before it.
    Bytes {
        /// The place of the size in the chain.
        at: usize,
        /// The bytes of the larger size before it.
        before: u64,
        /// The bytes the size itself costs.
        bytes: u64,
    },
}

impl fmt::Display for BadChain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("a chain has no sizes"),
            Self::Size(size) => write!(f, "a size of {size} is no power of two"),
            Self::Large(size) => write!(
                f,
                "a size of {size} is above the largest allowed, {MAX_SIZE}"
            ),
            Self::Halving { at, before, size } => write!(
                f,
                "the size at {at} is {size}, not half of the {before} before it"
            ),
            Self::Bytes { at, before, bytes } => write!(
                f,
                "the size at {at} costs {bytes} bytes, more than the {before} of the larger size before it"
            ),
        }
    }
}

impl std::error::Error for BadChain {}

/// The sizes of a texture, largest first, each half the one before and costing no more bytes than it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chain {
    levels: Vec<Level>,
}

impl Chain {
    /// The chain of `levels`, largest first.
    ///
    /// # Errors
    /// [`BadChain`] when the chain is empty, a size is no power of two or above [`MAX_SIZE`], a size is not
    /// half the one before it, or a size costs more bytes than the larger size before it: the bytes never
    /// grow as the sizes shrink, so giving up a larger size always frees at least what the smaller ones
    /// cost.
    pub fn new(levels: Vec<Level>) -> Result<Self, BadChain> {
        if levels.is_empty() {
            return Err(BadChain::Empty);
        }
        for (at, level) in levels.iter().enumerate() {
            if !level.size.is_power_of_two() {
                return Err(BadChain::Size(level.size));
            }
            if level.size > MAX_SIZE {
                return Err(BadChain::Large(level.size));
            }
            if at > 0 && level.size != levels[at - 1].size / 2 {
                return Err(BadChain::Halving {
                    at,
                    before: levels[at - 1].size,
                    size: level.size,
                });
            }
            if at > 0 && level.bytes > levels[at - 1].bytes {
                return Err(BadChain::Bytes {
                    at,
                    before: levels[at - 1].bytes,
                    bytes: level.bytes,
                });
            }
        }
        Ok(Self { levels })
    }

    /// The sizes, largest first.
    #[must_use]
    pub fn levels(&self) -> &[Level] {
        &self.levels
    }

    /// The number of sizes; at most 25, because a chain halves from at most [`MAX_SIZE`] down to at least 1.
    #[must_use]
    pub(crate) fn len(&self) -> u32 {
        u32::try_from(self.levels.len()).unwrap_or(u32::MAX)
    }

    /// The size of a level. `level` must be below [`Chain::len`].
    pub(crate) fn size(&self, level: u32) -> u32 {
        self.levels[level as usize].size
    }

    /// The bytes of a level. `level` must be below [`Chain::len`].
    pub(crate) fn bytes(&self, level: u32) -> u64 {
        self.levels[level as usize].bytes
    }
}

/// One texture in sight, with the need that goes into the aim.
#[derive(Debug, Clone, Copy)]
pub struct Wanted<'a> {
    /// The texture.
    pub texture: TextureId,
    /// Its sizes and the bytes of each.
    pub chain: &'a Chain,
    /// The need that goes into the aim, already banded.
    pub need: u32,
}

/// The aim: the level each texture in sight should hold, and the bytes that takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Aim {
    /// The aimed level of each texture in sight: the largest size it should hold, so the sizes held are
    /// `level..len`. A texture absent from the map is not in sight and should hold nothing.
    pub levels: BTreeMap<TextureId, u32>,
    /// The bytes the aimed levels take altogether.
    pub total: u64,
    /// Bytes above the limit; above 0 only when the smallest sizes alone are more than the limit.
    pub over: u64,
    /// How many textures were looked at: every texture in the first and in the last pass, and every step
    /// of the heap.
    pub looked: u64,
}

/// The need over a size, as a fixed-point number for ordering: 2^16 is one.
pub(crate) fn ratio(need: u32, size: u32) -> u64 {
    (u64::from(need) << 16) / u64::from(size.max(1))
}

/// The coarsest level whose size covers the need: the largest level number with a size at least the need.
pub(crate) fn natural_level(chain: &Chain, need: u32) -> u32 {
    let mut level = 0;
    while level + 1 < chain.len() && chain.size(level + 1) >= need {
        level += 1;
    }
    level
}

/// The aim of the textures `wanted` under `limit`: the level each should hold.
///
/// The textures must have distinct numbers. Everyone begins at the smallest size, and the sizes are raised
/// one at a time by largest lack — [`ratio`] of the need over the size the texture has, equal lacks by the
/// number of the texture — while the next size fits into the limit. A texture whose next size does not fit
/// any more is finished and the others go on; nobody is raised past the coarsest level whose size covers
/// its need. When the smallest sizes alone are more than the limit, nobody is raised and [`Aim::over`]
/// reports the shortfall. The result depends only on the textures and the limit, not on their order.
#[must_use]
pub fn aim(wanted: &[Wanted], limit: u64) -> Aim {
    let mut looked = u64::try_from(wanted.len()).unwrap_or(u64::MAX);
    // The state of each texture, by its place in `wanted`: the level it has reached and the level its need
    // caps it at.
    let mut current: Vec<u32> = Vec::with_capacity(wanted.len());
    let mut cap: Vec<u32> = Vec::with_capacity(wanted.len());
    let mut total = 0_u64;
    // The textures that can still be raised, by largest lack first, equal lacks by the number of the
    // texture. The level in the key is the level the entry was pushed with, so every key is distinct and
    // the order of the pops depends only on the keys, never on the order the textures came in.
    let mut heap: BinaryHeap<(u64, Reverse<TextureId>, u32, usize)> = BinaryHeap::new();
    for (at, one) in wanted.iter().enumerate() {
        let smallest = one.chain.len() - 1;
        current.push(smallest);
        let covering = natural_level(one.chain, one.need);
        cap.push(covering);
        total = total.saturating_add(one.chain.bytes(smallest));
        if covering < smallest {
            heap.push((
                ratio(one.need, one.chain.size(smallest)),
                Reverse(one.texture),
                smallest,
                at,
            ));
        }
    }
    // When the smallest sizes alone are more than the limit, no next size fits any more: nobody is raised
    // and the shortfall is reported.
    if total <= limit {
        while let Some((_, Reverse(id), level, at)) = heap.pop() {
            looked = looked.saturating_add(1);
            // An entry is only ever pushed with a level above 0: the first push is at the smallest size of
            // a chain that can be raised, and a re-push is above the cap.
            let next = level - 1;
            let cost = wanted[at].chain.bytes(next);
            if total.saturating_add(cost) > limit {
                // This texture's next size does not fit any more: it is finished, the others go on.
                continue;
            }
            total = total.saturating_add(cost);
            current[at] = next;
            if next > cap[at] {
                heap.push((
                    ratio(wanted[at].need, wanted[at].chain.size(next)),
                    Reverse(id),
                    next,
                    at,
                ));
            }
        }
    }
    let mut levels = BTreeMap::new();
    for (at, one) in wanted.iter().enumerate() {
        looked = looked.saturating_add(1);
        levels.insert(one.texture, current[at]);
    }
    Aim {
        levels,
        total,
        over: total.saturating_sub(limit),
        looked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chain of eleven sizes, 1024 down to 1, each costing its size in bytes: 2047 bytes held whole.
    fn chain() -> Chain {
        Chain::new(
            (0..11_u32)
                .map(|i| {
                    let size = 1024 >> i;
                    Level {
                        size,
                        bytes: u64::from(size),
                    }
                })
                .collect(),
        )
        .unwrap()
    }

    /// One texture in sight, with the need that goes into the aim.
    fn wanted(id: u32, chain: &Chain, need: u32) -> Wanted<'_> {
        Wanted {
            texture: TextureId(id),
            chain,
            need,
        }
    }

    /// The aimed level of a texture, for the assertions.
    fn level(result: &Aim, id: u32) -> u32 {
        result.levels[&TextureId(id)]
    }

    #[test]
    fn a_chain_that_does_not_halve_is_refused() {
        assert_eq!(Chain::new(vec![]), Err(BadChain::Empty));
        assert_eq!(
            Chain::new(vec![Level { size: 3, bytes: 1 }]),
            Err(BadChain::Size(3))
        );
        assert_eq!(
            Chain::new(vec![Level {
                size: MAX_SIZE * 2,
                bytes: 1
            }]),
            Err(BadChain::Large(MAX_SIZE * 2))
        );
        assert_eq!(
            Chain::new(vec![
                Level {
                    size: 1024,
                    bytes: 1
                },
                Level {
                    size: 256,
                    bytes: 1
                }
            ]),
            Err(BadChain::Halving {
                at: 1,
                before: 1024,
                size: 256
            })
        );
        assert!(
            Chain::new(vec![
                Level { size: 4, bytes: 1 },
                Level { size: 2, bytes: 1 },
                Level { size: 1, bytes: 1 }
            ])
            .is_ok()
        );
    }

    #[test]
    fn a_chain_whose_bytes_grow_as_the_sizes_shrink_is_refused() {
        // A smaller size never costs more bytes than the larger one before it.
        assert_eq!(
            Chain::new(vec![
                Level { size: 4, bytes: 1 },
                Level { size: 2, bytes: 2 }
            ]),
            Err(BadChain::Bytes {
                at: 1,
                before: 1,
                bytes: 2
            })
        );
        // Equal bytes are allowed: two sizes can cost the same, and the smallest may cost nothing.
        assert!(
            Chain::new(vec![
                Level { size: 4, bytes: 2 },
                Level { size: 2, bytes: 2 },
                Level { size: 1, bytes: 0 }
            ])
            .is_ok()
        );
    }

    #[test]
    fn everyone_begins_at_the_smallest_size_and_rises_to_what_covers_the_need() {
        let chain = chain();
        // A limit that holds everything: each texture rises to the coarsest size that covers its need.
        let result = aim(&[wanted(1, &chain, 1000), wanted(2, &chain, 100)], 100_000);
        // 1000 is covered only by the largest size; 100 by the size of 128.
        assert_eq!(level(&result, 1), 0);
        assert_eq!(level(&result, 2), 3);
        assert_eq!(result.total, 2047 + 255);
        assert_eq!(result.over, 0);
    }

    #[test]
    fn the_largest_lack_is_raised_first() {
        let chain = chain();
        // Two bytes of floor and one raise of two bytes fit; the texture that needs 1000 has the larger
        // lack (1000 over the size of 1, against 100) and takes the raise.
        let result = aim(&[wanted(1, &chain, 1000), wanted(2, &chain, 100)], 4);
        assert_eq!(level(&result, 1), 9);
        assert_eq!(level(&result, 2), 10);
        assert_eq!(result.total, 4);
    }

    #[test]
    fn equal_lacks_go_by_the_number_of_the_texture() {
        let chain = chain();
        // The same need on both: the smaller number takes the one raise that fits.
        let result = aim(&[wanted(2, &chain, 100), wanted(1, &chain, 100)], 4);
        assert_eq!(level(&result, 1), 9);
        assert_eq!(level(&result, 2), 10);
    }

    #[test]
    fn a_texture_whose_next_size_does_not_fit_is_finished_and_the_others_go_on() {
        let chain = chain();
        // Six bytes: the floors and two raises of two bytes. The texture that needs 1000 takes the first
        // raise and is then finished (its next size costs 4); the other goes on and takes the second.
        let result = aim(&[wanted(1, &chain, 1000), wanted(2, &chain, 3)], 6);
        assert_eq!(level(&result, 1), 9);
        assert_eq!(level(&result, 2), 9);
        assert_eq!(result.total, 6);
    }

    #[test]
    fn nobody_gets_more_than_the_smallest_size_that_covers_its_need() {
        let chain = chain();
        // A need of 100 with a limit that could hold everything: the aim stops at the size of 128.
        let result = aim(&[wanted(1, &chain, 100)], 100_000);
        assert_eq!(level(&result, 1), 3);
        assert_eq!(result.total, 255);
        // A need above the largest size is capped at the largest size, never past it.
        let result = aim(&[wanted(1, &chain, 5000)], 100_000);
        assert_eq!(level(&result, 1), 0);
    }

    #[test]
    fn when_the_smallest_sizes_alone_do_not_fit_nobody_is_raised() {
        let chain = chain();
        // Two floors of one byte against a limit of one byte.
        let result = aim(&[wanted(1, &chain, 1000), wanted(2, &chain, 1000)], 1);
        assert_eq!(level(&result, 1), 10);
        assert_eq!(level(&result, 2), 10);
        assert_eq!(result.total, 2);
        assert_eq!(result.over, 1);
        // Nobody was raised, so only the two passes looked at the two textures.
        assert_eq!(result.looked, 4);
    }

    #[test]
    fn the_same_textures_in_any_order_give_the_same_aim() {
        let chain = chain();
        let textures = [
            wanted(1, &chain, 1000),
            wanted(2, &chain, 300),
            wanted(3, &chain, 100),
            wanted(4, &chain, 700),
        ];
        // A limit that makes the raises compete.
        let first = aim(&textures, 500);
        let mut reversed = textures;
        reversed.reverse();
        assert_eq!(aim(&reversed, 500), first);
        let rotated = [textures[2], textures[3], textures[0], textures[1]];
        assert_eq!(aim(&rotated, 500), first);
    }

    #[test]
    fn the_aim_counts_the_textures_it_looked_at() {
        let chain = chain();
        // One texture, raised through all ten borders to its cap: the first pass, ten steps of the heap,
        // and the last pass.
        let result = aim(&[wanted(1, &chain, 1000)], 100_000);
        assert_eq!(result.looked, 1 + 10 + 1);
        assert_eq!(result.total, 2047);
        // Nothing to raise: just the two passes.
        let result = aim(&[wanted(1, &chain, 1)], 100_000);
        assert_eq!(result.looked, 2);
        assert_eq!(level(&result, 1), 10);
    }
}
