// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-core
//! The per-world LOD settings file, as `nvdata-lod` reads and writes it.

pub use nvdata_lod::settings::*;

#[cfg(test)]
mod tests {
    use super::{LodSettings, SETTINGS_LEN};

    #[test]
    fn a_world_of_128_cells_has_the_measured_bytes() {
        let s = LodSettings::for_bounds((-64, -64), (63, 63), 32);
        assert_eq!(
            s.to_bytes(),
            [
                4, 0, 0, 0, 32, 0, 0, 0, 128, 0, 0, 0, 0xc0, 0xff, 0xc0, 0xff, 0x3f, 0, 0x3f, 0, 4,
                0, 0, 0
            ]
        );
    }

    #[test]
    fn parse_inverts_write() {
        let s = LodSettings::for_bounds((-32, -10), (31, 20), 16);
        assert_eq!(LodSettings::parse(&s.to_bytes()), Ok(s));
    }

    #[test]
    fn a_wrong_size_is_refused() {
        assert!(LodSettings::parse(&[0; SETTINGS_LEN - 1]).is_err());
        assert!(LodSettings::parse(&[0; SETTINGS_LEN + 1]).is_err());
    }
}
