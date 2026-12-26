// SPDX-License-Identifier: GPL-3.0-only

//! What a state is made of, piece by piece, for whoever makes one number of a whole scene.
//!
//! Each kind of thing says it in its own file, below its fields, with [`digest!`]. So whoever adds a field sees that it has
//! to count, and nobody keeps a list for all kinds. `DigestBackend` of `nvengine-testkit` takes the pieces.

use std::sync::Arc;
use std::time::Duration;

use bevy::math::{Quat, Rect, Vec2, Vec3};
use nvdata_resolve::FormId;

/// The step of a place, a size and a distance in metres, about a millimetre. Up to 4096 metres from the middle the last
/// bit of a number is worth a quarter of it at most.
pub const PLACE: f32 = 1.0 / 1024.0;
/// The step of a direction, whose length is 1, of how many times as large as its model a thing is, and of the turn and the
/// size of a bone.
pub const DIRECTION: f32 = 1.0 / 4096.0;
/// The step of an angle in radians.
pub const ANGLE: f32 = 1.0 / 4096.0;
/// The step of half the width of something in the sky, in radians. For the sun and the moon that is about 1/215.
pub const WIDTH: f32 = 1.0 / 262_144.0;
/// The step of a colour, of which 1 is the white of the screen, of a magnitude, of a share from 0 to 1, and of what else
/// says how strong something is.
pub const LIGHT: f32 = 1.0 / 4096.0;

/// Takes the pieces of a state, one after the other.
pub trait Digester {
    /// A number with a fraction. It counts in whole steps of this size, because its last bit can differ between two
    /// processors.
    fn number(&mut self, number: f32, step: f32);

    /// A whole number: how many there are of something, which of several cases it is, or an id.
    fn whole(&mut self, number: u64);

    /// A text, such as the path of a file.
    fn text(&mut self, text: &str);
}

/// A state that says what it is made of.
pub trait Digest {
    /// Gives every piece of it, always in the same order. `step` is for numbers with a fraction. What has steps of its own
    /// or none does not look at it.
    fn digest(&self, step: f32, to: &mut dyn Digester);
}

/// Says what a state is made of: each of its fields, and the step of those that are numbers. When a field is missing here
/// it does not compile.
macro_rules! digest {
    ($state:ident { $($field:ident $(in $step:ident)?),+ $(,)? }) => {
        impl $crate::digest::Digest for $state {
            fn digest(&self, _: f32, to: &mut dyn $crate::digest::Digester) {
                let Self { $($field),+ } = self;
                // Without a step it is 0, with which no number can be taken.
                $($crate::digest::Digest::digest($field, 0.0 $(+ $step)?, to);)+
            }
        }
    };
}
pub(crate) use digest;

impl Digest for f32 {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        to.number(*self, step);
    }
}

impl Digest for Vec2 {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        self.to_array().digest(step, to);
    }
}

impl Digest for Vec3 {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        self.to_array().digest(step, to);
    }
}

impl Digest for Rect {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        self.min.digest(step, to);
        self.max.digest(step, to);
    }
}

/// It counts as the two directions that it gives, ahead and up, because two sets of numbers give the same rotation.
impl Digest for Quat {
    fn digest(&self, _: f32, to: &mut dyn Digester) {
        (*self * Vec3::NEG_Z).digest(DIRECTION, to);
        (*self * Vec3::Y).digest(DIRECTION, to);
    }
}

macro_rules! whole_numbers {
    ($($number:ty),+) => {$(
        impl Digest for $number {
            fn digest(&self, _: f32, to: &mut dyn Digester) {
                to.whole((*self).into());
            }
        }
    )+};
}

whole_numbers!(bool, u8, u16, u32, u64);

impl Digest for i32 {
    fn digest(&self, _: f32, to: &mut dyn Digester) {
        to.whole(i64::from(*self).cast_unsigned());
    }
}

impl Digest for Duration {
    fn digest(&self, _: f32, to: &mut dyn Digester) {
        to.whole(self.as_secs());
        to.whole(self.subsec_nanos().into());
    }
}

impl Digest for FormId {
    fn digest(&self, _: f32, to: &mut dyn Digester) {
        to.whole(self.as_u64());
    }
}

/// The path of a file.
impl Digest for str {
    fn digest(&self, _: f32, to: &mut dyn Digester) {
        to.text(self);
    }
}

impl<T: Digest + ?Sized> Digest for Arc<T> {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        (**self).digest(step, to);
    }
}

impl<T: Digest> Digest for Option<T> {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        to.whole(self.is_some().into());
        if let Some(state) = self {
            state.digest(step, to);
        }
    }
}

impl<T: Digest> Digest for [T] {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        to.whole(self.len() as u64);
        for state in self {
            state.digest(step, to);
        }
    }
}

impl<T: Digest> Digest for Vec<T> {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        self.as_slice().digest(step, to);
    }
}

/// A list that always has as many.
impl<T: Digest, const N: usize> Digest for [T; N] {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        for state in self {
            state.digest(step, to);
        }
    }
}
