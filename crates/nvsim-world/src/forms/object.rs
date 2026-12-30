// SPDX-License-Identifier: GPL-3.0-only

//! What a placed reference stands for: an object, of which the world shows the model.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

/// The parts of a record that name its first, its second and its fourth model.
const FIRST: [u8; 4] = *b"MODL";
const SECOND: [u8; 4] = *b"MOD2";
const FOURTH: [u8; 4] = *b"MOD4";

/// The parts of a record of this type that can name the model that the world shows. The first one that is there counts.
///
/// A weapon and an armour have up to four models. Which of them lies in the world is said by the claims C4 to C8 of
/// `specs/records/what-is-seen.md`: of a weapon the one for the world, and else the one that is held; of an armour the one of
/// a man for the ground, and else that of a woman. What somebody wears is made for a body, so it never lies there.
const fn models(kind: [u8; 4]) -> &'static [[u8; 4]] {
    match &kind {
        b"WEAP" => &[FOURTH, FIRST],
        b"ARMA" | b"ARMO" => &[SECOND, FOURTH],
        _ => &[FIRST],
    }
}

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
/// The path is in `MODL` but for the types in [`models`], and records of the others have one: `[documented]` by
/// [fopdoc](https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/Model.html) and its page on each type, read
/// 2026-12-25 and 2026-12-27. That the world shows this model and no other is a `[hypothesis]`.
///
/// A group of objects (`SCOL`) also says of which objects it was put together and where each of them stands in it. Nobody
/// reads that here: its model is all of them in one file, claims C2 and C3 of `specs/records/what-is-seen.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ObjectForm<const KIND: u32> {
    model: Option<Arc<str>>,
}

impl<const KIND: u32> Form for ObjectForm<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        for part in models(KIND.to_be_bytes()) {
            let Some(Value::Text(path)) = record.value(*part)? else {
                continue;
            };
            // A symbol for the editor is no model, so it counts like an empty path: the next part.
            if path.is_empty() || is_symbol(&path) {
                continue;
            }
            let model = format!("{FOLDER}\\{path}").into();
            return Ok(Self { model: Some(model) });
        }
        Ok(Self { model: None })
    }
}

/// The types of object whose model is known, in one list for all functions.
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

        /// Whether this is a type whose model is read here.
        pub(crate) const fn is_read(kind: FormKind) -> bool {
            matches!(&kind.signature(), $($kind)|*)
        }
    };
}

