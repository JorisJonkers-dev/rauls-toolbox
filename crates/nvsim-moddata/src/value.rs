// SPDX-License-Identifier: GPL-3.0-only

//! One value that a mod keeps.

use nvsim_core::{HashState, StateHash};

use crate::limits::MOST_TEXT;
use crate::problem::DataProblem;
use crate::schema::Kind;

/// A value of a mod.
#[derive(Debug, Clone, PartialEq)]
pub enum DataValue {
    /// A whole number.
    Int(i64),
    /// A number with a fraction.
    Float(f64),
    /// A text.
    Text(String),
}

impl DataValue {
    /// The kind of the value.
    #[must_use]
    pub const fn kind(&self) -> Kind {
        match self {
            Self::Int(_) => Kind::Int,
            Self::Float(_) => Kind::Float,
            Self::Text(_) => Kind::Text,
        }
    }

    /// How many bytes it counts for.
    pub(crate) const fn bytes(&self) -> u64 {
        match self {
            Self::Int(_) | Self::Float(_) => 8,
            Self::Text(text) => text.len() as u64,
        }
    }

    /// The value as it is kept. `-0.0` becomes `0.0`, so that no machine can tell the two apart.
    pub(crate) fn kept(self) -> Result<Self, DataProblem> {
        match self {
            Self::Float(number) if number.is_nan() => Err(DataProblem::NotANumber),
            // Adding 0.0 changes no other number.
            Self::Float(number) => Ok(Self::Float(number + 0.0)),
            Self::Text(text) if text.len() > MOST_TEXT => Err(DataProblem::TextTooLong),
            value => Ok(value),
        }
    }
}

impl HashState for DataValue {
    fn hash_state(&self, hash: &mut StateHash) {
        match self {
            Self::Int(number) => {
                hash.put(&0_u8);
                hash.put(number);
            }
            Self::Float(number) => {
                hash.put(&1_u8);
                // What is kept is a number, so equal values have equal bits.
                hash.put(&number.to_bits());
            }
            Self::Text(text) => {
                hash.put(&2_u8);
                hash.put(text);
            }
        }
    }
}
