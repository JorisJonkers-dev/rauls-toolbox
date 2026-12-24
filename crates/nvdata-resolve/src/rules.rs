// SPDX-License-Identifier: GPL-3.0-only

//! Which version of a record counts: the rules of `specs/records/record-winner.md`, in one place.
//!
//! What the code below does, each with the claim it rests on:
//!
//! | Rule | Tag |
//! | --- | --- |
//! | The version of the plugin that comes last in the load order counts (claim C1) | `[documented]`, xEdit manual |
//! | It counts as a whole; nothing is put together from two versions (C2) | `[documented]`, by examples in the same manual |
//! | A version that is marked deleted counts like any other and hides the object (C6) | `[documented]`, same manual |
//! | A later version without the mark brings the object back (C7) | `[documented]`, notes in LOOT's masterlist |
//!
//! What is open, and what is done until an observation answers it. Every line is a `[hypothesis]`: when the
//! observation says otherwise, the function named here is the only one that changes.
//!
//! | Question | Until then | Where |
//! | --- | --- | --- |
//! | One plugin holds the same id twice. No page says which record counts | The later one in the file | [`counts`] |
//! | A plugin with the master flag changes a placed object and does not name it in its `ONAM` list (C9, request `record-master-flag-override-list`) | It counts like any other version | [`counts`] |
//! | A page speaks of kinds of record with rules of their own and names none (C3) | One rule for every kind | [`counts`] |
//! | The top byte of an id is above the number of masters (request `plugin-form-id-above-master-count`) | The id names nothing | [`MasterMap::resolve`](crate::MasterMap::resolve) |
//! | The top byte is 00 in a plugin with several masters (request `plugin-form-id-zero-several-masters`) | It names the first master | [`MasterMap::resolve`](crate::MasterMap::resolve) |
//! | A record uses the prefix of a master that does not define it (request `plugin-record-missing-from-master`) | It is a version like any other | [`counts`] |

use crate::RecordVersion;

/// The version that counts among all versions of one record, which are in load order and, for one plugin, in the
/// order of its file.
pub(crate) const fn counts<H>(versions: &[RecordVersion<H>]) -> Option<&RecordVersion<H>> {
    versions.last()
}

/// The version that gives the object in play, if there is an object: a deleted version that counts hides it.
pub(crate) const fn in_play<H>(versions: &[RecordVersion<H>]) -> Option<&RecordVersion<H>> {
    match counts(versions) {
        Some(version) if !version.deleted => Some(version),
        _ => None,
    }
}
