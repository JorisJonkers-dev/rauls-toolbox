// SPDX-License-Identifier: GPL-3.0-only

//! What containers and people hold.

pub use nvsim_items::{ItemCommand as Command, ItemEvent as Event};

use nvsim_conditions::{Question, Unanswered};
use nvsim_core::{Access, Change};
use nvsim_items::stores::held::HELD;
use nvsim_items::{CellOf, ItemsSection};

use crate::Parts;
use crate::parts::{Kept, Phase};

/// No container is filled again until a game knows which cells are near a player.
const CELL_OF: CellOf<crate::Event> = |_, _| None;

/// How many things of one form somebody holds. What somebody has who was never looked into is drawn at the first look, and
/// a question changes nothing, so there is no answer until then.
fn count(change: &Change<'_, crate::Event>, question: &Question) -> Result<f32, Unanswered> {
    let holder = question.on.ok_or(Unanswered::Nobody)?;
    let held = change.read(HELD).get(holder);
    let held = held.ok_or(Unanswered::UnknownFunction)?;
    let item = question.parameters[0].form;
    #[allow(
        clippy::cast_precision_loss,
        reason = "a condition has no other number"
    )]
    Ok(item.map_or(0, |item| held.count_of(&item)) as f32)
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_items::functions::register(&mut parts.functions);
    nvsim_items::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_items::stores::register);
    for system in nvsim_items::systems(Access::new(), CELL_OF) {
        parts.systems.push((Phase::Refill, system));
    }
    parts.answer([("GetItemCount", 47, count)]);
    parts.sections.push(Kept {
        // It takes references out of the world that somebody has taken, so the world has to be there first.
        comes_last: true,
        ..Kept::of::<ItemsSection>()
    });
}
