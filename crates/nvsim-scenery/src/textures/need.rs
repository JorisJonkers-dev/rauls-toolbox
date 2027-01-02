// SPDX-License-Identifier: GPL-3.0-only

//! How large a size of a texture a thing needs, from how it is seen.
//!
//! The rule is the usual one of mip mapping, written out so that every input says what it does. One pixel of
//! the picture covers `2 * distance * tan(fov / 2) / picture_height` metres at the thing; with the density
//! that is `tpp` texels of the largest size for one pixel. A pixel wants `sharpness` texels, so the size
//! needed is the size of the texture times the smaller of one and `sharpness / tpp`: what is asked for, or
//! what the texture has to give, whichever is less. The size of the thing on the screen is no input: it
//! cancels out of the rule, and laying a texture over a thing many times is in the density already. The need
//! grows without a break as the thing comes nearer, and stands at the largest size from a distance of 0 down.
//!
//! All of this is a choice of this engine, not a claim about the game.

use super::aim::{Chain, natural_level};

/// How a thing is seen by the picture, as far as the size of a texture goes.
///
/// Lengths are in the units of a plugin (metres); the height of the picture is in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sight {
    /// Distance from the camera to the thing, in metres.
    pub distance: f64,
    /// How densely the texture lies on the thing: texels of its largest size for each metre, counting every
    /// time the texture is laid over the thing.
    pub density: f64,
    /// The height of the picture, in pixels.
    pub picture_height: f64,
}

/// The setting of the picture the rule works for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setting {
    /// The vertical field of view, in radians, above 0 and below pi.
    pub fov_y: f64,
    /// How many texels are wanted for each pixel of the thing on the screen, above 0.
    pub sharpness: f64,
}

/// The largest size of a texture that the thing needs, in pixels across, for a texture whose largest size is
/// `texture_size`.
///
/// One pixel covers `2 * distance * tan(fov_y / 2) / picture_height` metres at the thing, so it shows
/// `density` times that many texels of the largest size (`tpp`). The need is `texture_size` times the smaller
/// of one and `sharpness / tpp`, rounded up and held between 1 and `texture_size`: never more than the texture
/// holds across, never less than one pixel. A thing at a distance of 0 shows no texels of any size, so it
/// needs the largest. A sight or setting with a number that is not finite, or outside its domain (a distance
/// below 0, a density, picture height or sharpness not above 0, a field of view not between 0 and pi), says
/// nothing usable and needs the largest size too: a damaged number costs bytes, which the budget takes back
/// where they are missed least, and never a panic or a wrap. A `texture_size` of 0 needs 0.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // the float cast saturates: no input panics or wraps
pub fn needed_size(sight: &Sight, setting: &Setting, texture_size: u32) -> u32 {
    if texture_size == 0 {
        return 0;
    }
    let usable = sight.distance.is_finite()
        && sight.distance >= 0.0
        && sight.density.is_finite()
        && sight.density > 0.0
        && sight.picture_height.is_finite()
        && sight.picture_height > 0.0
        && setting.fov_y.is_finite()
        && setting.fov_y > 0.0
        && setting.fov_y < std::f64::consts::PI
        && setting.sharpness.is_finite()
        && setting.sharpness > 0.0;
    if !usable {
        return texture_size;
    }
    let metres_per_pixel =
        2.0 * sight.distance * (setting.fov_y / 2.0).tan() / sight.picture_height;
    let texels_per_pixel = sight.density * metres_per_pixel;
    // A distance of 0 gives no texels for a pixel, and `sharpness / 0` is infinity, so the smaller of one and
    // it is one: the largest size. The cast saturates, and no input reaches it as a NaN, so nothing panics or
    // wraps.
    let across = f64::from(texture_size) * (setting.sharpness / texels_per_pixel).min(1.0);
    (across.ceil() as u32).clamp(1, texture_size)
}

/// The band at each border between two sizes: a size is given up only when the need has fallen clearly
/// below the next size down, and grown only when it has risen clearly above the size it has. Inside the
/// band nothing changes. The band is 5/4; the comparisons of [`banded_need`] are done in integers, so they
/// are exact on every machine.
pub const BAND: f64 = 1.25;

