// SPDX-License-Identifier: GPL-3.0-only

//! The capability `inventory`: what people and containers hold.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;

use crate::CallError;

/// Asks and changes what somebody holds, for a script.
///
/// It exists so that a script changes it with the functions that a command uses, and with their checks (D13 of
/// `docs/design/README.md`): the domain of the items implements it. A script names the base form of a thing and nothing
/// else about it. `quiet` says that the player sees no message.
///
/// Every function returns [`CallError::Failed`] with the reason when the id belongs to no container and to nobody, and
/// when a change is refused. Nothing is changed then. Who has nothing of a thing has 0 of it, and that is no fault.
#[allow(clippy::missing_errors_doc)]
pub trait Inventory {
    /// How many things of a base form somebody holds, whatever sets them apart. What a container starts with is worked
    /// out now when nobody has looked into it before, so this can write.
    fn count(&mut self, holder: FormId, item: FormId) -> Result<u32, CallError>;

    /// Makes things and gives them to somebody. For a levelled list that is what the list gives.
    fn add(
        &mut self,
        holder: FormId,
        item: FormId,
        count: u32,
        quiet: bool,
    ) -> Result<(), CallError>;

    /// Destroys things that somebody holds, or all of them when there are not so many.
    fn remove(
        &mut self,
        holder: FormId,
        item: FormId,
        count: u32,
        quiet: bool,
    ) -> Result<(), CallError>;
}

/// Everybody holds nothing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NullInventory;

impl Inventory for NullInventory {
    fn count(&mut self, _: FormId, _: FormId) -> Result<u32, CallError> {
        Ok(0)
    }

    fn add(&mut self, _: FormId, _: FormId, _: u32, _: bool) -> Result<(), CallError> {
        Ok(())
    }

    fn remove(&mut self, _: FormId, _: FormId, _: u32, _: bool) -> Result<(), CallError> {
        Ok(())
    }
}

/// Keeps what everybody holds, and gives it back when it is asked.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RecordingInventory {
    /// How many of a thing somebody holds: the holder, then the base form. A test fills it.
    pub held: BTreeMap<(FormId, FormId), u32>,
    /// Those who have no room for anything and give nothing away.
    pub refuse: Vec<FormId>,
    /// What the player saw no message about: the holder, then the base form.
    pub quiet: Vec<(FormId, FormId)>,
}

impl RecordingInventory {
    fn changed(
        &mut self,
        of: (FormId, FormId),
        quiet: bool,
        now: impl FnOnce(u32) -> u32,
    ) -> Result<(), CallError> {
        if self.refuse.contains(&of.0) {
            return Err(CallError::Failed(format!("{} refuses", of.0)));
        }
        let count = self.held.entry(of).or_default();
        *count = now(*count);
        if quiet {
            self.quiet.push(of);
        }
        Ok(())
    }
}

impl Inventory for RecordingInventory {
    fn count(&mut self, holder: FormId, item: FormId) -> Result<u32, CallError> {
        Ok(self.held.get(&(holder, item)).copied().unwrap_or(0))
    }

    fn add(
        &mut self,
        holder: FormId,
        item: FormId,
        count: u32,
        quiet: bool,
    ) -> Result<(), CallError> {
        self.changed((holder, item), quiet, |has| has.saturating_add(count))
    }

    fn remove(
        &mut self,
        holder: FormId,
        item: FormId,
        count: u32,
        quiet: bool,
    ) -> Result<(), CallError> {
        self.changed((holder, item), quiet, |has| has.saturating_sub(count))
    }
}
