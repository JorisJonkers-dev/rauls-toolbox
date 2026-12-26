// SPDX-License-Identifier: GPL-3.0-only

//! How large something is.

use std::fmt;

/// How large something is: so many times as large as its model, along all three axes alike. 1 is as the model is.
///
/// It exists so that a size that is none is refused once, on its way in. What it multiplies is in the claims C15 and C16
/// of `specs/records/placed-reference.md`: everything of the model around the place of the thing, what is seen and what is
/// solid. So it does not matter whether a thing is first turned or first made larger.
///
/// [`Size::MOST`] is a choice of this engine, because no page that was read gives a limit of the game. It is far beyond
/// what anybody makes, and it is there for a file that is damaged: with it no place in a model becomes a number that
/// nobody can draw or bump into.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size(f32);

impl Size {
    /// As large as the model.
    pub const ONE: Self = Self(1.0);
    /// The largest.
    pub const MOST: f32 = 1000.0;

    /// A size of so many times the model.
    ///
    /// # Errors
    ///
    /// Returns [`NotASize`] when it is no number, not above 0, or more than [`Size::MOST`].
    pub fn new(times: f32) -> Result<Self, NotASize> {
        if times > 0.0 && times <= Self::MOST {
            Ok(Self(times))
        } else {
            Err(NotASize(times))
        }
    }

    /// How many times as large as the model.
    #[must_use]
    pub const fn times(self) -> f32 {
        self.0
    }
}

impl Default for Size {
    fn default() -> Self {
        Self::ONE
    }
}

/// A number that is no [`Size`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NotASize(pub f32);

impl fmt::Display for NotASize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} is not a size: it has to be a number above 0 and at most {}",
            self.0,
            Size::MOST
        )
    }
}

impl std::error::Error for NotASize {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_number_above_nothing_and_up_to_the_most_is_a_size() {
        let above = f32::from_bits(Size::MOST.to_bits() + 1);
        for bad in [
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            0.0,
            -0.0,
            -1.0,
            above,
        ] {
            assert!(Size::new(bad).is_err(), "{bad}");
        }
        for good in [f32::MIN_POSITIVE, 0.1, 1.0, 10.0, Size::MOST] {
            assert_eq!(Size::new(good).unwrap().times().to_bits(), good.to_bits());
        }
        assert_eq!(Size::new(1.0), Ok(Size::default()));
        assert_eq!(
            Size::new(-2.5).unwrap_err().to_string(),
            "-2.5 is not a size: it has to be a number above 0 and at most 1000"
        );
    }
}