/// The need that goes into the aim, with the band at each border.
///
/// `previous` is the banded need the thing had (0 when it had none: it came into sight, or moved to another
/// texture), `need` is its raw need now, and the answer is what goes into the aim. A first need takes its
/// size at once, with no band, and a need of 0 bands to 0. Otherwise the answer walks from the size the
/// previous need covers, one border at a time: up while the need is clearly above the size held (above it
/// times [`BAND`]), down while it is clearly below the next size down (below it divided by [`BAND`]), and
/// it stops at the first border whose band holds. When no border was crossed the previous need is kept
/// whole, so a need that changes a little keeps the size it had and the aim does not flicker; when a border
/// was crossed the answer is the raw need held inside the new size, above the next size down and at most
/// the size itself, so the aim covers it with exactly that size.
#[must_use]
pub fn banded_need(previous: u32, need: u32, chain: &Chain) -> u32 {
    if need == 0 || previous == 0 {
        return need;
    }
    let len = chain.len();
    let start = natural_level(chain, previous);
    let mut level = start;
    // Up while the need is above the size held times the band: in integers, need * 4 > size * 5. The two
    // walks cannot undo each other: up needs the need above the size held times 5/4, down needs it below
    // the next size down times 4/5, and the two cannot hold at once.
    while level > 0 && u64::from(need) * 4 > u64::from(chain.size(level)) * 5 {
        level -= 1;
    }
    while level + 1 < len && u64::from(need) * 5 < u64::from(chain.size(level + 1)) * 4 {
        level += 1;
    }
    if level == start {
        return previous;
    }
    let low = if level + 1 < len {
        chain.size(level + 1) + 1
    } else {
        1
    };
    need.clamp(low, chain.size(level))
}

#[cfg(test)]
mod tests {
    use super::super::aim::Level;
    use super::*;

    /// A setting of a right angle and one texel wanted for each pixel.
    const SETTING: Setting = Setting {
        fov_y: std::f64::consts::FRAC_PI_2,
        sharpness: 1.0,
    };

    /// The metres one pixel covers at a thing 50 metres away, in a picture 1000 pixels high, a right angle.
    fn metres_per_pixel() -> f64 {
        2.0 * 50.0 * (SETTING.fov_y / 2.0).tan() / 1000.0
    }

    /// A sight 50 metres away in a picture of 1000 pixels, whose density gives `tpp` texels of the largest
    /// size for one pixel.
    fn sight(tpp: f64) -> Sight {
        Sight {
            distance: 50.0,
            density: tpp / metres_per_pixel(),
            picture_height: 1000.0,
        }
    }

    /// A sight that needs exactly `need` pixels of a texture whose largest size is `size`: one pixel shows
    /// `size / (need - 0.5)` texels, which rounds up to `need` whatever the last bit of the floats does.
    fn sight_for(need: u32, size: u32) -> Sight {
        assert!((1..=size).contains(&need));
        let tpp = f64::from(size) * SETTING.sharpness / (f64::from(need) - 0.5);
        let sight = sight(tpp);
        assert_eq!(needed_size(&sight, &SETTING, size), need);
        sight
    }

    #[test]
    fn the_need_is_the_size_of_the_texture_times_the_smaller_of_one_and_sharpness_over_texels() {
        // One texel for each pixel, one wanted: the largest size is needed whole.
        assert_eq!(needed_size(&sight(1.0), &SETTING, 1024), 1024);
        // Four texels for each pixel, one wanted: a quarter of the largest size.
        assert_eq!(needed_size(&sight_for(256, 1024), &SETTING, 1024), 256);
        // Half a texel for each pixel: the texture is magnified, and the largest size is needed.
        assert_eq!(needed_size(&sight(0.5), &SETTING, 1024), 1024);
        // Two texels wanted for each pixel, four there: half the largest size.
        let sharp = Setting {
            sharpness: 2.0,
            ..SETTING
        };
        let tpp = 1024.0 * sharp.sharpness / (512.0 - 0.5);
        assert_eq!(needed_size(&sight(tpp), &sharp, 1024), 512);
    }

    #[test]
    fn nearer_never_needs_less() {
        // The same wall, seen from far to near: the need never falls, and from close by it is the largest size.
        let wall = |distance: f64| Sight {
            distance,
            density: 100.0,
            picture_height: 1000.0,
        };
        let distances = [1000.0, 100.0, 10.0, 1.0, 0.1, 0.01, 0.0];
        let needs: Vec<u32> = distances
            .iter()
            .map(|&distance| needed_size(&wall(distance), &SETTING, 4096))
            .collect();
        assert!(needs.windows(2).all(|pair| pair[0] <= pair[1]), "{needs:?}");
        assert_eq!(needs[0], 21);
        assert_eq!(needs[1], 205);
        assert_eq!(needs[6], 4096);
        assert_eq!(needs[5], 4096);
    }

    #[test]
    fn a_distance_of_zero_needs_the_largest_size() {
        let near = Sight {
            distance: 0.0,
            density: 1024.0,
            picture_height: 1000.0,
        };
        assert_eq!(needed_size(&near, &SETTING, 4096), 4096);
        // As near as floats go, still the largest size.
        let nearer = Sight {
            distance: 1.0e-300,
            ..near
        };
        assert_eq!(needed_size(&nearer, &SETTING, 4096), 4096);
    }