objects!(
    b"ACTI" b"ALCH" b"AMMO" b"ARMA" b"ARMO" b"BOOK" b"CCRD" b"CHIP" b"CMNY" b"CONT" b"DOOR" b"FURN" b"IMOD" b"KEYM"
    b"LIGH" b"MISC" b"MSTT" b"NOTE" b"SCOL" b"STAT" b"TACT" b"TERM" b"WEAP"
);

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::Projection;

    use super::*;
    use crate::forms::reference::all;
    use crate::rows::reference::ReferenceRow;
    use crate::testing::{Game, id, object, placed};

    #[test]
    fn an_object_names_the_file_of_its_model() {
        let model = |record: RecordSpec, path: &[u8]| record.sub(b"MODL", path);
        let records = [
            model(object(1), b"made\\up.nif\0"),
            model(RecordSpec::new(b"DOOR", 2), b"made\\door.nif\0"),
            object(3),
            model(object(4), b"\0"),
            // Nobody reads what a tree looks like here.
            model(RecordSpec::new(b"TREE", 5), b"made\\tree.nif\0"),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        assert!(game.problems.is_empty(), "{:?}", game.problems);
        let stores = game.stores();
        let of = |local| model_of(&stores, id(0, local));
        assert_eq!(of(1).as_deref(), Some("meshes\\made\\up.nif"));
        assert_eq!(of(2).as_deref(), Some("meshes\\made\\door.nif"));
        assert_eq!([of(3), of(4), of(5), of(9)], [None, None, None, None]);
    }

    /// Every kind with one model: with it, without one, and with a path that has no end.
    #[test]
    fn food_ammunition_money_notes_and_groups_name_their_model_like_any_object() {
        let kinds = [
            b"ALCH", b"AMMO", b"CCRD", b"CHIP", b"CMNY", b"IMOD", b"NOTE", b"SCOL",
        ];
        let numbered = || (0_u32..).step_by(0x10).zip(kinds);
        let locals = |first: u32| [first + 1, first + 2, first + 3];
        let records = numbered().flat_map(|(first, kind)| {
            let [with, without, broken] = locals(first).map(|local| RecordSpec::new(kind, local));
            let path = b"made\\up.nif";
            let ended = [&path[..], b"\0"].concat();
            [
                with.sub(b"MODL", &ended),
                without,
                broken.sub(b"MODL", path),
            ]
        });
        let game = Game::new(&[("Base.esm", &[], &records.collect::<Vec<_>>())]);
        let stores = game.stores();
        for (first, kind) in numbered() {
            let found = locals(first).map(|local| model_of(&stores, id(0, local)));
            let [with, without, broken] = found.each_ref().map(Option::as_deref);
            let kind = kind.escape_ascii();
            assert_eq!(with, Some("meshes\\made\\up.nif"), "{kind}");
            assert_eq!([without, broken], [None, None], "{kind}");
        }
        // Each broken one is told, and only those.
        let problems: Vec<_> = game.problems.iter().map(ToString::to_string).collect();
        assert_eq!(problems.len(), kinds.len(), "{problems:#?}");
        let is_told = |problem: &String| problem.contains("3 is left out: MODL");
        assert!(problems.iter().all(is_told), "{problems:#?}");
    }

    #[test]
    fn a_weapon_and_an_armour_that_lie_somewhere_show_their_model_for_the_world() {
        // The names of the parts in the order of the record, so a path says from which part it is.
        const PARTS: [&[u8; 4]; 4] = [b"MODL", b"MOD2", b"MOD3", b"MOD4"];
        let shows = |kind: &[u8; 4], has: [Option<&[u8]>; 4]| {
            let parts = PARTS.iter().zip(has);
            let record = parts.fold(RecordSpec::new(kind, 1), |record, (part, path)| {
                path.map_or(record.clone(), |path| record.sub(part, path))
            });
            let game = Game::new(&[("Base.esm", &[], &[record])]);
            assert!(game.problems.is_empty(), "{:?}", game.problems);
            model_of(&game.stores(), id(0, 1))
        };
        let [first, second, third, fourth] = [&b"1.nif\0"[..], b"2.nif\0", b"3.nif\0", b"4.nif\0"];
        let all = [Some(first), Some(second), Some(third), Some(fourth)];
        let without = |parts: &[usize]| {
            let mut has = all;
            for part in parts {
                has[*part] = None;
            }
            has
        };
        let empty = |part: usize| {
            let mut has = all;
            has[part] = Some(b"\0");
            has
        };
        let symbol = |part: usize| {
            let mut has = all;
            has[part] = Some(b"markerx.nif\0");
            has
        };
        for (kind, has, expected) in [
            (b"WEAP", all, Some("4")),
            (b"WEAP", without(&[3]), Some("1")),
            (b"WEAP", empty(3), Some("1")),
            // A symbol for the editor is no model: the next part counts, as with an empty one.
            (b"WEAP", symbol(3), Some("1")),
            // Such are the weapons that are worn on a hand.
            (b"WEAP", without(&[0]), Some("4")),
            // A case of a cartridge and a scope are no weapon.
            (b"WEAP", without(&[0, 3]), None),
            (b"ARMO", all, Some("2")),
            (b"ARMO", without(&[1]), Some("4")),
            (b"ARMO", empty(1), Some("4")),
            (b"ARMO", symbol(1), Some("4")),
            // What is worn is made for a body.
            (b"ARMO", without(&[1, 3]), None),
            (b"ARMA", all, Some("2")),
            (b"ARMA", without(&[1, 3]), None),
        ] {
            let found = shows(kind, has);
            let expected = expected.map(|name| format!("meshes\\{name}.nif"));
            assert_eq!(
                found.as_deref(),
                expected.as_deref(),
                "{} {has:?}",
                kind.escape_ascii()
            );
        }
    }

    /// Of what a group was put together is in its record too, and it is still one thing with one model.
    #[test]
    fn a_group_of_objects_is_one_thing() {
        let place = |x: f32| {
            [x, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]
                .map(f32::to_le_bytes)
                .concat()
        };
        let group = RecordSpec::new(b"SCOL", 8)
            .sub(b"MODL", b"made\\group.nif\0")
            .sub(b"ONAM", &7_u32.to_le_bytes())
            .sub(b"DATA", &[place(0.0), place(100.0)].concat());
        let part = object(7).sub(b"MODL", b"made\\part.nif\0");
        let records = [part, group, placed(0x10, 8, [1.0; 3])];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        assert!(game.problems.is_empty(), "{:?}", game.problems);
        let stores = game.stores();
        let rows: Vec<_> = all(stores.forms())
            .map(|(id, one)| ReferenceRow::row(id, &one.position, stores.forms()))
            .collect();
        let [row] = &rows[..] else { panic!("{rows:?}") };
        assert_eq!(row.model.as_deref(), Some("meshes\\made\\group.nif"));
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
