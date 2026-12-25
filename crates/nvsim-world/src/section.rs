// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use std::collections::BTreeMap;

use nvsim_core::{DomainSection, Start, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
};

use crate::Position;
use crate::forms::reference::{ReferenceForm, is_object};
use crate::stores::positions::POSITIONS;

/// The section `world`: what play has changed in the stores of this domain. A domain has one section with one version,
/// and each store is a field of it.
///
/// It is a copy, so it can be written while the game goes on. Its forms are in the order of their keys, so the same
/// state gives the same bytes, also when the plugins have another order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldSection {
    /// The references that do not stand where they were put first.
    moved: BTreeMap<StableKey, Position>,
    /// The references that were made in play: the object, and where each was put first.
    placed: BTreeMap<StableKey, (StableKey, Position)>,
}

impl DomainSection for WorldSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let forms = stores.forms();
        let mut section = asleep;
        for id in forms
            .ids_of::<ReferenceForm>()
            .filter(|id| id.is_run_time())
        {
            if let Some(form) = forms.get::<ReferenceForm>(id) {
                let object = keys.to_stable(form.base)?;
                section
                    .placed
                    .insert(keys.to_stable(id)?, (object, form.position));
            }
        }
        for (id, position) in stores.get(POSITIONS).iter() {
            let placed = forms.get::<ReferenceForm>(id).map(|form| form.position);
            if placed != Some(*position) {
                section.moved.insert(keys.to_stable(id)?, *position);
            }
        }
        Ok(section)
    }

    /// A reference of the save stands where it was, also when its plugin has put it elsewhere since. One that is not in
    /// the save stands where its plugin puts it today. One that was made in play is there again when a plugin has its
    /// object.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        self.placed.retain(|key, (object, position)| {
            let ids = (keys.from_stable(key), keys.from_stable(object));
            match ids {
                (Some(id), Some(base)) if is_object(stores.forms(), base) => {
                    let position = *position;
                    let form = ReferenceForm {
                        base,
                        position,
                        space: None,
                    };
                    stores.put_back(id, form);
                    let mut positions = stores.get_mut(POSITIONS).at(Tick(0), &Start::ORIGIN);
                    positions.insert(id, position);
                    false
                }
                _ => true,
            }
        });
        let mut positions = stores.get_mut(POSITIONS).at(Tick(0), &Start::ORIGIN);
        self.moved.retain(|key, position| {
            let id = keys.from_stable(key);
            match id.filter(|id| positions.get(*id).is_some()) {
                Some(id) => {
                    positions.insert(id, *position);
                    false
                }
                None => true,
            }
        });
        self
    }
}

/// Version 1 is two lists. An item of the first is a reference that was moved, and where it stands: X, Y and Z as
/// `f32`. An item of the second is a reference that was made in play, its object, and where it was put first.
impl SaveSection for WorldSection {
    type State = Self;
    const ID: SectionId = SectionId::new("world");
    const VERSION: u32 = 1;
    // Yes would mean: when this section is damaged, the player may go on, and every reference stands where its plugin
    // puts it and those that were made in play are gone, until the section is repaired.
    const CAN_START_EMPTY: bool = false;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.moved, |out, (reference, position)| {
            out.form(reference)?;
            write_position(*position, out);
            Ok(())
        })?;
        out.list(&state.placed, |out, (reference, (object, position))| {
            out.form(reference)?;
            out.form(object)?;
            write_position(*position, out);
            Ok(())
        })
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut section = Self::default();
        input.list(|input| {
            let reference = input.form()?;
            let position = read_position(input)?;
            if section.moved.contains_key(&reference) {
                return Err(input.wrong(format!("{reference} was moved twice")));
            }
            section.moved.insert(reference, position);
            Ok(())
        })?;
        input.list(|input| {
            let reference = input.form()?;
            let object = input.form()?;
            let position = read_position(input)?;
            if matches!(reference, StableKey::Plugin(_)) {
                return Err(input.wrong(format!("{reference} was not made in play")));
            }
            if section.placed.contains_key(&reference) {
                return Err(input.wrong(format!("{reference} was made twice")));
            }
            section.placed.insert(reference, (object, position));
            Ok(())
        })?;
        Ok(section)
    }
}

