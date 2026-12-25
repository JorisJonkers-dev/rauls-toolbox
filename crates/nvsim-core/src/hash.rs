// SPDX-License-Identifier: GPL-3.0-only

//! One digest of the state, the same on every machine.

use nvbase_digest::{Sha256, Sha256Hasher};
use nvdata_resolve::FormId;

use crate::ids::Tick;

/// How many bytes wait before they go to the digest. Many small values are cheaper this way.
const BLOCK: usize = 4096;

/// How exactly a [`StateHash`] takes the values that state a rounding step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Precision {
    /// Every bit counts. A replay compares this.
    Exact,
    /// A value given with [`StateHash::rounded`] counts in whole steps, so that two machines whose last bit differs
    /// agree, unless the value lies at the edge of a step. That costs a repair that was not needed.
    /// Co-op compares this.
    Rounded,
}

/// Turns state into one SHA-256.
///
/// It exists so that every part of the state is written the same way on every machine: numbers as little-endian bytes,
/// and a length before every list and every text. A type says with [`HashState`] what of it is state.
#[derive(Debug, Clone)]
pub struct StateHash {
    digest: Sha256Hasher,
    waiting: Vec<u8>,
    precision: Precision,
}

impl StateHash {
    /// A hash that has seen nothing.
    #[must_use]
    pub fn new(precision: Precision) -> Self {
        Self {
            digest: Sha256Hasher::new(),
            waiting: Vec::with_capacity(BLOCK + 64),
            precision,
        }
    }

    /// Adds a value.
    pub fn put<T: HashState + ?Sized>(&mut self, value: &T) {
        value.hash_state(self);
    }

    /// Adds a value that may differ by less than `step` between two machines. `step` is positive and stands next to
    /// the field in the code. With [`Precision::Rounded`] the value counts in whole steps, and half a step goes away
    /// from zero. With [`Precision::Exact`] it counts like any other number.
    pub fn rounded(&mut self, value: f32, step: f32) {
        match self.precision {
            Precision::Exact => self.put(&value),
            Precision::Rounded if value.is_finite() => {
                self.raw(&[0]);
                self.raw(&steps(value, step).to_le_bytes());
            }
            Precision::Rounded => {
                self.raw(&[1]);
                self.put(&value);
            }
        }
    }

    /// Adds the length of a list or a text, before its parts.
    pub fn len(&mut self, len: usize) {
        self.raw(&(len as u64).to_le_bytes());
    }

    /// The digest of everything added.
    #[must_use]
    pub fn finish(mut self) -> Sha256 {
        self.digest.update(&self.waiting);
        self.digest.finish()
    }

    fn raw(&mut self, bytes: &[u8]) {
        self.waiting.extend_from_slice(bytes);
        if self.waiting.len() >= BLOCK {
            self.digest.update(&self.waiting);
            self.waiting.clear();
        }
    }
}

/// How many steps a value is from zero, to the nearest whole one.
///
/// It uses division, a cast and a comparison only, which give the same result on every machine. The rounding
/// functions of the platform are not asked.
fn steps(value: f32, step: f32) -> i64 {
    let exact = f64::from(value) / f64::from(step);
    // The cast cuts off towards zero and stops at the ends of the range.
    #[allow(clippy::cast_possible_truncation)]
    let whole = exact as i64;
    #[allow(clippy::cast_precision_loss)]
    let rest = exact - whole as f64;
    if rest >= 0.5 {
        whole.saturating_add(1)
    } else if rest <= -0.5 {
        whole.saturating_sub(1)
    } else {
        whole
    }
}

/// What of a value is state, for [`StateHash`].
///
/// It exists so that a type decides once which of its fields two machines have to agree on, and with which rounding.
/// A list or a text gives its length first ([`StateHash::len`]). An implementation never walks a hash map, because
/// its order differs between machines.
pub trait HashState {
    /// Adds the state of this value.
    fn hash_state(&self, hash: &mut StateHash);
}

macro_rules! whole_numbers {
    ($($number:ty),*) => {$(
        impl HashState for $number {
            fn hash_state(&self, hash: &mut StateHash) {
                hash.raw(&self.to_le_bytes());
            }
        }
    )*};
}

whole_numbers!(u8, u16, u32, u64, i8, i16, i32, i64);

impl HashState for bool {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.raw(&[u8::from(*self)]);
    }
}

/// Every bit counts, also the sign of zero. All values that are not a number count as one, because machines give
/// them different bits.
impl HashState for f32 {
    fn hash_state(&self, hash: &mut StateHash) {
        let bits = if self.is_nan() {
            f32::NAN.to_bits()
        } else {
            self.to_bits()
        };
        hash.raw(&bits.to_le_bytes());
    }
}

impl HashState for str {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.len(self.len());
        hash.raw(self.as_bytes());
    }
}

impl HashState for String {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(self.as_str());
    }
}

impl<T: HashState> HashState for [T] {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.len(self.len());
        for part in self {
            hash.put(part);
        }
    }
}

impl<T: HashState> HashState for Vec<T> {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(self.as_slice());
    }
}

impl<T: HashState> HashState for Option<T> {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.is_some());
        if let Some(value) = self {
            hash.put(value);
        }
    }
}

