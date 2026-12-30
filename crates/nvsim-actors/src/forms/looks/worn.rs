// SPDX-License-Identifier: GPL-3.0-only

//! What of the things that somebody has is on them.

use std::cmp::Reverse;

use nvdata_resolve::FormId;
use nvsim_core::Forms;

use super::{Garment, Slots};

/// The garments that somebody wears who has these things, the best first, and the places that they cover together.
///
/// `[hypothesis]`, claim C7: of two garments for one place only one is worn, and the better one: what holds off more, first
/// by its threshold and then by its resistance, then what costs more, then the one whose record comes first. What covers
/// the body goes before all others, so that a better glove leaves nobody without their suit. A garment that covers no
/// place is not worn, and neither is what is no garment. The request `person-worn-choice` waits for it.
#[must_use]
pub fn worn(
    forms: Forms<'_>,
    things: impl IntoIterator<Item = FormId>,
) -> (Vec<(FormId, &Garment)>, Slots) {
    let garment = |id| {
        let garment = Garment::of(forms, id)?;
        Some((id, garment, garment.covers(forms)))
    };
    let mut all: Vec<_> = things.into_iter().filter_map(garment).collect();
    all.sort_by(|(one, a, covers), (other, b, others)| {
        let body = others.meets(Slots::BODY).cmp(&covers.meets(Slots::BODY));
        let guards = b.guards.iter().zip(&a.guards);
        let better = guards.map(|(b, a)| b.total_cmp(a));
        let better = better.fold(std::cmp::Ordering::Equal, std::cmp::Ordering::then);
        let last = (Reverse(a.value), one).cmp(&(Reverse(b.value), other));
        body.then(better).then(last)
    });
    let mut covered = Slots::default();
    all.retain(|(.., covers)| {
        let fits = *covers != Slots::default() && !covers.meets(covered);
        if fits {
            covered |= *covers;
        }
        fits
    });
    let all = all.into_iter().map(|(id, garment, _)| (id, garment));
    (all.collect(), covered)
}