fn write_position(position: Position, out: &mut SectionWriter) {
    let numbers = position.xyz().into_iter();
    numbers.for_each(|number| out.f32(number));
}

fn read_position(input: &mut SectionReader<'_>) -> Result<Position, SaveError> {
    let xyz = [input.f32()?, input.f32()?, input.f32()?];
    Position::new(xyz).map_err(|error| input.wrong(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Space;
    use crate::testing::{Game, cell, id, made, move_to, object, place, placed};
    use nvdata_resolve::FormId;
    use nvsim_core::Precision;
    use nvsim_save::{SaveFile, SaveHeader, Section};
    use nvsim_testkit::Plugin;

    const NONE: &WorldSection = &WorldSection {
        moved: BTreeMap::new(),
        placed: BTreeMap::new(),
    };

    fn empty_save() -> SaveFile {
        SaveFile::new(SaveHeader {
            plan_digest: [0; 32].into(),
            plugins: Vec::new(),
            tick: 0,
        })
    }

    /// The bytes of the section for this state.
    fn saved(game: &Game, stores: &Stores, asleep: &WorldSection) -> Vec<u8> {
        let section = WorldSection::of(stores, &game.keys(), asleep.clone()).unwrap();
        let mut save = empty_save();
        save.put::<WorldSection>(&section, &game.keys()).unwrap();
        save.section(&WorldSection::ID).unwrap().body().to_vec()
    }

    fn read(game: &Game, bytes: &[u8]) -> Result<WorldSection, SaveError> {
        let mut save = empty_save();
        save.insert(Section::new(WorldSection::ID, 1, bytes.to_vec()));
        save.get::<WorldSection>(&game.keys()).map(Option::unwrap)
    }

    /// The state with which the game goes on from these bytes, and what is asleep.
    fn loaded(game: &Game, bytes: &[u8]) -> (Stores, WorldSection) {
        let mut stores = game.stores();
        let asleep = read(game, bytes)
            .unwrap()
            .restore(&mut stores, &game.keys());
        (stores, asleep)
    }

    fn at(stores: &Stores, id: FormId) -> [f32; 3] {
        stores.get(POSITIONS).get(id).unwrap().xyz()
    }

    #[test]
    fn only_a_moved_reference_is_in_the_section() {
        let game = Game::new(&[(
            "Base.esm",
            &[],
            &[
                placed(0x10, 7, [1.0; 3]),
                placed(0x11, 7, [2.0; 3]),
                placed(0x12, 7, [3.0; 3]),
            ],
        )]);
        let mut stores = game.stores();
        assert_eq!(saved(&game, &stores, NONE), [0; 8]);

        move_to(&mut stores, id(0, 0x11), [1.0, 0.0, -2.0]);
        // It is moved and goes back, so it stands where the plugin puts it.
        move_to(&mut stores, id(0, 0x12), [9.0; 3]);
        move_to(&mut stores, id(0, 0x12), [3.0; 3]);
        let bytes = saved(&game, &stores, NONE);
        let expected = [
            &[1, 0, 0, 0][..],         // One reference:
            &[1, 0, 0, 0],             // of the first plugin that is named,
            &[8, 0, 0, 0],             // whose name has 8 bytes,
            b"Base.esm",               //
            &[0x11, 0, 0, 0],          // with this local id,
            &1.0_f32.to_le_bytes(),    // and where it stands.
            &0.0_f32.to_le_bytes(),    //
            &(-2.0_f32).to_le_bytes(), //
            &[0, 0, 0, 0],             // None was made in play.
        ];
        assert_eq!(bytes, expected.concat());
    }

    #[test]
    fn a_game_goes_on_from_a_save_in_the_same_state() {
        let game = Game::new(&[(
            "Base.esm",
            &[],
            &[placed(0x10, 7, [1.0; 3]), placed(0x11, 7, [2.0, 0.0, 2.0])],
        )]);
        let mut stores = game.stores();
        move_to(&mut stores, id(0, 0x10), [0.1, -7.5, 1e30]);
        // Back at its place, but with the other zero.
        move_to(&mut stores, id(0, 0x11), [9.0; 3]);
        move_to(&mut stores, id(0, 0x11), [2.0, -0.0, 2.0]);
        let (again, asleep) = loaded(&game, &saved(&game, &stores, NONE));
        assert_eq!(
            again.digest(Precision::Exact),
            stores.digest(Precision::Exact)
        );
        assert_eq!(&asleep, NONE);
    }

    #[test]
    fn the_order_of_the_plugins_changes_neither_the_bytes_nor_the_place() {
        let doors = ("Doors.esp", &[][..], &[placed(0x10, 7, [1.0; 3])][..]);
        let lamps = ("Lamps.esp", &[][..], &[placed(0x10, 7, [2.0; 3])][..]);
        let one = Game::new(&[doors, lamps]);
        let other = Game::new(&[lamps, doors]);
        let mut stores = one.stores();
        move_to(&mut stores, id(0, 0x10), [3.0; 3]);
        move_to(&mut stores, id(1, 0x10), [4.0; 3]);
        let bytes = saved(&one, &stores, NONE);
        let (again, _) = loaded(&other, &bytes);
        assert_eq!(at(&again, id(1, 0x10)), [3.0; 3]);
        assert_eq!(at(&again, id(0, 0x10)), [4.0; 3]);
        assert_eq!(saved(&other, &again, NONE), bytes);
    }

    #[test]
    fn a_new_version_of_a_plugin_moves_only_what_play_did_not() {
        let version = |xyz| {
            let records = [placed(0x10, 7, xyz), placed(0x11, 7, xyz)];
            Game::new(&[("Mod.esp", &[], &records)])
        };
        let (old, new) = (version([1.0; 3]), version([5.0; 3]));
        let mut stores = old.stores();
        move_to(&mut stores, id(0, 0x10), [2.0; 3]);
        let (again, asleep) = loaded(&new, &saved(&old, &stores, NONE));
        assert_eq!(at(&again, id(0, 0x10)), [2.0; 3]);
        assert_eq!(at(&again, id(0, 0x11)), [5.0; 3]);
        assert_eq!(&asleep, NONE);
    }

    #[test]
    fn a_reference_that_is_gone_sleeps_in_the_save_until_it_is_back() {
        let base = ("Base.esm", &[][..], &[placed(0x10, 7, [1.0; 3])][..]);
        let lamp = [placed(0x20, 7, [1.0; 3])];
        let whole = Game::new(&[base, ("Lamps.esp", &[], &lamp)]);
        let mut stores = whole.stores();
        move_to(&mut stores, id(0, 0x10), [2.0; 3]);
        move_to(&mut stores, id(1, 0x20), [3.0; 3]);
        let bytes = saved(&whole, &stores, NONE);

        let without_the_plugin = Game::new(&[base]);
        let without_the_record = Game::new(&[base, ("Lamps.esp", &[], &[])]);
        for game in [without_the_plugin, without_the_record] {
            let (mut stores, asleep) = loaded(&game, &bytes);
            assert_eq!(stores.get(POSITIONS).len(), 1, "nothing stands for it");
            move_to(&mut stores, id(0, 0x10), [4.0; 3]);
            let (back, asleep) = loaded(&whole, &saved(&game, &stores, &asleep));
            assert_eq!(at(&back, id(0, 0x10)), [4.0; 3]);
            assert_eq!(at(&back, id(1, 0x20)), [3.0; 3]);
            assert_eq!(&asleep, NONE);
        }
    }

    /// A game with the objects 7 and 8 and one reference, in which two more were placed and one of those was moved.
    fn with_two_placed(plugins: &[Plugin<'_>]) -> (Game, Stores) {
        let game = Game::new(plugins);
        let mut stores = game.stores();
        let room = Space::Inside(id(0, 3));
        assert_eq!(place(&mut stores, id(0, 7), room, [2.0; 3]), made(0));
        assert_eq!(place(&mut stores, id(1, 8), room, [3.0; 3]), made(1));
        move_to(&mut stores, made(1), [4.0; 3]);
        (game, stores)
    }

    #[test]
    fn a_reference_that_was_made_in_play_is_there_again_with_its_object() {
        let base = ("Base.esm", &[][..], &[object(7), cell(3, None)][..]);
        let lamps = ("Lamps.esp", &[][..], &[object(8)][..]);
        let (game, stores) = with_two_placed(&[base, lamps]);
        let bytes = saved(&game, &stores, NONE);
        let (again, asleep) = loaded(&game, &bytes);
        assert_eq!(&asleep, NONE);
        assert_eq!(saved(&game, &again, NONE), bytes);
        for (id, object, first, now) in [
            (made(0), id(0, 7), [2.0; 3], [2.0; 3]),
            (made(1), id(1, 8), [3.0; 3], [4.0; 3]),
        ] {
            let form = again.forms().get::<ReferenceForm>(id).unwrap();
            assert_eq!((form.base, form.position.xyz()), (object, first));
            assert_eq!(at(&again, id), now);
        }

        // The plugins have another order: the reference keeps its number, and its object has a new id.
        let other = Game::new(&[lamps, base]);
        let (turned, _) = loaded(&other, &bytes);
        let form = turned.forms().get::<ReferenceForm>(made(1)).unwrap();
        assert_eq!(form.base, id(0, 8));

        // The plugin or its object is gone: the reference sleeps, with the place to which it was moved.
        for game in [
            Game::new(&[base]),
            Game::new(&[base, ("Lamps.esp", &[], &[])]),
        ] {
            let (stores, asleep) = loaded(&game, &bytes);
            assert_eq!(stores.forms().kind(made(1)), None);
            assert_eq!(stores.get(POSITIONS).len(), 1);
            let (back, asleep) = loaded(&other, &saved(&game, &stores, &asleep));
            assert_eq!(at(&back, made(1)), [4.0; 3]);
            assert_eq!(&asleep, NONE);
        }
    }

    #[test]
    fn a_section_that_cannot_be_true_is_refused() {
        // A form that was made in play needs no name of a plugin.
        const NINE: &[u8] = &[0, 0, 0, 0, 9, 0, 0, 0];
        let game = Game::new(&[("Base.esm", &[], &[object(7)])]);
        let base = &[&[1, 0, 0, 0, 8, 0, 0, 0], &b"Base.esm"[..], &[7, 0, 0, 0]].concat();
        let xyz = |last: f32| [&[0; 8], &last.to_le_bytes()[..]].concat();
        let list = |items: &[Vec<u8>]| {
            let count = u32::try_from(items.len()).unwrap().to_le_bytes();
            [&count[..], &items.concat()].concat()
        };
        let moved = |last| [NINE, &xyz(last)].concat();
        let made = |reference: &[u8], object: &[u8], last| [reference, object, &xyz(last)].concat();
        let cases = [
            (
                vec![moved(f32::NAN)],
                vec![],
                "(0, 0, NaN) is not a position",
            ),
            (
                vec![moved(1.0), moved(2.0)],
                vec![],
                "made in play:000009 was moved twice",
            ),
            (
                vec![],
                vec![made(NINE, base, f32::NAN)],
                "(0, 0, NaN) is not a position",
            ),
            (
                vec![],
                vec![made(base, NINE, 1.0)],
                "Base.esm:000007 was not made in play",
            ),
            (
                vec![],
                vec![made(NINE, NINE, 1.0), made(NINE, NINE, 2.0)],
                "made in play:000009 was made twice",
            ),
        ];
        for (moved, placed, told) in cases {
            let error = read(&game, &[list(&moved), list(&placed)].concat()).unwrap_err();
            assert!(error.to_string().contains(told), "{error}");
        }
    }
}
