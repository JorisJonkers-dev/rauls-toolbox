// SPDX-License-Identifier: GPL-3.0-only

//! The sky as it really is: where the sun, the moon, the planets and the stars are for a date, a time and a place on Earth.

#![forbid(unsafe_code)]
#![allow(
    clippy::many_single_char_names,
    reason = "the formulas keep the letters of their sources"
)]

mod date;
mod earth;
mod maths;
mod moon;
mod moon_path;
mod planets;
mod sky;
mod stars;
mod turning;

pub use date::{Civil, Moment, NotADate, Place, YEARS};
pub use moon::{Moon, Phase};
pub use planets::Planet;
pub use sky::{Body, Sky, altitude, azimuth, refracted};
pub use stars::{Star, stars};

/// Turns a direction with three rows such as [`Sky::from_stars`] or [`Moon::from_map`].
#[must_use]
pub fn turn(rows: &[[f64; 3]; 3], direction: [f64; 3]) -> [f64; 3] {
    maths::times(rows, direction)
}
