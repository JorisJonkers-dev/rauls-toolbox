// SPDX-License-Identifier: GPL-3.0-only

//! The scripts and what they keep.

pub use nvsim_script::{ScriptCommand as Command, ScriptEvent as Event};

use std::cell::RefCell;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Change, DomainSection as _, Forms};
use nvsim_items::ScriptInventory;
use nvsim_light::ScriptLight;
use nvsim_quests::ScriptQuests;
use nvsim_quests::stores::players::{PLAYERS, everyone};
use nvsim_save::SaveSection as _;
use nvsim_script::capabilities::{Inventory, Light, Quests, Weather, World};
use nvsim_script::stores::globals::take_constants_back;
use nvsim_script::{Around, CallError, GameMode, Players, ScriptSection};
use nvsim_weather::ScriptWeather;
use nvsim_world::forms::reference::{all, all_made, find};
use nvsim_world::stores::attended::{CENTRES, Near, SIDE};
use nvsim_world::stores::disabled::{FAMILIES, enable_reference};
use nvsim_world::stores::positions::{POSITIONS, move_reference};
use nvsim_world::stores::spaces::{SPACES, space_of};
use nvsim_world::{Family, Space};

use crate::Parts;
use crate::ground::Ground;
use crate::parts::{Kept, Phase};

/// The world, for the scripts of its references.
pub struct References;

impl Around for References {
    type Event = crate::Event;

    fn base(forms: Forms<'_>, reference: FormId) -> Option<FormId> {
        find(forms, reference).map(|form| form.base)
    }

    fn references(forms: Forms<'_>) -> impl Iterator<Item = FormId> {
        all(forms).map(|(id, _)| id)
    }

    fn made(forms: Forms<'_>) -> impl Iterator<Item = FormId> {
        all_made(forms)
    }

    fn is_placed(change: &Change<'_, crate::Event>, reference: FormId) -> bool {
        change.read(POSITIONS).get(reference).is_some()
    }

    fn world(script: &RefCell<Change<'_, crate::Event>>) -> impl World {
        Bridge(script)
    }

    /// Those whose character is here. Nobody caused a script of a tick.
    fn players(change: &Change<'_, crate::Event>) -> Players {
        Players::new(None, everyone(change.read(PLAYERS)))
    }

    fn inventory(script: &RefCell<Change<'_, crate::Event>>) -> Option<impl Inventory> {
        Some(ScriptInventory::new(script))
    }

    fn quests(script: &RefCell<Change<'_, crate::Event>>) -> Option<impl Quests> {
        Some(ScriptQuests::new(script))
    }

    fn light(script: &RefCell<Change<'_, crate::Event>>) -> Option<impl Light> {
        Some(ScriptLight::new(script))
    }

    fn weather(script: &RefCell<Change<'_, crate::Event>>) -> Option<impl Weather> {
        Some(ScriptWeather::new(script))
    }
}

/// Lets a script change the world with the functions of the commands.
struct Bridge<'s, 'a>(&'s RefCell<Change<'a, crate::Event>>);

impl World for Bridge<'_, '_> {
    fn move_to(&mut self, reference: FormId, xyz: [f32; 3]) -> Result<(), CallError> {
        let moved = move_reference(&mut self.0.borrow_mut(), reference, xyz);
        moved.map_err(|refusal| CallError::Failed(refusal.to_string()))
    }

    fn enable(&mut self, reference: FormId, on: bool) -> Result<(), CallError> {
        let mut change = self.0.borrow_mut();
        if change.read(FAMILIES).get(reference) == Some(&Family::Member) {
            return Ok(());
        }
        let switched = enable_reference(&mut change, reference, on);
        switched.map_err(|refusal| CallError::Failed(refusal.to_string()))
    }

    fn way(&self, from: FormId, to: FormId) -> Result<Option<[f64; 3]>, CallError> {
        let change = self.0.borrow();
        let both = place(&change, from).zip(place(&change, to));
        Ok(both.and_then(|((from, one), (to, other))| {
            // Nobody knows the space of what was made in play, so it counts as beside everything.
            let apart = one.is_some() && other.is_some() && one != other;
            let way = [0, 1, 2].map(|axis| f64::from(to[axis]) - f64::from(from[axis]));
            (!apart).then_some(way)
        }))
    }
}

/// Where a reference stands, and what its position counts in.
fn place(
    change: &Change<'_, crate::Event>,
    reference: FormId,
) -> Option<([f32; 3], Option<Space>)> {
    let stands = change.read(POSITIONS).get(reference)?;
    let space = space_of(change.forms(), change.read(SPACES), reference);
    Some((stands.xyz(), space))
}

/// The references with a script that are loaded in this tick: those in the cells near any of the players, and so the same ones
/// on every machine of a session.
///
/// That a cell near a player, as [`ATTENDED`](nvsim_world::stores::attended::ATTENDED) has them, is what the game calls
/// loaded is a `[hypothesis]`: no page that was read says how far away that ends.
fn loaded(ground: &Ground, change: &Change<'_, crate::Event>) -> Vec<FormId> {
    ground.look(change);
    ground.scripted(&Near::of(change.read(CENTRES), change.read(SIDE)))
}

/// What a save keeps of the scripts of this world.
type Section = ScriptSection<References>;

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_script::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_script::stores::register);
    parts.systems_from.push((Phase::Scripts, |given| {
        let (functions, ground) = (Arc::clone(given.functions), Arc::clone(given.ground));
        let scripts = GameMode::<References>::of_loaded(functions, given.forms, move |change| {
            loaded(&ground, change)
        })?;
        Some(Box::new(scripts))
    }));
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
            // A lamp without its numbers is damaged. The others do without.
            let object = match kind {
                b"LIGH" => object.sub(b"DATA", &[0; 32]),
                _ => object,
            };
            records.extend([object, placed(0x200 + at, 0x100 + at, [0.0; 3])]);
        }
        // A person and a creature are placed by records of their own.
        let people = [(b"NPC_", b"ACHR"), (b"CREA", b"ACRE")];
        for (at, (kind, places)) in (0x50..).zip(people) {
            let object = RecordSpec::new(kind, 0x100 + at).sub(b"SCRI", &script.to_le_bytes());
            let mut reference = placed(0x200 + at, 0x100 + at, [0.0; 3]);
            reference.sig = *places;
            records.extend([object, reference]);
        }
        let game = simulation(&Plugins::new(&[("Base.esm", &[], &records)]));
        let forms = game.sim().world().stores().forms();
        let things = (0..).zip(kinds);
        let people = (0x50..).zip(people.map(|(kind, _)| kind));
        for (at, kind) in things.chain(people) {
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
