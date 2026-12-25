// SPDX-License-Identifier: GPL-3.0-only

//! What has a script: an object, whose references each run it, or a quest.

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

const SCRIPT: [u8; 4] = *b"SCRI";

/// What a plugin says about a form of one kind that can have a script. `KIND` is the type of its record as a number,
/// because Rust takes no text there.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Holder<const KIND: u32> {
    script: Option<FormId>,
}

impl<const KIND: u32> Form for Holder<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    /// A script whose plugin is not there is none.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let script = record.value(SCRIPT)?;
        let script = script.and_then(|script| record.form_id(SCRIPT, &script).ok().flatten());
        Ok(Self { script })
    }
}

/// The types of record that can have a script, in one list for both functions.
macro_rules! holders {
    ($($kind:literal)*) => {
        /// Adds the kinds of this file. The build calls it.
        pub fn register(kinds: &mut FormKinds) {
            $(kinds.add::<Holder<{ u32::from_be_bytes(*$kind) }>>();)*
        }

        /// The script that this record names itself, when it names one that is there.
        pub(crate) fn script(forms: Forms<'_>, holder: FormId) -> Option<FormId> {
            let script = match &forms.kind(holder)?.signature() {
                $($kind => forms.get::<Holder<{ u32::from_be_bytes(*$kind) }>>(holder)?.script,)*
                _ => None,
            };
            script.filter(|script| forms.get::<super::script::ScriptForm>(*script).is_some())
        }
    };
}

// An object script is on an object that can be placed or carried, and a quest script on a quest: `[documented]`, claims
// C8 and C16 of `specs/script/language-script-types-and-blocks.md`. Which types of record those are is a `[hypothesis]`
// from the types that a reference can stand for. People and creatures are not here, because their references are records
// of their own that the simulation does not have yet. A quest runs no script yet; its variables are here for the scripts
// that use them.
holders!(
    b"ACTI" b"ALCH" b"AMMO" b"ARMO" b"BOOK" b"CONT" b"DOOR" b"FURN" b"KEYM" b"LIGH" b"MISC" b"QUST" b"TACT" b"TERM"
    b"WEAP"
);
