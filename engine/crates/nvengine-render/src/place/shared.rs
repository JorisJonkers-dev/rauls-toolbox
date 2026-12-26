// SPDX-License-Identifier: GPL-3.0-only

//! What is long and seldom changes.

use std::ops::Deref;
use std::sync::Arc;

use crate::digest::{Digest, Digester};

/// Something that is too long to be compared piece by piece in every frame, such as all the grass of a cell.
///
/// The same `Arc` is the same thing, and then nobody looks inside. So whoever has nothing new gives the one of before
/// again.
#[derive(Debug)]
pub struct Shared<T: ?Sized>(pub Arc<T>);

impl<T: ?Sized> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T: PartialEq + ?Sized> PartialEq for Shared<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0 == other.0
    }
}

impl<T: ?Sized> Deref for Shared<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> From<Vec<T>> for Shared<[T]> {
    fn from(all: Vec<T>) -> Self {
        Self(all.into())
    }
}

impl<T: Digest + ?Sized> Digest for Shared<T> {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        self.0.digest(step, to);
    }
}
