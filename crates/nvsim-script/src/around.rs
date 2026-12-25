// SPDX-License-Identifier: GPL-3.0-only

//! What this domain asks of the ones beside it.

use nvdata_resolve::FormId;
use nvsim_core::Forms;

use crate::forms::holder;

/// The game around the scripts.
///
/// It exists so that this crate knows no other domain: the domains bind the bodies of their functions here, so none of
/// them can be asked from here. What joins the domains answers.
pub trait Around: Send + Sync + 'static {
    /// The object that a placed reference stands for.
    fn base(forms: Forms<'_>, reference: FormId) -> Option<FormId>;
}

/// The script of a form: its own, or else that of the object that it stands for. `[hypothesis]`: claim C12 of
/// `specs/script/bytecode.md`.
#[must_use]
pub fn script_of<A: Around>(forms: Forms<'_>, form: FormId) -> Option<FormId> {
    let own = holder::script(forms, form);
    own.or_else(|| holder::script(forms, A::base(forms, form)?))
}
