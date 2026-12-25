// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-land
//! What is wrong with a subrecord: which one, and how much.

use std::fmt;

/// A subrecord that is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// A VHGT payload did not have the one length the format allows.
    VhgtLength {
        /// Bytes found.
        found: usize,
    },
    /// The VHGT offset was NaN or so large that heights overflow.
    VhgtOffset,
    /// A subrecord has a length it cannot have.
    SubrecordLength {
        /// Subrecord signature.
        what: &'static str,
        /// Bytes found.
        found: usize,
    },
    /// A LAND layer names a quadrant above 3.
    LayerQuadrant(u8),
    /// A VTXT point is beyond position 288 of the 17 x 17 quadrant grid.
    LayerPosition(u16),
    /// A VTXT opacity is NaN or infinite.
    LayerOpacity,
    /// A LAND record holds more additional layers than [`crate::layers::MAX_ALPHA_LAYERS`].
    TooManyLayers,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VhgtLength { found } => write!(
                f,
                "a VHGT payload is {} bytes, found {found}",
                crate::heights::VHGT_LEN
            ),
            Self::VhgtOffset => f.write_str("the VHGT offset is not a usable number"),
            Self::SubrecordLength { what, found } => {
                write!(f, "a {what} subrecord cannot be {found} bytes long")
            }
            Self::LayerQuadrant(q) => write!(f, "a LAND layer names quadrant {q}, the last is 3"),
            Self::LayerPosition(p) => {
                write!(f, "a VTXT point is at position {p}, the last is 288")
            }
            Self::LayerOpacity => f.write_str("a VTXT opacity is not a finite number"),
            Self::TooManyLayers => write!(
                f,
                "a LAND record has more than {} additional layers",
                crate::layers::MAX_ALPHA_LAYERS
            ),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn every_error_names_what_and_how_much() {
        for (error, text) in [
            (
                Error::VhgtLength { found: 7 },
                "a VHGT payload is 1096 bytes, found 7",
            ),
            (Error::VhgtOffset, "the VHGT offset is not a usable number"),
            (
                Error::SubrecordLength {
                    what: "XCLC",
                    found: 4,
                },
                "a XCLC subrecord cannot be 4 bytes long",
            ),
            (
                Error::LayerQuadrant(4),
                "a LAND layer names quadrant 4, the last is 3",
            ),
            (
                Error::LayerPosition(300),
                "a VTXT point is at position 300, the last is 288",
            ),
            (Error::LayerOpacity, "a VTXT opacity is not a finite number"),
            (
                Error::TooManyLayers,
                "a LAND record has more than 256 additional layers",
            ),
        ] {
            assert_eq!(error.to_string(), text);
        }
    }
}
