// SPDX-License-Identifier: GPL-3.0-only

//! What containers and people hold.

pub use nvsim_items::{ItemCommand as Command, ItemEvent as Event};

use nvdata_resolve::FormId;
use nvsim_conditions::{Question, Unanswered};
use nvsim_core::{Access, Change};
use nvsim_items::stores::lying::take_reference;
use nvsim_items::{CARRIED, ItemsSection, count_of};
use nvsim_world::CellPlace;
use nvsim_world::stores::attended::ATTENDED;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, space_of};

use crate::Parts;
use crate::parts::{Kept, Phase};

/// The cell in which a reference stands, when it is near a player. No other cell is reset, so nobody asks for one.
fn cell_of(change: &Change<'_, crate::Event>, id: FormId) -> Option<FormId> {
    let space = space_of(change.forms(), change.read(SPACES), id)?;
    let place = CellPlace::at(space, *change.read(POSITIONS).get(id)?)?;
    let mut near = change.read(ATTENDED).iter();
    near.find_map(|(cell, there)| (*there == place).then_some(cell))
}

/// How many things of one form somebody holds. A question changes nothing, so there is no answer about somebody who was
/// never looked into and whose things take luck.
fn count(change: &Change<'_, crate::Event>, question: &Question) -> Result<f32, Unanswered> {
    let holder = question.on.ok_or(Unanswered::Nobody)?;
    // A thing of a plugin that is not there is no form, and nobody has it.
    let item = question.parameters[0].form.unwrap_or(FormId::MAX);
    let count = count_of(change, holder, item).ok_or(Unanswered::UnknownFunction)?;
    #[allow(
        clippy::cast_precision_loss,
        reason = "a condition has no other number"
    )]
    Ok(count as f32)
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_items::functions::register(&mut parts.functions);
    nvsim_items::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_items::stores::register);
    let knows = Access::new()
        .reads(POSITIONS)
        .reads(ATTENDED)
        .reads(SPACES);
    for system in nvsim_items::systems(knows, cell_of) {
        parts.systems.push((Phase::Refill, system));
    }
    parts.answer([("GetItemCount", 47, count)]);
    parts.used_as(CARRIED, |change, used| {
        take_reference(change, used.thing, used.body)
    });
    parts.sections.push(Kept {
        // It takes references out of the world that somebody has taken, so the world has to be there first.
        comes_last: true,
        ..Kept::of::<ItemsSection>()
    });
}
