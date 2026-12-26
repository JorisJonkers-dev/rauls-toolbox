// SPDX-License-Identifier: GPL-3.0-only

//! The values of a form in one fixed order, for its hash and for a save.
//!
//! A script changes a form as a whole, so a form is hashed, written and read. Each form says once in which order its
//! values are, in [`Walk`], and these three things follow from it. So none of them can forget a value that another has.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{HashState, StateHash, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

/// The most things that a list of a form can have in a save. It is far more than any plugin has, and keeps a damaged save
/// from asking for all the memory there is.
pub(crate) const MOST: u32 = 1 << 16;

/// A form whose values can be visited one after the other.
pub(crate) trait Walk: Clone + Default {
    /// Visits every value, always in the same order.
    fn walk(&mut self, by: &mut dyn Walker);
}

/// Whoever visits the values. It can change each of them.
pub(crate) trait Walker {
    /// How many things a list has.
    fn count(&mut self, value: &mut u32) {
        self.number(value);
    }

    fn byte(&mut self, value: &mut u8);
    fn number(&mut self, value: &mut u32);
    fn fraction(&mut self, value: &mut f32);
    fn text(&mut self, value: &mut Arc<str>);
    fn form(&mut self, value: &mut FormId);
}

/// Visits a mark.
pub(crate) fn mark(by: &mut dyn Walker, value: &mut bool) {
    let mut byte = u8::from(*value);
    by.byte(&mut byte);
    *value = byte != 0;
}

/// Visits how many things there are, and then each of them.
pub(crate) fn list<T: Default>(
    by: &mut dyn Walker,
    list: &mut Vec<T>,
    mut each: impl FnMut(&mut dyn Walker, &mut T),
) {
    let mut len = u32::try_from(list.len()).unwrap_or(u32::MAX);
    by.count(&mut len);
    list.resize_with(len as usize, T::default);
    for one in list {
        each(by, one);
    }
}

/// Visits whether there is something, and then what it is.
pub(crate) fn maybe<T>(
    by: &mut dyn Walker,
    value: &mut Option<T>,
    first: impl FnOnce() -> T,
    each: impl FnOnce(&mut dyn Walker, &mut T),
) {
    let mut there = value.is_some();
    mark(by, &mut there);
    if there {
        each(by, value.get_or_insert_with(first));
    } else {
        *value = None;
    }
}

/// Visits a form that need not be there.
pub(crate) fn maybe_form(by: &mut dyn Walker, value: &mut Option<FormId>) {
    maybe(by, value, || FormId::MAX, |by, form| by.form(form));
}

/// Visits a path that need not be there.
pub(crate) fn maybe_text(by: &mut dyn Walker, value: &mut Option<Arc<str>>) {
    maybe(by, value, || Arc::from(""), |by, text| by.text(text));
}

/// Hashes every value.
pub(crate) fn hash<W: Walk>(form: &W, hash: &mut StateHash) {
    form.clone().walk(&mut Hashing(hash));
}

/// Writes every value.
pub(crate) fn write<W: Walk>(
    form: &W,
    keys: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    let mut by = Writing {
        keys: &keys,
        out,
        done: Ok(()),
    };
    form.clone().walk(&mut by);
    by.done
}

/// Reads what [`write()`] wrote.
pub(crate) fn read<W: Walk>(
    input: &mut SectionReader<'_>,
    keys: SessionKeys<'_>,
) -> Result<W, SaveError> {
    let mut form = W::default();
    let mut by = Reading {
        keys: &keys,
        input,
        done: Ok(()),
    };
    form.walk(&mut by);
    by.done.map(|()| form)
}

struct Hashing<'h>(&'h mut StateHash);

impl Hashing<'_> {
    fn put(&mut self, value: &(impl HashState + ?Sized)) {
        self.0.put(value);
    }
}

impl Walker for Hashing<'_> {
    fn byte(&mut self, value: &mut u8) {
        self.put(value);
    }

    fn number(&mut self, value: &mut u32) {
        self.put(value);
    }

    fn fraction(&mut self, value: &mut f32) {
        self.put(value);
    }

    fn text(&mut self, value: &mut Arc<str>) {
        self.put(&**value);
    }

    fn form(&mut self, value: &mut FormId) {
        self.put(value);
    }
}

/// Writes until the first error.
struct Writing<'w, 'k> {
    keys: &'w SessionKeys<'k>,
    out: &'w mut SectionWriter,
    done: Result<(), SaveError>,
}

impl Walker for Writing<'_, '_> {
    fn count(&mut self, value: &mut u32) {
        if self.done.is_ok() && *value > MOST {
            self.done = Err(SaveError::TooLarge);
        }
        self.number(value);
    }

    fn byte(&mut self, value: &mut u8) {
        self.out.u8(*value);
    }

    fn number(&mut self, value: &mut u32) {
        self.out.u32(*value);
    }

    fn fraction(&mut self, value: &mut f32) {
        self.out.f32(*value);
    }

    fn text(&mut self, value: &mut Arc<str>) {
        if self.done.is_ok() {
            self.done = self.out.text(value);
        }
    }

    fn form(&mut self, value: &mut FormId) {
        if self.done.is_ok() {
            self.done = write_named(*value, self.keys, self.out);
        }
    }
}

/// Reads until the first error. Every value after it is as it was, and a list is empty.
struct Reading<'r, 'b, 'k> {
    keys: &'r SessionKeys<'k>,
    input: &'r mut SectionReader<'b>,
    done: Result<(), SaveError>,
}

impl<'b> Reading<'_, 'b, '_> {
    fn next<T>(
        &mut self,
        otherwise: T,
        read: impl FnOnce(&mut SectionReader<'b>, &SessionKeys<'_>) -> Result<T, SaveError>,
    ) -> T {
        if self.done.is_err() {
            return otherwise;
        }
        read(self.input, self.keys).unwrap_or_else(|error| {
            self.done = Err(error);
            otherwise
        })
    }
}

impl Walker for Reading<'_, '_, '_> {
    fn count(&mut self, value: &mut u32) {
        *value = self.next(0, |input, _| match input.u32()? {
            count if count > MOST => Err(input.wrong(format!("a list has {count} things"))),
            count => Ok(count),
        });
    }

    fn byte(&mut self, value: &mut u8) {
        *value = self.next(0, |input, _| input.u8());
    }

    fn number(&mut self, value: &mut u32) {
        *value = self.next(0, |input, _| input.u32());
    }

    fn fraction(&mut self, value: &mut f32) {
        *value = self.next(0.0, |input, _| input.f32());
    }

    fn text(&mut self, value: &mut Arc<str>) {
        *value = self.next(Arc::from(""), |input, _| input.text().map(Arc::from));
    }

    fn form(&mut self, value: &mut FormId) {
        *value = self.next(FormId::MAX, read_named);
    }
}
