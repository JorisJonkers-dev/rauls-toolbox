// SPDX-License-Identifier: GPL-3.0-only

//! The look of a person with what comes from their templates, and the templates of a creature.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

use super::PersonLook;
use super::read::{found, marks};

const ENTRY: [u8; 4] = *b"LVLO";
const NOTHING: [u8; 4] = *b"LVLD";
const MARKS: [u8; 4] = *b"LVLF";

/// The mark of a levelled list that gives everything in it.
const GIVES_ALL: u64 = 4;

/// The most things that somebody starts with here. Lists that name each other in a wide tree could go on for ever otherwise.
const MOST_THINGS: usize = 1000;

/// The marks of a record that say what comes from the template `[documented]`: claim C17 of
/// `specs/script/jip-actors-1.md`.
const TAKES_TRAITS: u64 = 1;
pub(super) const TAKES_STATS: u64 = 2;
pub(super) const TAKES_MODEL: u64 = 64;
const TAKES_THINGS: u64 = 256;

/// How many templates of templates are followed. A circle of them ends here.
const LONGEST_CHAIN: usize = 64;

/// How a person looks: whose record says it for each part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look<'a> {
    /// The record with the sex, the race, the face, the hair, the eyes and the height.
    pub person: &'a PersonLook,
    /// The skeleton.
    pub skeleton: Option<&'a Arc<str>>,
    /// The person whose things they start with.
    pub things_of: FormId,
    /// What a list gives to them.
    luck: u64,
}

impl<'a> Look<'a> {
    /// The look of the person with this record, or nothing when it is no person.
    ///
    /// A template with a mark gives what the mark stands for, and its own template gives it when that has the mark too.
    /// That the traits are all that is seen of a body and a face is a `[hypothesis]`, claim C8. A template that is a list
    /// gives one of its people. Nobody draws them yet, so `luck` says which one, and with the same number it is the same
    /// one: whoever asks takes a number of the one who stands there.
    #[must_use]
    pub fn of(forms: Forms<'a>, base: FormId, luck: u64) -> Option<Self> {
        let part = |mark| source::<PersonLook>(forms, base, mark, luck);
        Some(Self {
            person: part(TAKES_TRAITS)?.1,
            skeleton: part(TAKES_MODEL)?.1.skeleton.as_ref(),
            things_of: part(TAKES_THINGS)?.0,
            luck,
        })
    }

    /// The things that they start with, one of each. A levelled list gives what it gives to somebody of the lowest level,
    /// and the same number gives the same things. It is not what the simulation draws for whoever looks into their pockets,
    /// because it says nothing of that before somebody does.
    #[must_use]
    pub fn things(&self, forms: Forms<'_>) -> Vec<FormId> {
        let of = forms.get::<PersonLook>(self.things_of);
        let mut left: Vec<_> = of.map_or(&[][..], |person| &person.things).to_vec();
        left.reverse();
        let (mut things, mut turn) = (Vec::new(), 0);
        while let Some(thing) = left.pop() {
            turn += 1;
            if turn > MOST_THINGS {
                break;
            }
            let Some(list) = forms.get::<Goods>(thing) else {
                things.push(thing);
                continue;
            };
            if below(self.luck, turn + MOST_THINGS, 100) < list.nothing {
                continue;
            }
            if list.all {
                left.extend(list.entries.iter().rev().map(|(_, thing)| *thing));
            } else {
                left.extend(list.one(self.luck, turn));
            }
        }
        things
    }
}

/// A record of which parts can come from a template.
pub(super) trait FromTemplate: Form {
    /// The levelled list that can be the template.
    type List: Form + Gives;

    /// The template, when the record names one that gives what this mark stands for.
    fn template(&self, mark: u64) -> Option<FormId>;
}

impl FromTemplate for PersonLook {
    type List = People;

    fn template(&self, mark: u64) -> Option<FormId> {
        self.template.filter(|_| self.takes & mark != 0)
    }
}

/// The record that has what the mark stands for: that of a person for a person, and that of a creature for a creature.
pub(super) fn source<L: FromTemplate>(
    forms: Forms<'_>,
    base: FormId,
    mark: u64,
    luck: u64,
) -> Option<(FormId, &L)> {
    let own = (base, forms.get::<L>(base)?);
    let mut from = own;
    for step in 0..LONGEST_CHAIN {
        let template = from.1.template(mark);
        let next = template.and_then(|template| one_of::<L::List>(forms, template, luck, step));
        match next.and_then(|id| Some((id, forms.get(id)?))) {
            Some(next) => from = next,
            None => return Some(from),
        }
    }
    // The templates go in a circle.
    Some(own)
}

/// The template itself, or one of those in it when it is a list, or a list of lists.
fn one_of<L: Form + Gives>(
    forms: Forms<'_>,
    template: FormId,
    luck: u64,
    step: usize,
) -> Option<FormId> {
    let mut one = template;
    for deep in 0..LONGEST_CHAIN {
        let Some(list) = forms.get::<L>(one) else {
            return Some(one);
        };
        one = list.one(luck, step + deep)?;
    }
    None
}

/// What gives one of several.
pub(super) trait Gives {
    /// One of the entries of the lowest level. They are there whatever the level of the player is.
    fn one(&self, luck: u64, turn: usize) -> Option<FormId>;
}

/// A levelled list of people, creatures or things, by the type of its record as a number: claims C1 to C4 of
/// `specs/inventory/leveled-lists.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct List<const KIND: u32> {
    /// In how many of a hundred cases it gives nothing.
    nothing: u64,
    /// It gives everything that is in it.
    all: bool,
    /// Each with the level from which on it is given.
    entries: Vec<(u64, FormId)>,
}

type People = List<{ u32::from_be_bytes(*b"LVLN") }>;
pub(super) type Creatures = List<{ u32::from_be_bytes(*b"LVLC") }>;
type Goods = List<{ u32::from_be_bytes(*b"LVLI") }>;

impl<const KIND: u32> Gives for List<KIND> {
    fn one(&self, luck: u64, turn: usize) -> Option<FormId> {
        let lowest = self.entries.iter().map(|(level, _)| *level).min()?;
        let there = self.entries.iter().filter(|(level, _)| *level == lowest);
        let there: Vec<_> = there.collect();
        let place = below(luck, turn, u64::try_from(there.len()).ok()?);
        Some(there[usize::try_from(place).ok()?].1)
    }
}

/// A number below `end` that is always the same one for the same luck and turn.
fn below(luck: u64, turn: usize, end: u64) -> u64 {
    let turn = u64::try_from(turn).unwrap_or_default().wrapping_add(1);
    let mixed =
        (luck ^ turn.wrapping_mul(0xA24B_AED4_963E_E407)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mixed = (mixed ^ (mixed >> 32)).wrapping_mul(0x9FB2_1C65_1E98_DF25);
    (mixed >> 32) % end.max(1)
}

impl<const KIND: u32> Form for List<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let mut entries = Vec::new();
        for subrecord in record.subrecords().iter().filter(|sub| sub.sig == ENTRY) {
            let entry = record.decode(subrecord)?;
            let level = marks(entry.field("level"));
            let form = entry.field("reference");
            let form = form.and_then(|form| found(record, ENTRY, form));
            entries.extend(form.map(|form| (level, form)));
        }
        Ok(Self {
            nothing: marks(record.value(NOTHING)?.as_ref()),
            all: marks(record.value(MARKS)?.as_ref()) & GIVES_ALL != 0,
            entries,
        })
    }
}

pub fn register(kinds: &mut FormKinds) {
    kinds.add::<People>();
    kinds.add::<Creatures>();
    kinds.add::<Goods>();
}
