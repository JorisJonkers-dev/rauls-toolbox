// SPDX-License-Identifier: GPL-3.0-only

//! One kind of thing that somebody can hold, with what sets it apart from others of its kind.

use nvdata_resolve::FormId;
use nvsim_core::{FormKind, Forms, HashState, StateHash};
use nvsim_save::{SaveError, SectionReader, SectionWriter};

/// What sets one thing apart from another with the same base form. Two things that are the same in all of it lie in one
/// stack, and two that differ in any of it do not: `[documented]`, claim C1 of `specs/inventory/stacks.md`.
///
/// `F` names a form: a [`FormId`] in play, and a key that lasts in a save. The README of the crate says how a new
/// property is added.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Details<F = FormId> {
    /// How good it still is. Without one it is whole.
    pub condition: Option<Condition>,
    /// Whose it is. Without one it belongs to whoever owns the place where it is: `[hypothesis]`, claim C25 of
    /// `specs/world/time-and-cell-reset.md`. Nothing here asks for the owner of a place yet.
    pub owner: Option<Owner<F>>,
}

/// A thing of a plugin as it is. Of all details these are the first in order.
impl<F> Default for Details<F> {
    fn default() -> Self {
        Self {
            condition: None,
            owner: None,
        }
    }
}

/// The condition of a thing: a part of a whole one, so 0.5 is half. `[documented]`, claim C4 of
/// `specs/inventory/stacks.md`. A record can have more than 1, and that is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Condition(
    /// The bits of an `f32` that is finite and not negative. Such numbers have the order of their bits.
    u32,
);

impl Condition {
    /// Nothing is missing.
    pub const WHOLE: Self = Self(1.0_f32.to_bits());

    /// A condition, unless the number is negative, infinite or no number.
    #[must_use]
    pub fn new(part: f32) -> Option<Self> {
        // The two zeros are one condition.
        let part = if part == 0.0 { 0.0 } else { part };
        (part.is_finite() && part >= 0.0).then(|| Self(part.to_bits()))
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> f32 {
        f32::from_bits(self.0)
    }
}

/// Whose a thing is: a person or a faction. `[documented]`, claims C23 and C24 of
/// `specs/world/time-and-cell-reset.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Owner<F = FormId> {
    /// The person or the faction.
    pub form: F,
    /// From which rank on a member of the faction counts as an owner. For a person it says nothing.
    pub rank: i32,
}

/// One kind of thing in play: the base form and the details.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Thing<F = FormId> {
    /// What it is.
    pub base: F,
    /// What sets it apart from others of that base form.
    pub details: Details<F>,
}

impl<F> Thing<F> {
    /// A thing of this base form as its plugin has it.
    pub fn plain(base: F) -> Self {
        let details = Details::default();
        Self { base, details }
    }
}

impl<F> Details<F> {
    /// The same with other names for the forms. An owner for whom there is no other name is forgotten, because a thing
    /// matters more to a player than whose it was.
    pub(crate) fn with_forms<G>(self, name: impl Fn(F) -> Option<G>) -> Details<G> {
        let owner = self.owner.and_then(|Owner { form, rank }| {
            let form = name(form)?;
            Some(Owner { form, rank })
        });
        let condition = self.condition;
        Details { condition, owner }
    }

    /// Writes the details, and the forms in them with `form`.
    pub(crate) fn write(
        &self,
        out: &mut SectionWriter,
        form: impl Fn(&F, &mut SectionWriter) -> Result<(), SaveError>,
    ) -> Result<(), SaveError> {
        out.bool(self.condition.is_some());
        if let Some(condition) = self.condition {
            out.f32(condition.get());
        }
        out.bool(self.owner.is_some());
        if let Some(owner) = &self.owner {
            form(&owner.form, out)?;
            out.i32(owner.rank);
        }
        Ok(())
    }