impl HashState for FormId {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.as_u64());
    }
}

impl HashState for Tick {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn of(precision: Precision, fill: impl FnOnce(&mut StateHash)) -> Sha256 {
        let mut hash = StateHash::new(precision);
        fill(&mut hash);
        hash.finish()
    }

    #[test]
    fn small_values_wait_until_they_are_a_block() {
        let mut hash = StateHash::new(Precision::Exact);
        hash.put(&1_u8);
        assert_eq!(hash.waiting.len(), 1);
        for _ in 0..BLOCK {
            hash.put(&1_u8);
        }
        assert_eq!(hash.waiting.len(), 1, "a full block has gone to the digest");
        assert_eq!(hash.finish(), Sha256::of(&vec![1; BLOCK + 1]));
    }

    fn exact<T: HashState + ?Sized>(value: &T) -> Sha256 {
        of(Precision::Exact, |hash| hash.put(value))
    }

    #[test]
    fn numbers_are_little_endian_and_texts_have_their_length_first() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x0102_0304_u32.to_le_bytes());
        bytes.extend_from_slice(&2_u64.to_le_bytes());
        bytes.extend_from_slice(b"ab");
        bytes.push(1);
        bytes.extend_from_slice(&(-2_i16).to_le_bytes());
        let hashed = of(Precision::Exact, |hash| {
            hash.put(&0x0102_0304_u32);
            hash.put("ab");
            hash.put(&true);
            hash.put(&-2_i16);
        });
        assert_eq!(hashed, Sha256::of(&bytes));
    }

    #[test]
    fn a_length_keeps_two_lists_apart() {
        let split = |first: &[u8], second: &[u8]| {
            of(Precision::Exact, |hash| {
                hash.put(first);
                hash.put(second);
            })
        };
        assert_ne!(split(&[1, 2], &[3]), split(&[1], &[2, 3]));
        assert_ne!(exact(&Some(0_u8)), exact(&None::<u8>));
        assert_eq!(exact(&String::from("a")), exact("a"));
        assert_eq!(exact(&vec![7_u16, 8]), exact([7_u16, 8].as_slice()));
    }

    #[test]
    fn many_values_give_the_digest_of_their_bytes() {
        // More than one block, so that bytes are handed on in between.
        let values: Vec<u64> = (0..2000).collect();
        let mut bytes = Vec::new();
        for value in &values {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        let hashed = of(Precision::Exact, |hash| {
            for value in &values {
                hash.put(value);
            }
        });
        assert_eq!(hashed, Sha256::of(&bytes));
    }

    #[test]
    fn every_bit_of_a_float_counts_but_not_which_nan_it_is() {
        assert_ne!(exact(&0.0_f32), exact(&-0.0_f32));
        assert_ne!(
            exact(&1.0_f32),
            exact(&f32::from_bits(1.0_f32.to_bits() + 1))
        );
        let other_nan = f32::from_bits(f32::NAN.to_bits() | 1 | 1 << 31);
        assert!(other_nan.is_nan());
        assert_eq!(exact(&f32::NAN), exact(&other_nan));
    }

    #[test]
    fn a_rounded_value_counts_in_whole_steps() {
        for (value, step, expected) in [
            (0.0, 0.25, 0),
            (0.1, 0.25, 0),
            (0.125, 0.25, 1),
            (0.37, 0.25, 1),
            (0.375, 0.25, 2),
            (-0.1, 0.25, 0),
            (-0.125, 0.25, -1),
            (-0.38, 0.25, -2),
            (1000.0, 0.5, 2000),
            (f32::MAX, f32::MIN_POSITIVE, i64::MAX),
            (f32::MIN, f32::MIN_POSITIVE, i64::MIN),
        ] {
            assert_eq!(steps(value, step), expected, "{value} in steps of {step}");
        }
    }

    #[test]
    fn rounding_hides_a_last_bit_only_when_it_is_asked_for() {
        let near = f32::from_bits(10.0_f32.to_bits() + 1);
        let with = |precision, value| of(precision, |hash| hash.rounded(value, 1.0 / 64.0));
        assert_eq!(
            with(Precision::Rounded, 10.0),
            with(Precision::Rounded, near)
        );
        assert_ne!(with(Precision::Exact, 10.0), with(Precision::Exact, near));
        assert_ne!(
            with(Precision::Rounded, 10.0),
            with(Precision::Rounded, 10.5)
        );
        assert_eq!(with(Precision::Exact, 10.0), exact(&10.0_f32));
        // What is no number has no step. It still counts, and differs from every number.
        let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX];
        for (index, one) in odd.iter().enumerate() {
            for other in &odd[index + 1..] {
                assert_ne!(
                    with(Precision::Rounded, *one),
                    with(Precision::Rounded, *other),
                    "{one} and {other}"
                );
            }
        }
    }

    proptest! {
        #[test]
        fn a_value_within_a_quarter_step_of_a_whole_step_rounds_to_it(
            whole in -1_000_000_i64..1_000_000,
            off in -0.249_f64..0.249,
        ) {
            let step = 0.125_f32;
            #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
            let value = ((whole as f64 + off) * f64::from(step)) as f32;
            prop_assert_eq!(steps(value, step), whole);
        }
    }
}
