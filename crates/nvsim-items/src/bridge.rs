// SPDX-License-Identifier: GPL-3.0-only

//! What a script function gets of this domain.

use std::cell::RefCell;

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal};
use nvsim_script::CallError;
use nvsim_script::capabilities::Inventory;

use crate::ItemEvent;
use crate::stores::held::{add_any, count_of, remove_any};

/// The bridge of the capability `inventory`: a script changes what somebody holds with the functions of this domain,
/// through the change of the tick in which it runs.
#[derive(Clone, Copy)]
pub struct ScriptInventory<'s, 'a, E>(&'s RefCell<Change<'a, E>>);

impl<'s, 'a, E> ScriptInventory<'s, 'a, E> {
    /// The bridge of a script that writes through this change.
    #[must_use]
    pub const fn new(script: &'s RefCell<Change<'a, E>>) -> Self {
        Self(script)
    }
}

impl<E: From<ItemEvent>> Inventory for ScriptInventory<'_, '_, E> {
    fn count(&mut self, holder: FormId, item: FormId) -> Result<u32, CallError> {
        count_of(&mut self.0.borrow_mut(), holder, item).map_err(told)
    }

    fn add(
        &mut self,
        holder: FormId,
        item: FormId,
        count: u32,
        quiet: bool,
    ) -> Result<(), CallError> {
        let change = &mut self.0.borrow_mut();
        add_any(change, holder, item, count, quiet).map_err(told)
    }

    fn remove(
        &mut self,
        holder: FormId,
        item: FormId,
        count: u32,
        quiet: bool,
    ) -> Result<(), CallError> {
        let change = &mut self.0.borrow_mut();
        let removed = remove_any(change, holder, item, count, quiet);
        removed.map(|_| ()).map_err(told)
    }
}

/// A script is told what the sender of a command is told.
#[allow(clippy::needless_pass_by_value)]
fn told(refusal: Refusal) -> CallError {
    CallError::Failed(refusal.to_string())
}