    /// Reads what [`Details::write`] wrote.
    pub(crate) fn read<'a>(
        input: &mut SectionReader<'a>,
        form: impl Fn(&mut SectionReader<'a>) -> Result<F, SaveError>,
    ) -> Result<Self, SaveError> {
        let mut details = Self::default();
        if input.bool()? {
            let part = input.f32()?;
            let condition = Condition::new(part);
            let condition =
                condition.ok_or_else(|| input.wrong(format!("{part} is no condition")))?;
            details.condition = Some(condition);
        }
        if input.bool()? {
            let form = form(input)?;
            let rank = input.i32()?;
            details.owner = Some(Owner { form, rank });
        }
        Ok(details)
    }
}

impl Thing {
    /// The same without what says nothing, so that equal things are equal however they are named: a whole condition, and
    /// the rank of an owner who is a person.
    pub(crate) fn tidy(mut self, forms: Forms<'_>) -> Self {
        let details = &mut self.details;
        details.condition = details.condition.filter(|part| *part != Condition::WHOLE);
        if let Some(owner) = &mut details.owner
            && !is_one_of(&[*b"FACT"], forms, owner.form)
        {
            owner.rank = 0;
        }
        self
    }
}

impl HashState for Details {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.condition.map(Condition::get));
        hash.put(&self.owner.map(|owner| owner.form));
        hash.put(&self.owner.map(|owner| owner.rank));
    }
}

impl HashState for Thing {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.base);
        hash.put(&self.details);
    }
}

/// The types of record that can be carried. `[documented]`: an entry of a container names one of these, a list, or one
/// of the three that stand fast (claim C2 of `specs/inventory/stacks.md`).
pub const CARRIED: [[u8; 4]; 12] = [
    *b"ALCH", *b"AMMO", *b"ARMO", *b"BOOK", *b"CCRD", *b"CHIP", *b"CMNY", *b"IMOD", *b"KEYM",
    *b"MISC", *b"NOTE", *b"WEAP",
];

/// The three types that the entry of a container can name as well, and that nobody can take up when one stands in the
/// world: `[hypothesis]`, claim C3 of the same page. A light with the mark can be carried is an exception there. The
/// mark is not read yet, so no light can be taken.
const FIXED: [[u8; 4]; 3] = [*b"LIGH", *b"MSTT", *b"STAT"];

fn is_one_of(kinds: &[[u8; 4]], forms: Forms<'_>, base: FormId) -> bool {
    let kind = forms.record_kind(base);
    kind.is_some_and(|kind| kinds.iter().any(|one| FormKind::new(*one) == kind))
}

/// Whether there is a base form with this id of which a container or a person can hold one.
pub(crate) fn can_be_held(forms: Forms<'_>, base: FormId) -> bool {
    is_one_of(&CARRIED, forms, base) || is_one_of(&FIXED, forms, base)
}

/// Whether somebody can take one of this base form that stands in the world.
pub(crate) fn can_be_taken(forms: Forms<'_>, base: FormId) -> bool {
    is_one_of(&CARRIED, forms, base)
}

/// Whether things of this base form have health that can be less than whole. `[documented]`, claim C9 of
/// `specs/inventory/stacks.md`, for things without health; that armour and weapons alone have some is how their records
/// are laid out.
pub(crate) fn has_health(forms: Forms<'_>, base: FormId) -> bool {
    is_one_of(&[*b"ARMO", *b"WEAP"], forms, base)
}

/// Whether there is a person or a faction with this id.
pub(crate) fn can_own(forms: Forms<'_>, form: FormId) -> bool {
    is_one_of(&[*b"NPC_", *b"FACT"], forms, form)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_condition_is_a_finite_number_that_is_not_negative() {
        for part in [-0.1, f32::NAN, f32::INFINITY] {
            assert_eq!(Condition::new(part), None);
        }
        assert_eq!(Condition::new(-0.0), Condition::new(0.0));
        let numbers = [0.0, 0.25, 0.5, 1.0, 100.0];
        let conditions = numbers.map(|part| Condition::new(part).unwrap());
        assert!(conditions.is_sorted());
        assert_eq!(conditions.map(Condition::get), numbers);
    }
}