    #[test]
    fn a_wall_come_near_needs_the_largest_size_and_not_a_small_one() {
        // A wall of 4 metres with 1024 texels a metre, a picture of 1000 pixels, a right angle: the largest
        // size is 4096. Far away a small size is enough; at 5 centimetres the largest size is needed, where
        // the old rule gave about 103.
        let wall = |distance: f64| Sight {
            distance,
            density: 1024.0,
            picture_height: 1000.0,
        };
        let far = needed_size(&wall(200.0), &SETTING, 4096);
        let near = needed_size(&wall(2.0), &SETTING, 4096);
        let close = needed_size(&wall(0.05), &SETTING, 4096);
        assert!(far <= 16, "far gave {far}");
        assert!(near > far * 50, "near gave {near}, far {far}");
        assert_eq!(close, 4096);
        assert_eq!(needed_size(&wall(0.0), &SETTING, 4096), 4096);
    }

    #[test]
    fn eight_times_over_a_thing_needs_an_eighth() {
        // The same thing with the texture laid eight times over it has eight times the density, and needs an
        // eighth of the size.
        let once = sight_for(128, 1024);
        let eight = Sight {
            density: once.density * 8.0,
            ..once
        };
        let need_once = needed_size(&once, &SETTING, 1024);
        let need_eight = needed_size(&eight, &SETTING, 1024);
        assert_eq!(need_once, 128);
        assert_eq!(need_eight, 16);
        assert_eq!(need_once, need_eight * 8);
    }

    #[test]
    fn at_the_border_between_what_is_wanted_and_what_is_there_the_need_changes_over() {
        // One texel wanted: at one texel for a pixel the largest size is needed whole, above it less.
        assert_eq!(needed_size(&sight(0.999), &SETTING, 1024), 1024);
        assert_eq!(needed_size(&sight(1.0), &SETTING, 1024), 1024);
        assert_eq!(needed_size(&sight(1.001), &SETTING, 1024), 1023);
    }

    #[test]
    fn a_number_that_is_not_finite_or_outside_its_domain_stays_harmless() {
        let good = sight_for(600, 1024);
        // Every field, made not finite or outside its domain, needs the largest size and never panics.
        for bad in [
            Sight {
                distance: f64::NAN,
                ..good
            },
            Sight {
                distance: f64::INFINITY,
                ..good
            },
            Sight {
                distance: f64::NEG_INFINITY,
                ..good
            },
            Sight {
                distance: -1.0,
                ..good
            },
            Sight {
                density: f64::NAN,
                ..good
            },
            Sight {
                density: f64::INFINITY,
                ..good
            },
            Sight {
                density: 0.0,
                ..good
            },
            Sight {
                density: -5.0,
                ..good
            },
            Sight {
                picture_height: f64::NAN,
                ..good
            },
            Sight {
                picture_height: 0.0,
                ..good
            },
            Sight {
                picture_height: -1.0,
                ..good
            },
        ] {
            assert_eq!(needed_size(&bad, &SETTING, 1024), 1024);
        }
        for bad in [
            Setting {
                fov_y: f64::NAN,
                ..SETTING
            },
            Setting {
                fov_y: f64::INFINITY,
                ..SETTING
            },
            Setting {
                fov_y: 0.0,
                ..SETTING
            },
            Setting {
                fov_y: std::f64::consts::PI,
                ..SETTING
            },
            Setting {
                fov_y: 4.0,
                ..SETTING
            },
            Setting {
                fov_y: -1.0,
                ..SETTING
            },
            Setting {
                sharpness: f64::NAN,
                ..SETTING
            },
            Setting {
                sharpness: f64::INFINITY,
                ..SETTING
            },
            Setting {
                sharpness: 0.0,
                ..SETTING
            },
            Setting {
                sharpness: -1.0,
                ..SETTING
            },
        ] {
            assert_eq!(needed_size(&good, &bad, 1024), 1024);
        }
        // A texture of no size needs nothing.
        assert_eq!(needed_size(&good, &SETTING, 0), 0);
    }

    #[test]
    fn every_input_gives_a_size_within_the_texture_and_never_panics() {
        // A grid of made-up sights, including enormous and tiny numbers: the answer is always in 1..=size.
        for distance in [0.0, 1.0e-300, 0.5, 50.0, 1.0e300] {
            for density in [1.0e-300, 0.25, 40.0, 1.0e300] {
                for picture_height in [1.0, 1000.0, 1.0e300] {
                    let sight = Sight {
                        distance,
                        density,
                        picture_height,
                    };
                    let need = needed_size(&sight, &SETTING, 4096);
                    assert!((1..=4096).contains(&need), "{sight:?} gave {need}");
                }
            }
        }
    }

