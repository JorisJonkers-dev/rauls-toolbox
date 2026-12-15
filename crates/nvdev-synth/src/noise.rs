// SPDX-License-Identifier: GPL-3.0-only
//! Seeded value noise for terrain: smooth, repeatable per seed, and defined on a global vertex grid, so that the
//! cells of a world share their edge heights and the terrain has no seams.

fn mix(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    h = h.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    h ^ (h >> 33)
}

/// A lattice value in `[-1, 1)`.
fn lattice(seed: u64, octave: u64, x: i64, y: i64) -> f32 {
    let h = mix(seed
        ^ octave.wrapping_mul(0xA24B_AED4_963E_E407)
        ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F));
    ((h >> 40) as f32) / 8_388_608.0 - 1.0
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn value(seed: u64, octave: u64, x: f32, y: f32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (tx, ty) = (smooth(x - fx), smooth(y - fy));
    let (ix, iy) = (fx as i64, fy as i64);
    let a = lattice(seed, octave, ix, iy);
    let b = lattice(seed, octave, ix + 1, iy);
    let c = lattice(seed, octave, ix, iy + 1);
    let d = lattice(seed, octave, ix + 1, iy + 1);
    let top = a + (b - a) * tx;
    let bottom = c + (d - c) * tx;
    top + (bottom - top) * ty
}

/// The level of the water in the synthetic worlds, in world units.
pub const WATER_LEVEL: f32 = -96.0;

/// The ground height at the global vertex (`gx`, `gy`) (cell `c` holds vertices `32 c ..= 32 c + 32`), in world
/// units. Hills and mountains (cubed noise), flats near the base level, and basins below [`WATER_LEVEL`]. Every
/// value is a multiple of 8, the step of the stored heights, so a round trip through VHGT is exact.
#[must_use]
pub fn height_at(seed: u64, gx: i64, gy: i64) -> f32 {
    let (x, y) = (gx as f32, gy as f32);
    let n = 0.6 * value(seed, 1, x / 96.0, y / 96.0)
        + 0.3 * value(seed, 2, x / 40.0, y / 40.0)
        + 0.1 * value(seed, 3, x / 13.0, y / 13.0);
    let n = (n * 1.6).clamp(-1.0, 1.0);
    let h = 128.0 + 1400.0 * n * n * n;
    (h / 8.0).round() * 8.0
}

#[cfg(test)]
mod tests {
    use super::{WATER_LEVEL, height_at};

    #[test]
    fn the_same_seed_gives_the_same_height_and_another_seed_another() {
        assert!((height_at(5, 10, 20) - height_at(5, 10, 20)).abs() < f32::EPSILON);
        let differs = (0..50).any(|i| (height_at(5, i, 3) - height_at(6, i, 3)).abs() > 1.0);
        assert!(differs);
    }

    #[test]
    fn neighbouring_vertices_differ_by_less_than_a_stored_delta_can_hold() {
        for gx in -2000..2000 {
            let step = (height_at(9, gx, 7) - height_at(9, gx + 1, 7)).abs() / 8.0;
            assert!(step <= 127.0, "{step}");
        }
    }

    #[test]
    fn the_terrain_has_flats_hills_and_water() {
        let heights: Vec<f32> = (-3000..3000).map(|g| height_at(3, g * 3, g / 2)).collect();
        assert!(heights.iter().any(|h| *h < WATER_LEVEL), "no basin");
        assert!(heights.iter().any(|h| *h > 400.0), "no hill");
        assert!(heights.iter().any(|h| (h - 128.0).abs() < 24.0), "no flat");
    }

    #[test]
    fn heights_are_multiples_of_eight() {
        assert!((-50..50).all(|g| height_at(1, g, -g) % 8.0 == 0.0));
    }
}
