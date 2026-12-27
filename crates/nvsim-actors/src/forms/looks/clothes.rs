// SPDX-License-Identifier: GPL-3.0-only

//! What somebody can wear.

use std::ops::{BitOr, BitOrAssign};
use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

use super::parts::{OtherTexture, others};
use super::read::{form, forms as forms_of, marks, model, number};

const PLACES: [u8; 4] = *b"BMDT";
const MODELS: [[u8; 4]; 2] = [*b"MODL", *b"MOD3"];
const OTHERS: [[u8; 4]; 2] = [*b"MODS", *b"MO3S"];
const MORE: [u8; 4] = *b"BIPL";
const GUARD: [u8; 4] = *b"DNAM";
const DATA: [u8; 4] = *b"DATA";
const ENTRY: [u8; 4] = *b"LNAM";

/// Places on a body, one bit for each `[documented]`: claim C5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct Slots(pub u32);

impl Slots {
    /// The whole head.
    pub const HEAD: Self = Self(1);
    /// The hair.
    pub const HAIR: Self = Self(1 << 1);
    /// The body without its hands.
    pub const BODY: Self = Self(1 << 2);
    /// The left and the right hand.
    pub const HANDS: [Self; 2] = [Self(1 << 3), Self(1 << 4)];
    /// A band around the head, and a hat.
    pub const BAND: Self = Self(1 << 9);
    /// See [`Slots::BAND`].
    pub const HAT: Self = Self(1 << 10);

    /// Whether the two have a place in common.
    #[must_use]
    pub const fn meets(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

impl BitOr for Slots {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl BitOrAssign for Slots {
    fn bitor_assign(&mut self, other: Self) {
        *self = *self | other;
    }
}

/// Something to wear (`ARMO`), or a piece that comes with it (`ARMA`): claim C5.
#[derive(Debug, Clone, PartialEq)]
pub struct Garment {
    /// The places that it covers.
    pub covers: Slots,
    /// The models on the body of a man and of a woman.
    models: [Option<Arc<str>>; 2],
    textures: [Vec<OtherTexture>; 2],
    /// A list of the pieces that come with it.
    more: Option<FormId>,
    /// How much it holds off and what it costs, from which follows what somebody puts on: claim C7.
    pub(super) guards: [f32; 2],
    pub(super) value: i64,
}

impl Garment {
    /// The garment of this record, when it is one.
    #[must_use]
    pub fn of(forms: Forms<'_>, id: FormId) -> Option<&Self> {
        forms.get::<Whole>(id).map(|of| &of.0)
    }

    /// It and the pieces that come with it, each with a model of its own.
    pub fn pieces<'a>(&'a self, forms: Forms<'a>) -> impl Iterator<Item = &'a Self> {
        let list = self.more.and_then(|more| forms.get::<List>(more));
        let more = list.into_iter().flat_map(|list| &list.0);
        std::iter::once(self).chain(more.filter_map(move |id| Some(&forms.get::<Piece>(*id)?.0)))
    }

    /// The places that it covers with all its pieces.
    #[must_use]
    pub fn covers(&self, forms: Forms<'_>) -> Slots {
        let covers = self.pieces(forms).map(|piece| piece.covers);
        covers.fold(Slots::default(), BitOr::bitor)
    }

    /// The model on the body of a man or a woman with the textures that it has instead of its own. A garment with one
    /// model has it on both: claim C6.
    #[must_use]
    pub fn on(&self, is_female: bool) -> Option<(&Arc<str>, &[OtherTexture])> {
        let of = |sex: usize| Some((self.models[sex].as_ref()?, &self.textures[sex][..]));
        let own = usize::from(is_female);
        of(own).or_else(|| of(1 - own))
    }

    fn read(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let places = record.value(PLACES)?;
        let covers = marks(places.as_ref().and_then(|value| value.field("biped_flags")));
        let guard = record.value(GUARD)?;
        let guard = |name| match guard.as_ref().and_then(|guard| guard.field(name)) {
            // Hundredths, of which there are no more than an `f32` holds.
            #[allow(clippy::cast_precision_loss)]
            Some(Value::Signed(hundredths)) => *hundredths as f32 / 100.0,
            value => number(value).unwrap_or_default(),
        };
        let guards = ["dt", "dr"].map(guard);
        let value = record.value(DATA)?;
        let value = match value.as_ref().and_then(|data| data.field("value")) {
            Some(Value::Signed(value)) => *value,
            _ => 0,
        };
        let [man, woman] = MODELS;
        let [his, hers] = OTHERS;
        Ok(Self {
            covers: Slots(u32::try_from(covers).unwrap_or_default()),
            models: [model(record, man)?, model(record, woman)?],
            textures: [others(record, his)?, others(record, hers)?],
            more: form(record, MORE)?,
            guards,
            value,
        })
    }
}

/// A garment by the type of its record as a number, because Rust takes no text there.
#[derive(Debug, Clone, PartialEq)]
struct Of<const KIND: u32>(Garment);

type Whole = Of<{ u32::from_be_bytes(*b"ARMO") }>;
type Piece = Of<{ u32::from_be_bytes(*b"ARMA") }>;

impl<const KIND: u32> Form for Of<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        Garment::read(record).map(Self)
    }
}

/// A list of forms (`FLST`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct List(Vec<FormId>);

impl Form for List {
    const KIND: FormKind = FormKind::new(*b"FLST");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        forms_of(record, ENTRY).map(Self)
    }
}

pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Whole>();
    kinds.add::<Piece>();
    kinds.add::<List>();
}
