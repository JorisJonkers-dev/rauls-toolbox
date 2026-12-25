// SPDX-License-Identifier: GPL-3.0-only

//! What play changed of the forms of plugins.

mod section;
#[cfg(test)]
mod tests;

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_save::{
    Opened, Packed, SaveError, SaveSection as _, SectionReader, SectionWriter, SessionKeys, Upgrade,
};

pub use section::{OverridesSection, RestoredOverrides};

use super::{Form, FormKind, FormTable};
use crate::event::Origin;
use crate::hash::{HashState, Precision, StateHash};
use crate::ids::Tick;
use crate::store::Store;

/// A form that play can change, for a script function that sets a property of an object. Its kind is added with
/// [`FormKinds::add_changeable`](super::FormKinds::add_changeable).
///
/// A save holds the whole form, so this says how one is written. `write` and `read` do the same steps in the same order.
/// The [`HashState`] of the form has to see every value that `write` writes: a change that it does not see counts as none.
pub trait ChangeableForm: Form + HashState {
    /// The steps between the versions of these bytes. A form starts with version 1 and no step. A change of the bytes is
    /// one step more, which makes the new version from the one before it.
    const UPGRADES: &'static [Upgrade] = &[];

    /// Writes the form. The forms that it names go through [`write_named`](crate::write_named).
    ///
    /// # Errors
    ///
    /// Returns the first error of `out`.
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError>;

    /// Reads what [`ChangeableForm::write`] wrote. The forms that it names go through
    /// [`read_named`](crate::read_named). When the plugin of one is missing, that is no error here: the change then sleeps
    /// and what this returned is not used.
    ///
    /// # Errors
    ///
    /// Returns the first error of `input`, and [`SectionReader::wrong`] for a value that cannot be.
    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Self, SaveError>;
}

/// A changed form whose type is not known.
pub(super) trait Changed: Any + Send + Sync {
    fn kind(&self) -> FormKind;
    fn hash_state(&self, hash: &mut StateHash);
    fn packed(&self, keys: SessionKeys<'_>) -> Result<Packed, SaveError>;
}

impl<F: ChangeableForm> Changed for F {
    fn kind(&self) -> FormKind {
        F::KIND
    }

    fn hash_state(&self, hash: &mut StateHash) {
        HashState::hash_state(self, hash);
    }

    fn packed(&self, keys: SessionKeys<'_>) -> Result<Packed, SaveError> {
        let version = F::UPGRADES.iter().fold(1, |version, _| version + 1);
        Packed::new(version, |out| self.write(&keys, out))
    }
}

/// The kind and the form.
impl HashState for Arc<dyn Changed> {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(self.kind().signature().as_slice());
        (**self).hash_state(hash);
    }
}

/// Whether both are the same state, in every bit.
fn same(one: &dyn Changed, other: &dyn Changed) -> bool {
    let digest = |form: &dyn Changed| {
        let mut hash = StateHash::new(Precision::Exact);
        form.hash_state(&mut hash);
        hash.finish()
    };
    digest(one) == digest(other)
}

/// A changed form that was read from a save.
type Read = Opened<Arc<dyn Changed>>;

/// What the core does with a kind of form that play can change, without knowing its type.
#[derive(Clone, Copy)]
pub(super) struct Codec {
    /// What the plugins say.
    of_plugin: for<'a> fn(&'a FormTable, FormId) -> Option<&'a dyn Changed>,
    /// Opens the bytes of a save.
    open: fn(&Packed, SessionKeys<'_>) -> Result<Read, SaveError>,
}

impl Codec {
    pub(super) fn of<F: ChangeableForm>() -> Self {
        Self {
            of_plugin: |table, id| table.get::<F>(id).map(|form| form as &dyn Changed),
            open: |packed, keys| {
                packed.open(OverridesSection::ID, F::UPGRADES, keys, |input| {
                    Ok(Arc::new(F::read(input, &keys)?) as Arc<dyn Changed>)
                })
            },
        }
    }
}

/// The forms of plugins that play changed, each as a whole. [`Forms`](super::Forms) looks here first, and the
/// [`FormTable`] stays as it is.
///
/// Only a form that is not as its plugin has it is in here. It is state, so it is hashed, and it has a section of its own
/// in a save, the [`OverridesSection`].
#[derive(Clone, Default)]
pub struct Overrides {
    forms: Store<Arc<dyn Changed>>,
}

/// What is there before the first change.
pub(super) static NONE: Overrides = Overrides {
    forms: Store::new(),
};

impl fmt::Debug for Overrides {
    /// The changed forms, each with its kind.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let forms = self.forms.iter().map(|(id, form)| (id, form.kind()));
        f.debug_map().entries(forms).finish()
    }
}

impl Overrides {
    /// Whether every form is as its plugin has it.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.forms.is_empty()
    }

    pub(super) fn get<F: Form>(&self, id: FormId) -> Option<&F> {
        let form = self.forms.get(id).filter(|form| form.kind() == F::KIND)?;
        let form: &dyn Any = &**form;
        Some(form.downcast_ref().unwrap_or_else(|| {
            let name = std::any::type_name::<F>();
            panic!(
                "a form of the kind {} was changed and is not `{name}`",
                F::KIND
            )
        }))
    }

    /// Changes a form of `table`. It is gone from here when that makes it what its plugin says. Returns whether there is
    /// a form of this kind with this id.
    pub(crate) fn change<F: ChangeableForm>(
        &mut self,
        table: &FormTable,
        id: FormId,
        form: F,
        (tick, by): (Tick, &Origin),
    ) -> bool {
        let Some(of_plugin) = table.get::<F>(id) else {
            return false;
        };
        let mut forms = self.forms.at(tick, by);
        if same(of_plugin, &form) {
            forms.remove(id);
        } else {
            forms.insert(id, Arc::new(form));
        }
        true
    }

    /// Forgets which forms changed up to the end of `tick`.
    pub(crate) fn forget_through(&mut self, tick: Tick) {
        self.forms.forget_through(tick);
    }
}

impl HashState for Overrides {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.len(self.forms.len());
        for (id, form) in self.forms.iter() {
            hash.put(&id);
            hash.put(form);
        }
    }
}
