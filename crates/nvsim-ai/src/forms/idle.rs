// SPDX-License-Identifier: GPL-3.0-only

//! An animation that somebody plays by himself, as a plugin has it.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_conditions::Condition;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

const PLACE: [u8; 4] = *b"ANAM";
const MODEL: [u8; 4] = *b"MODL";

/// The folder that the path in a record counts from. `[hypothesis]`: no page that was read says it.
pub(super) const FOLDER: &str = "meshes";

/// How the path of an animation ends. A record without such a file is a group: claim C2 of
/// `specs/actors/idles-of-a-person.md`.
const ENDING: &str = ".kf";

/// One node of the tree of these animations: claims C1 to C3 of `specs/actors/idles-of-a-person.md`.
#[derive(Debug, Clone, PartialEq)]
pub struct Idle {
    /// The group that it is in. Without one it is at the top.
    pub parent: Option<FormId>,
    /// Which one of the group comes before it. The first one has none.
    pub previous: Option<FormId>,
    /// The file with the animation, by its path in the game. A group has none.
    pub file: Option<Arc<str>>,
    /// What has to hold for it, and for everything that is in it.
    pub conditions: Vec<Condition>,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Idle>();
}

impl Form for Idle {
    const KIND: FormKind = FormKind::new(*b"IDLE");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let place = record.value(PLACE)?;
        let named = |field| {
            let value = place.as_ref().and_then(|place| place.field(field));
            value.map_or(Ok(None), |value| record.form_id(PLACE, value))
        };
        let file = match record.value(MODEL)? {
            Some(Value::Text(path)) if path.to_ascii_lowercase().ends_with(ENDING) => {
                Some(format!("{FOLDER}\\{path}").into())
            }
            _ => None,
        };
        Ok(Self {
            parent: named("parent")?,
            previous: named("previous")?,
            file,
            conditions: Condition::all(record)?,
        })
    }
}
