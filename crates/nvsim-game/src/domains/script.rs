// SPDX-License-Identifier: GPL-3.0-only

//! The scripts and what they keep.

pub use nvsim_script::{ScriptCommand as Command, ScriptEvent as Event};

use std::cell::RefCell;

use nvdata_resolve::FormId;
use nvsim_core::{Change, DomainSection as _, Forms};
use nvsim_save::SaveSection as _;
use nvsim_script::capabilities::World;
use nvsim_script::stores::globals::take_constants_back;
use nvsim_script::{Around, CallError, ScriptSection};
use nvsim_world::forms::reference::ReferenceForm;
use nvsim_world::stores::positions::{POSITIONS, move_reference};

use crate::Parts;
use crate::parts::Kept;

/// The world, for the scripts of its references.
pub struct References;

impl Around for References {
    type Event = crate::Event;

    fn base(forms: Forms<'_>, reference: FormId) -> Option<FormId> {
        forms.get::<ReferenceForm>(reference).map(|form| form.base)
    }

    fn references(forms: Forms<'_>) -> impl Iterator<Item = FormId> {
        forms.ids_of::<ReferenceForm>()
    }

    fn is_placed(change: &Change<'_, crate::Event>, reference: FormId) -> bool {
        change.read(POSITIONS).get(reference).is_some()
    }

    fn world(script: &RefCell<Change<'_, crate::Event>>) -> impl World {
        Bridge(script)
    }
}

/// Lets a script change the world with the functions of the commands.
struct Bridge<'s, 'a>(&'s RefCell<Change<'a, crate::Event>>);

impl World for Bridge<'_, '_> {
    fn move_to(&mut self, reference: FormId, xyz: [f32; 3]) -> Result<(), CallError> {
        let moved = move_reference(&mut self.0.borrow_mut(), reference, xyz);
        moved.map_err(|refusal| CallError::Failed(refusal.to_string()))
    }
}

/// What a save keeps of the scripts of this world.
type Section = ScriptSection<References>;

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_script::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_script::stores::register);
    parts.sections.push(Kept {
        // The variables of a reference that was made in play need the reference first.
        comes_last: true,
        on_load: Some(take_constants_back),
        // A game without a global and without a variable that was set has no such section.
        save: |file, stores, keys| {
            let asleep = file.get::<Section>(keys)?.unwrap_or_default();
            let section = Section::of(stores, keys, asleep)?;
            if section.is_empty() {
                file.take(&Section::ID);
                return Ok(());
            }
            file.put::<Section>(&section, keys)
        },
        ..Kept::of::<Section>()
    });
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::Precision;
    use nvsim_script::commands::set_global;
    use nvsim_script::stores::globals::GLOBALS;
    use nvsim_testkit::script::{Script, a_global, constant};
    use nvsim_testkit::{Plugins, id, placed};

    use super::*;
    use crate::Simulation;
    use crate::testing::{lab, simulation};

    #[test]
    fn a_reference_to_an_object_of_any_type_has_its_script() {
        let kinds = [
            b"ACTI", b"ALCH", b"AMMO", b"ARMO", b"BOOK", b"CONT", b"DOOR", b"FURN", b"KEYM",
            b"LIGH", b"MISC", b"TACT", b"TERM", b"WEAP",
        ];
        let script = 0x20_u32;
        let mut records = vec![Script::new().record(script)];
        for (at, kind) in (0..).zip(kinds) {
            let object = RecordSpec::new(kind, 0x100 + at).sub(b"SCRI", &script.to_le_bytes());
            records.extend([object, placed(0x200 + at, 0x100 + at, [0.0; 3])]);
        }
        let game = simulation(&Plugins::new(&[("Base.esm", &[], &records)]));
        let forms = game.sim().world().stores().forms();
        for (at, kind) in (0..).zip(kinds) {
            let found = nvsim_script::script_of::<References>(forms, id(0, 0x200 + at));
            assert_eq!(found, Some(id(0, script)), "{}", kind.escape_ascii());
        }
    }

    /// What the globals hold, in the order of their ids.
    fn globals(game: &Simulation) -> Vec<f32> {
        let all = game.sim().world().stores().get(GLOBALS).iter();
        all.map(|(_, number)| *number).collect()
    }

    #[test]
    fn a_load_takes_a_constant_global_back_and_a_machine_that_joins_does_not() {
        let records = [
            a_global(0x30, b'f', 0.5),
            constant(a_global(0x31, b'f', 9.0)),
        ];
        let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
        let mut game = simulation(&plugins);
        for (seq, local) in [(1, 0x30), (2, 0x31)] {
            let (global, number) = (id(0, local), 2.0);
            let command = Command::from(set_global::Command { global, number });
            lab::send(&mut game, seq, command.into());
        }
        game.sim_mut().run(1, |_| ());
        assert_eq!(globals(&game), [2.0, 2.0]);

        let save = game.save().unwrap();
        let mut loaded = simulation(&plugins);
        loaded.load(save.clone()).unwrap();
        assert_eq!(globals(&loaded), [2.0, 9.0]);
        let mut joined = simulation(&plugins);
        joined.join(save).unwrap();
        let digest = |game: &Simulation| game.sim().world().stores().digest(Precision::Exact);
        assert_eq!(digest(&joined), digest(&game));
    }
}
