// SPDX-License-Identifier: GPL-3.0-only

//! What this domain asks of the ones beside it.

use std::cell::RefCell;

use nvdata_resolve::FormId;
use nvsim_core::{Change, Forms};

use crate::ScriptEvent;
use crate::capabilities::World;
use crate::forms::holder;

/// The game around the scripts.
///
/// It exists so that this crate knows no other domain: the domains bind the bodies of their functions here, so none of
/// them can be asked from here. What joins the domains answers.
pub trait Around: Send + Sync + 'static {
    /// What can happen in the game.
    type Event: From<ScriptEvent>;

    /// The object that a placed reference stands for.
    fn base(forms: Forms<'_>, reference: FormId) -> Option<FormId>;

    /// Every reference, also those that were made in play, in the order of their ids.
    fn references(forms: Forms<'_>) -> impl Iterator<Item = FormId>;

    /// Whether a reference is in the world now.
    fn is_placed(change: &Change<'_, Self::Event>, reference: FormId) -> bool;

    /// The bridge to the world for a script that writes through this change.
    fn world(script: &RefCell<Change<'_, Self::Event>>) -> impl World;
}

/// The script of a form: its own, or else that of the object that it stands for. `[hypothesis]`: claim C12 of
/// `specs/script/bytecode.md`.
#[must_use]
pub fn script_of<A: Around>(forms: Forms<'_>, form: FormId) -> Option<FormId> {
    let own = holder::script(forms, form);
    own.or_else(|| holder::script(forms, A::base(forms, form)?))
}
