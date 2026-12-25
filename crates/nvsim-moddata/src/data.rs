// SPDX-License-Identifier: GPL-3.0-only

//! What one mod keeps.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_resolve::{FormId, FormKey};
use nvsim_core::{HashState, Precision, StateHash};

use crate::limits::{DataLimits, MOST_SOURCE};
use crate::problem::DataProblem;
use crate::schema::{Each, Field, Schema};
use crate::value::DataValue;

/// What some values are about.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// The game.
    Game,
    /// A form.
    Form(FormId),
    /// A form that is not there now, because its plugin is missing or no longer has it. Nobody can name it in play, and
    /// its data is back when the form is.
    Gone(FormKey),
}

/// The values of a mod: what each is about, then the values by their names.
pub type Values = BTreeMap<Place, BTreeMap<String, DataValue>>;

/// Where a mod came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameFrom {
    /// The place, such as a page of a site, in the words of whoever installed the mod. Two mods with one id are told
    /// apart by it.
    pub source: String,
    /// The version of the mod. It is only here to be read: nothing is decided by it.
    pub version: String,
}

/// How much a mod keeps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Used {
    /// How many values.
    pub values: u32,
    /// How many bytes, counted as [`DataLimits`] says.
    pub bytes: u64,
}

impl Used {
    fn with(self, name: &str, value: &DataValue) -> Self {
        Self {
            values: self.values.saturating_add(1),
            bytes: self.bytes.saturating_add(size(name, value)),
        }
    }

    fn without(self, name: &str, value: &DataValue) -> Self {
        Self {
            values: self.values.saturating_sub(1),
            bytes: self.bytes.saturating_sub(size(name, value)),
        }
    }
}

const fn size(name: &str, value: &DataValue) -> u64 {
    name.len() as u64 + value.bytes()
}

/// Everything that one mod keeps, with what it declared about it. Every value fits the schema.
#[derive(Debug, Clone, PartialEq)]
pub struct Data {
    schema: Schema,
    came_from: CameFrom,
    limits: DataLimits,
    values: Values,
    /// It follows from the values.
    used: Used,
    as_read: AsRead,
}

/// The bytes that data was read from, until it changes. A save gets them back as they were, so what a mod left behind
/// is the same after any number of saves, whichever plugins are there.
///
/// They say nothing that the values do not, so they decide neither whether data is equal nor its hash: a game that was
/// loaded is the game that was saved.
#[derive(Clone, Default)]
struct AsRead(Option<Arc<[u8]>>);

impl PartialEq for AsRead {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl fmt::Debug for AsRead {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let length = self.0.as_ref().map(|bytes| bytes.len());
        write!(f, "AsRead({length:?})")
    }
}

impl Data {
    /// These values under this schema. They can be more than the limits, which hold back only what is added.
    pub(crate) fn new(
        schema: Schema,
        came_from: CameFrom,
        limits: DataLimits,
        values: Values,
    ) -> Result<Self, DataProblem> {
        if came_from.source.len() > MOST_SOURCE || came_from.version.len() > MOST_SOURCE {
            return Err(DataProblem::BadSource);
        }
        let mut data = Self {
            schema,
            came_from,
            limits: limits.min(DataLimits::MOST),
            values: Values::new(),
            used: Used::default(),
            as_read: AsRead::default(),
        };
        for (place, named) in values {
            for (name, value) in named {
                let value = data.fits(&place, &name, value)?;
                data.put(place.clone(), &name, value);
            }
        }
        Ok(data)
    }

    /// The same values for a mod that stated this about itself.
    pub(crate) fn stated(
        &self,
        came_from: CameFrom,
        limits: DataLimits,
    ) -> Result<Self, DataProblem> {
        let empty = Self::new(self.schema.clone(), came_from, limits, Values::new())?;
        Ok(Self {
            values: self.values.clone(),
            used: self.used,
            ..empty
        })
    }

    /// What the mod declared.
    #[must_use]
    pub const fn schema(&self) -> &Schema {
        &self.schema
    }

    /// Where the mod came from.
    #[must_use]
    pub const fn came_from(&self) -> &CameFrom {
        &self.came_from
    }

    /// How much it can keep.
    #[must_use]
    pub const fn limits(&self) -> DataLimits {
        self.limits
    }

    /// Every value. Nothing is empty in it: what is about a form without a value is not there.
    #[must_use]
    pub const fn values(&self) -> &Values {
        &self.values
    }

    /// How much it keeps.
    #[must_use]
    pub const fn used(&self) -> Used {
        self.used
    }

    /// The value under a name: that of the game, or that of a form. `None` when there is none yet.
    ///
    /// # Errors
    ///
    /// Returns the [`DataProblem`] when the mod did not declare the name like that.
    pub fn get(&self, form: Option<FormId>, name: &str) -> Result<Option<&DataValue>, DataProblem> {
        let place = form.map_or(Place::Game, Place::Form);
        self.declared(&place, name)?;
        Ok(self.values.get(&place).and_then(|named| named.get(name)))
    }

