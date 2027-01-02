// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-lod
//! The per-world LOD settings file (`lodsettings/<world>.dlodsettings`): 24 bytes, little endian.
//!
//! Layout from the row `game-dlodsettings-layout`; how the numbers follow from each other from
//! `specs/observations/lod-settings-numbers.md`, counted in every file of both games.

use crate::Error;

/// Size of the file in bytes.
pub const SETTINGS_LEN: usize = 24;

/// The contents of a `.dlodsettings` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LodSettings {
    /// Lowest terrain level (4).
    pub lowest_level: u32,
    /// Highest terrain level (4, 8, 16 or 32).
    pub highest_level: u32,
    /// Width in cells of the square of land that starts at `south_west`: a power of two.
    pub width_cells: u32,
    /// South-west cell, x then y.
    pub south_west: (i16, i16),
    /// North-east pair, x then y. In most files of the games it is one past the last cell, in some the last cell.
    /// Nothing of ours bounds the land by it.
    pub north_east: (i16, i16),
    /// The last field: the level of the object blocks, 4 or in some worldspaces 8. We write object blocks of level 4.
    pub object_level: u32,
}

impl LodSettings {
    /// Settings with the corners `south_west` and `north_east`, as the file holds them, and terrain levels up to
    /// `highest_level`. For land whose last cell is known, `north_east` is one past it. The width is the smallest
    /// power of two that is not below the larger difference of the corners, and at least 4, a block of the finest
    /// level.
    #[must_use]
    pub fn for_bounds(south_west: (i16, i16), north_east: (i16, i16), highest_level: u32) -> Self {
        let across = |from: i16, to: i16| i32::from(to) - i32::from(from);
        let larger = across(south_west.0, north_east.0).max(across(south_west.1, north_east.1));
        let width = u32::try_from(larger)
            .unwrap_or(0)
            .next_power_of_two()
            .max(4);
        Self {
            lowest_level: 4,
            highest_level,
            width_cells: width,
            south_west,
            north_east,
            object_level: 4,
        }
    }

    // source: game-dlodsettings-layout
    /// The file bytes.
    #[must_use]
    pub fn to_bytes(&self) -> [u8; SETTINGS_LEN] {
        let mut out = [0_u8; SETTINGS_LEN];
        out[0..4].copy_from_slice(&self.lowest_level.to_le_bytes());
        out[4..8].copy_from_slice(&self.highest_level.to_le_bytes());
        out[8..12].copy_from_slice(&self.width_cells.to_le_bytes());
        out[12..14].copy_from_slice(&self.south_west.0.to_le_bytes());
        out[14..16].copy_from_slice(&self.south_west.1.to_le_bytes());
        out[16..18].copy_from_slice(&self.north_east.0.to_le_bytes());
        out[18..20].copy_from_slice(&self.north_east.1.to_le_bytes());
        out[20..24].copy_from_slice(&self.object_level.to_le_bytes());
        out
    }

    // source: game-dlodsettings-layout
    /// Parse a file.
    ///
    /// # Errors
    /// [`Error::Settings`] unless `bytes` is exactly [`SETTINGS_LEN`] bytes.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() != SETTINGS_LEN {
            return Err(Error::Settings("a .dlodsettings file is 24 bytes"));
        }
        let u32_at =
            |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
        let i16_at = |i: usize| i16::from_le_bytes([bytes[i], bytes[i + 1]]);
        Ok(Self {
            lowest_level: u32_at(0),
            highest_level: u32_at(4),
            width_cells: u32_at(8),
            south_west: (i16_at(12), i16_at(14)),
            north_east: (i16_at(16), i16_at(18)),
            object_level: u32_at(20),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn width(south_west: (i16, i16), north_east: (i16, i16)) -> u32 {
        LodSettings::for_bounds(south_west, north_east, 4).width_cells
    }

    #[test]
    fn a_difference_that_is_a_power_of_two_is_the_width() {
        assert_eq!(width((-8, -8), (8, 8)), 16);
        assert_eq!(width((3, -1), (35, 31)), 32);
    }

    #[test]
    fn another_difference_is_rounded_up_to_the_next_power_of_two() {
        // 12 cells a side, then 17, then 63
        assert_eq!(width((-6, -6), (6, 6)), 16);
        assert_eq!(width((0, 0), (17, 17)), 32);
        assert_eq!(width((-32, -32), (31, 31)), 64);
    }

    #[test]
    fn the_larger_side_decides_for_a_world_that_is_not_square() {
        // 20 across and 5 up, and the other way round
        assert_eq!(width((-10, 2), (10, 7)), 32);
        assert_eq!(width((2, -10), (7, 10)), 32);
    }

    #[test]
    fn a_very_small_or_turned_world_has_the_width_of_the_finest_block() {
        assert_eq!(width((0, 0), (1, 1)), 4);
        assert_eq!(width((5, 5), (-5, -5)), 4);
        assert_eq!(width((i16::MIN, 0), (i16::MAX, 0)), 65536);
    }

    #[test]
    fn a_damaged_file_is_refused_when_its_size_is_wrong() {
        let sound = LodSettings::for_bounds((-5, 3), (7, 9), 4).to_bytes();
        let mut longer = sound.to_vec();
        longer.push(0);
        for damaged in [&sound[..0], &sound[..23], &longer] {
            assert!(LodSettings::parse(damaged).is_err(), "{}", damaged.len());
        }
    }
}
