// SPDX-License-Identifier: GPL-3.0-only

//! One line of what a container starts with, and one of a levelled list.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{FormError, FormRecord};

use crate::{Condition, Details, Owner};

/// What follows an entry when it says more: whose it is and in which condition.
const MORE: [u8; 4] = *b"COED";

/// So many things of a base form, or draws from a list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Entry {
    /// A base form, or a levelled list.
    pub base: FormId,
    /// How many.
    pub count: u32,
    /// What the plugin says about them. The rank of the owner is as it stands in the record: for a person it means
    /// something else there.
    pub details: Details,
}

/// The entries of a record, which are its subrecords `name`, each with what `extra` reads of it. One that names no form,
/// or a form of a plugin that is not there, is left out.
pub(crate) fn entries<T>(
    record: &FormRecord<'_>,
    name: [u8; 4],
    form: &str,
    extra: impl Fn(&Value) -> T,
) -> Result<Vec<(T, Entry)>, FormError> {
    let mut entries = Vec::new();
    // Whether the last entry was kept, so that no other one gets what is said about it.
    let mut kept = false;
    for subrecord in record.subrecords() {
        if subrecord.sig == name {
            let value = record.decode(subrecord)?;
            let base = value.field(form).and_then(|base| found(record, name, base));
            let details = Details::default();
            let count = count(value.field("count"));
            let entry = base.map(|base| Entry {
                base,
                count,
                details,
            });
            kept = entry.is_some();
            entries.extend(entry.map(|entry| (extra(&value), entry)));
        } else if subrecord.sig == MORE
            && kept
            && let Some((_, entry)) = entries.last_mut()
        {
            entry.details = details(record, &record.decode(subrecord)?);
        }
    }
    Ok(entries)
}

/// How many. A layout that has no number there means one, and a negative number gives nothing.
fn count(count: Option<&Value>) -> u32 {
    match count {
        None => 1,
        Some(Value::Unsigned(count)) => u32::try_from(*count).unwrap_or(u32::MAX),
        Some(Value::Signed(count)) => u32::try_from(*count).unwrap_or_default(),
        Some(_) => 0,
    }
}

fn found(record: &FormRecord<'_>, name: [u8; 4], form: &Value) -> Option<FormId> {
    record.form_id(name, form).ok().flatten()
}

fn details(record: &FormRecord<'_>, value: &Value) -> Details {
    let form = value
        .field("owner")
        .and_then(|form| found(record, MORE, form));
    let rank = match value.field("global_or_rank_raw") {
        // The four bytes are a number with a sign for a faction.
        Some(Value::Unsigned(bits)) => u32::try_from(*bits).unwrap_or_default().cast_signed(),
        _ => 0,
    };
    let condition = match value.field("item_condition") {
        Some(Value::Float32(part)) => Condition::new(*part),
        _ => None,
    };
    let owner = form.map(|form| Owner { form, rank });
    Details { condition, owner }
}