    /// The digest of all of it. Two machines with the same digest have the same data.
    #[must_use]
    pub fn digest(&self) -> Sha256 {
        let mut hash = StateHash::new(Precision::Exact);
        hash.put(self);
        hash.finish()
    }

    /// The same data, which was read from these bytes.
    pub(crate) fn read_from(self, bytes: &[u8]) -> Self {
        let as_read = AsRead(Some(bytes.into()));
        Self { as_read, ..self }
    }

    /// The bytes that it was read from, when nothing changed since.
    pub(crate) fn as_read(&self) -> Option<&[u8]> {
        self.as_read.0.as_deref()
    }

    /// Refuses a mod that has another schema than the data, or came from somewhere else.
    ///
    /// # Errors
    ///
    /// Returns [`DataProblem::OtherSource`], [`DataProblem::OtherSchema`] or [`DataProblem::SameVersion`].
    pub fn fits_mod(&self, schema: &Schema, came_from: &CameFrom) -> Result<(), DataProblem> {
        let (kept, now) = (&self.came_from.source, &came_from.source);
        if kept != now {
            let (kept, now) = (kept.clone(), now.clone());
            return Err(DataProblem::OtherSource { kept, now });
        }
        let (kept, now) = (self.schema.version(), schema.version());
        if kept != now {
            return Err(DataProblem::OtherSchema { kept, now });
        }
        if self.schema != *schema {
            return Err(DataProblem::SameVersion(now));
        }
        Ok(())
    }

    /// Refuses what this program or the player allows no mod, for data that comes in the place of `before`.
    pub(crate) fn within_limits(&self, before: Used) -> Result<(), DataProblem> {
        // Data that is over a limit, because that was larger once, is kept as long as it does not grow.
        if self.used.values > before.values || self.used.bytes > before.bytes {
            self.limits.hold(self.used)?;
        }
        Ok(())
    }

    /// What the mod declared under a name, when that is for this place.
    fn declared(&self, place: &Place, name: &str) -> Result<Field, DataProblem> {
        let Some(field) = self.schema.fields().get(name) else {
            return Err(DataProblem::Undeclared(name.to_owned()));
        };
        match (field.each, place) {
            (Each::Form, Place::Game) => Err(DataProblem::NeedsForm(name.to_owned())),
            (Each::Game, Place::Form(_) | Place::Gone(_)) => {
                Err(DataProblem::TakesNoForm(name.to_owned()))
            }
            _ => Ok(*field),
        }
    }

    /// The value as it is kept, when the mod declared it like that.
    fn fits(&self, place: &Place, name: &str, value: DataValue) -> Result<DataValue, DataProblem> {
        let (declared, given) = (self.declared(place, name)?.kind, value.kind());
        if declared != given {
            return Err(DataProblem::WrongKind {
                name: name.to_owned(),
                declared,
                given,
            });
        }
        value.kept()
    }

    /// The value as it is kept, when it fits and there is room for it. `None` when it is there already.
    pub(crate) fn room_for(
        &self,
        place: &Place,
        name: &str,
        value: DataValue,
    ) -> Result<Option<DataValue>, DataProblem> {
        let value = self.fits(place, name, value)?;
        let before = self.values.get(place).and_then(|named| named.get(name));
        if before == Some(&value) {
            return Ok(None);
        }
        let without = before.map_or(self.used, |before| self.used.without(name, before));
        let used = without.with(name, &value);
        // A mod that is over a limit, because that was larger once, can still make its values smaller.
        if used.values > self.used.values || used.bytes > self.used.bytes {
            self.limits.hold(used)?;
        }
        Ok(Some(value))
    }

    /// Puts a value in that was checked.
    pub(crate) fn put(&mut self, place: Place, name: &str, value: DataValue) {
        self.as_read = AsRead::default();
        self.used = self.used.with(name, &value);
        let named = self.values.entry(place).or_default();
        if let Some(before) = named.insert(name.to_owned(), value) {
            self.used = self.used.without(name, &before);
        }
    }

    /// Takes a value away.
    pub(crate) fn take(&mut self, place: &Place, name: &str) {
        self.as_read = AsRead::default();
        let Some(named) = self.values.get_mut(place) else {
            return;
        };
        if let Some(before) = named.remove(name) {
            self.used = self.used.without(name, &before);
        }
        if named.is_empty() {
            self.values.remove(place);
        }
    }
}

impl HashState for Data {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.schema);
        hash.put(&self.came_from.source);
        hash.put(&self.came_from.version);
        hash.put(&self.limits.values);
        hash.put(&self.limits.bytes);
        hash.len(self.values.len());
        for (place, named) in &self.values {
            match place {
                Place::Game => hash.put(&0_u8),
                Place::Form(form) => {
                    hash.put(&1_u8);
                    hash.put(form);
                }
                Place::Gone(key) => {
                    hash.put(&2_u8);
                    hash.put(key.plugin.as_str());
                    hash.put(&key.local.get());
                }
            }
            hash.len(named.len());
            for (name, value) in named {
                hash.put(name);
                hash.put(value);
            }
        }
    }
}
