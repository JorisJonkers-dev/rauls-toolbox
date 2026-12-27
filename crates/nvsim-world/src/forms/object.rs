// SPDX-License-Identifier: GPL-3.0-only

//! What a placed reference stands for: an object, of which the world shows the model.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

const MODEL: [u8; 4] = *b"MODL";

/// The folder that the path in a record counts from. `[hypothesis]`: no page that was read says it.
const FOLDER: &str = "meshes";

/// How the files of the symbols for the editor begin, such as that of the place where somebody appears. Nobody sees one in the
/// game: `[hypothesis]`. `[observed]` by reading the plugins of both games on 2026-12-27: 27 and 35 objects have such a file, about
/// half of them with a number below 0x800, and all of them are symbols. A mod can have a table for a market, so the word alone
/// does not count.
const SYMBOLS: [&str; 4] = ["marker_", "markerx", "markercocheading.", "markerteleport."];

/// Whether this is the path of a symbol for the editor.
fn is_symbol(path: &str) -> bool {
    let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
    SYMBOLS.iter().any(|symbol| {
        let start = name.as_bytes().get(..symbol.len());
        start.is_some_and(|start| start.eq_ignore_ascii_case(symbol.as_bytes()))
    })
}

/// What a plugin says about an object of one kind. `KIND` is the type of its record as a number, because Rust takes no
/// text there.
///
/// The path is in `MODL`, and records of these types have one: `[documented]` by
/// [fopdoc](https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/Model.html) and its page on each type, read
/// 2026-12-25. That the world shows this model and no other is a `[hypothesis]`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ObjectForm<const KIND: u32> {
    model: Option<Arc<str>>,
}

impl<const KIND: u32> Form for ObjectForm<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let model = match record.value(MODEL)? {
            Some(Value::Text(path)) if !path.is_empty() && !is_symbol(&path) => Some(format!("{FOLDER}\\{path}").into()),
            _ => None,
        };
        Ok(Self { model })
    }
}

/// The types of object whose model is known, in one list for both functions.
macro_rules! objects {
    ($($kind:literal)*) => {
        /// Adds the kinds of this file. The build calls it.
        pub fn register(kinds: &mut FormKinds) {
            $(kinds.add::<ObjectForm<{ u32::from_be_bytes(*$kind) }>>();)*
        }

        /// The file with the model of an object, by its path in the game. There is none for an object that has no
        /// model, for one of another kind, and for one that no plugin has.
        pub(crate) fn model(forms: Forms<'_>, object: FormId) -> Option<Arc<str>> {
            match &forms.kind(object)?.signature() {
                $($kind => forms
                    .get::<ObjectForm<{ u32::from_be_bytes(*$kind) }>>(object)?
                    .model
                    .clone(),)*
                _ => None,
            }
        }
    };
}

// A weapon and an armour are not here: they have more than one model, and which of them lies in the world is open.
objects!(
    b"ACTI" b"BOOK" b"CONT" b"DOOR" b"FURN" b"KEYM" b"LIGH" b"MISC" b"MSTT" b"STAT" b"TACT" b"TERM"
);

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;

    use super::*;
    use crate::testing::{Game, id, object};

    #[test]
    fn an_object_names_the_file_of_its_model() {
        let model = |record: RecordSpec, path: &[u8]| record.sub(b"MODL", path);
        let records = [
            model(object(1), b"made\\up.nif\0"),
            model(RecordSpec::new(b"DOOR", 2), b"made\\door.nif\0"),
            object(3),
            model(object(4), b"\0"),
            // It has two models, and nobody asked which one it is.
            model(RecordSpec::new(b"WEAP", 5), b"made\\weapon.nif\0"),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        assert!(game.problems.is_empty(), "{:?}", game.problems);
        let stores = game.stores();
        let of = |local| model_of(&stores, id(0, local));
        assert_eq!(of(1).as_deref(), Some("meshes\\made\\up.nif"));
        assert_eq!(of(2).as_deref(), Some("meshes\\made\\door.nif"));
        assert_eq!([of(3), of(4), of(5), of(9)], [None, None, None, None]);
    }

    fn model_of(stores: &nvsim_core::Stores, object: FormId) -> Option<Arc<str>> {
        model(stores.forms(), object)
    }

    #[test]
    fn a_symbol_for_the_editor_has_no_model() {
        for (path, is_seen) in [
            (&b"MarkerXMade.NIF\0"[..], false),
            (b"markerteleport.nif\0", false),
            (b"markertable.nif\0", true),
            (b"made\\MarkerMade.nif\0", true),
            (b"up\\marker_made.nif\0", false),
            (b"up/markerx.nif\0", false),
            (b"up/marker.nif\0", true),
            (b"marker\\up.nif\0", true),
            (b"made\\upmarker.nif\0", true),
            (b"mark.nif\0", true),
        ] {
            let object = object(1).sub(b"MODL", path);
            let game = Game::new(&[("Base.esm", &[], &[object])]);
            let found = model_of(&game.stores(), id(0, 1));
            assert_eq!(found.is_some(), is_seen, "{}", path.escape_ascii());
        }
    }

    #[test]
    fn the_last_plugin_that_changes_an_object_says_what_its_model_is() {
        let model = |path: &[u8]| object(1).sub(b"MODL", path);
        let game = Game::new(&[
            ("Base.esm", &[], &[model(b"old.nif\0")]),
            ("Mod.esp", &["Base.esm"], &[model(b"new.nif\0")]),
        ]);
        let found = model_of(&game.stores(), id(0, 1));
        assert_eq!(found.as_deref(), Some("meshes\\new.nif"));
    }
}
