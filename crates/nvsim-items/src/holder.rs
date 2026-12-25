// SPDX-License-Identifier: GPL-3.0-only

//! Who can hold things.

use nvdata_resolve::FormId;
use nvsim_core::{Change, FormKind, Forms, Store};
use nvsim_world::forms::reference::ReferenceForm;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::{Position, Space};

use crate::forms::person;

const CONTAINER: FormKind = FormKind::new(*b"CONT");

/// The base form of a container or a person that is in the world. Nobody else holds something.
///
/// The player is a person like others, so he needs a record of his own. The simulation has no other player yet.
pub(crate) fn holder_base<E>(change: &Change<'_, E>, id: FormId) -> Option<FormId> {
    base_in(change.forms(), change.read(POSITIONS), id)
}

/// The same from outside a tick.
pub(crate) fn base_in(forms: Forms<'_>, positions: &Store<Position>, id: FormId) -> Option<FormId> {
    if let Some(base) = person::base(forms, id) {
        return Some(base);
    }
    let base = forms.get::<ReferenceForm>(id)?.base;
    let is_there = positions.get(id).is_some();
    (is_there && forms.record_kind(base) == Some(CONTAINER)).then_some(base)
}

/// The space in which a container or a person is. Nothing for one that its plugin has in no cell.
pub(crate) fn space_of(forms: Forms<'_>, id: FormId) -> Option<Space> {
    let reference = |id| forms.get::<ReferenceForm>(id)?.space;
    person::space(forms, id).or_else(|| reference(id))
}
