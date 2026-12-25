// SPDX-License-Identifier: GPL-3.0-only

//! The scripts and what they keep.

pub use nvsim_script::{ScriptCommand as Command, ScriptEvent as Event};

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection as _, Forms};
use nvsim_save::SaveSection as _;
use nvsim_script::stores::globals::take_constants_back;
use nvsim_script::{Around, ScriptSection};
use nvsim_world::forms::reference::ReferenceForm;

use crate::Parts;
use crate::parts::Kept;

/// The world, for the scripts of its references.
struct World;

impl Around for World {
    fn base(forms: Forms<'_>, reference: FormId) -> Option<FormId> {
        forms.get::<ReferenceForm>(reference).map(|form| form.base)
    }
}

/// What a save keeps of the scripts of this world.
type Section = ScriptSection<World>;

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
    use nvsim_core::Precision;
    use nvsim_script::commands::set_global;
    use nvsim_script::stores::globals::GLOBALS;
    use nvsim_testkit::script::{a_global, constant};
    use nvsim_testkit::{Plugins, id};

    use super::*;
    use crate::Simulation;
    use crate::testing::{lab, simulation};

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