    #[test]
    fn enormous_numbers_saturate_and_never_panic() {
        let huge = Sight {
            distance: 1.0e300,
            density: 1.0e300,
            picture_height: 1.0,
        };
        let need = needed_size(&huge, &SETTING, 4096);
        assert!((1..=4096).contains(&need));
        let tiny = Sight {
            distance: 1.0e-300,
            density: 1.0e-300,
            picture_height: 1.0e300,
        };
        assert_eq!(needed_size(&tiny, &SETTING, 4096), 4096);
    }

    /// A chain of eleven sizes, 1024 down to 1, for the band.
    fn chain() -> Chain {
        Chain::new(
            (0..11_u32)
                .map(|i| Level {
                    size: 1024 >> i,
                    bytes: 1,
                })
                .collect(),
        )
        .unwrap()
    }

    /// The size the aim would cover a banded need with.
    fn covered(need: u32) -> u32 {
        chain().size(natural_level(&chain(), need))
    }

    #[test]
    fn a_first_need_takes_its_size_at_once_with_no_band() {
        let chain = chain();
        assert_eq!(banded_need(0, 600, &chain), 600);
        assert_eq!(banded_need(0, 1, &chain), 1);
        assert_eq!(banded_need(0, 1024, &chain), 1024);
    }

    #[test]
    fn a_need_of_zero_bands_to_zero() {
        let chain = chain();
        assert_eq!(banded_need(600, 0, &chain), 0);
        assert_eq!(banded_need(0, 0, &chain), 0);
    }

    #[test]
    fn a_need_that_changes_a_little_keeps_its_size() {
        let chain = chain();
        // A banded need of 600 is covered by the size of 1024. Needs around it, above the next size down
        // divided by the band (512 / 1.25 = 409.6) and below the size held times the band, change nothing.
        for need in [410, 500, 600, 610, 1000] {
            assert_eq!(banded_need(600, need, &chain), 600, "need {need}");
        }
        // The same from a banded need of 100, covered by the size of 128: the band holds from
        // 64 / 1.25 = 51.2 to 128 * 1.25 = 160.
        for need in [52, 100, 130, 160] {
            assert_eq!(banded_need(100, need, &chain), 100, "need {need}");
        }
    }

    #[test]
    fn a_need_fallen_clearly_below_gives_up_one_border_at_a_time() {
        let chain = chain();
        // From 600 (covered by 1024) to 210: the first border whose band holds is the one at 512, because
        // 210 is not below 256 / 1.25 = 204.8. The answer is held inside the size of 512, not at 210.
        let banded = banded_need(600, 210, &chain);
        assert_eq!(banded, 257);
        assert_eq!(covered(banded), 512);
        // A need clearly below several borders walks down to the first whose band holds: 100 from 600
        // stops at the size of 128, because 100 is below 128 / 1.25 = 102.4 but not below 64 / 1.25.
        let banded = banded_need(600, 100, &chain);
        assert_eq!(covered(banded), 128);
        assert_eq!(banded, 100);
    }

    #[test]
    fn a_need_risen_clearly_above_grows_one_border_at_a_time() {
        let chain = chain();
        // From 100 (covered by 128) to 600: up while the need is above the size held times 1.25. At 512
        // the band holds (600 < 512 * 1.25 = 640), so the answer is held inside the size of 512.
        let banded = banded_need(100, 600, &chain);
        assert_eq!(banded, 512);
        assert_eq!(covered(banded), 512);
        // A need above 640 grows past 512 to the largest size.
        let banded = banded_need(100, 1000, &chain);
        assert_eq!(banded, 1000);
        assert_eq!(covered(banded), 1024);
    }

    #[test]
    fn the_band_is_idempotent() {
        let chain = chain();
        for need in [1, 100, 257, 409, 600, 1024] {
            assert_eq!(banded_need(need, need, &chain), need, "need {need}");
        }
    }

    #[test]
    fn walking_to_and_fro_over_a_border_changes_nothing_more_than_once_each_way() {
        let chain = chain();
        // A need walking to and fro around the border at 512, inside the band, never moves the banded need.
        let mut banded = 600;
        for need in [500, 610, 500, 610, 550] {
            banded = banded_need(banded, need, &chain);
            assert_eq!(banded, 600, "need {need}");
        }
        // Across the whole band down: one change, and the way back up inside the band does not undo it.
        banded = banded_need(banded, 400, &chain);
        assert_eq!(covered(banded), 512);
        for need in [500, 600, 500] {
            banded = banded_need(banded, need, &chain);
            assert_eq!(covered(banded), 512, "need {need}");
        }
        // Only a need clearly above the size held times the band grows it again.
        banded = banded_need(banded, 700, &chain);
        assert_eq!(covered(banded), 1024);
    }
}
