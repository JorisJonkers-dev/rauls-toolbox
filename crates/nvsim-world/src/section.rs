// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use std::collections::BTreeMap;

use nvsim_core::{Forms, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
};

use crate::Position;
use crate::forms::reference::ReferenceForm;
use crate::start::AT_START;
use crate::stores::positions::POSITIONS;

/// The section `world`: what play has changed in the stores of this domain. A domain has one section with one version,
/// and each store is a field of it.
///
/// It is a copy, so it can be written while the game goes on. Its forms are in the order of their keys, so the same
/// state gives the same bytes, also when the plugins have another order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldSection {
    /// The references that do not stand where their plugin puts them.
    moved: BTreeMap<StableKey, Position>,
}

impl WorldSection {
    /// What a save of this state holds. `asleep` is what [`WorldSection::restore`] gave back when this game was loaded,
    /// or an empty one, the default, in a new game.
    ///
    /// # Errors
    ///
    /// Returns [`SaveError::UnknownForm`] when the state has a form that is not of the session of `keys`.
    pub fn of(
        stores: &Stores,
        forms: Forms<'_>,
        keys: &SessionKeys<'_>,
        asleep: &Self,
    ) -> Result<Self, SaveError> {
        let mut section = asleep.clone();
        for (id, position) in stores.get(POSITIONS).iter() {
            let placed = forms.get::<ReferenceForm>(id).map(|form| form.position);
            if placed != Some(*position) {
                section.moved.insert(keys.to_stable(id)?, *position);
            }
        }
        Ok(section)
    }

    /// Puts the state of a save into stores that [`start`](crate::start) has just filled. A reference of the save stands
    /// where it was, also when its plugin has put it elsewhere since. One that is not in the save stands where its
    /// plugin puts it today.
    ///
    /// Returns what has no place now, because the plugin is missing or no longer has the reference. It is asleep: hand
    /// it to [`WorldSection::of`] with every save, and it is back when the plugin is.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    #[must_use = "what is asleep is lost when the next save is made without it"]
    pub fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        let mut positions = stores.get_mut(POSITIONS).at(Tick(0), &AT_START);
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

/// Version 1 is one list, and an item is the reference and its X, Y and Z as `f32`.
impl SaveSection for WorldSection {
    type State = Self;
    const ID: SectionId = SectionId::new("world");
    const VERSION: u32 = 1;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.moved, |out, (reference, position)| {
            out.form(reference)?;
            position
                .xyz()
                .into_iter()
                .for_each(|number| out.f32(number));
            Ok(())
        })
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let mut section = Self::default();
        input.list(|input| {
            let reference = input.form()?;
            let xyz = [input.f32()?, input.f32()?, input.f32()?];
            let position = Position::new(xyz).map_err(|error| input.wrong(error.to_string()))?;
            if section.moved.contains_key(&reference) {
                return Err(input.wrong(format!("{reference} is there twice")));
            }
            section.moved.insert(reference, position);
            Ok(())
        })?;
        Ok(section)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Game, id, move_to, placed};
    use nvdata_resolve::FormId;
    use nvsim_core::Precision;
    use nvsim_save::{SaveFile, SaveHeader, Section};

    const NONE: &WorldSection = &WorldSection {
        moved: BTreeMap::new(),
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
        let section = WorldSection::of(stores, game.forms(), &game.keys(), asleep).unwrap();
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
        assert_eq!(saved(&game, &stores, NONE), [0; 4]);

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

    #[test]
    fn a_section_with_a_place_that_is_none_or_a_reference_twice_is_refused() {
        let game = Game::new(&[("Base.esm", &[], &[placed(0x10, 7, [1.0; 3])])]);
        // A form made in play, which needs no name of a plugin.
        let item = |last: f32| {
            [
                &[0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                &last.to_le_bytes()[..],
            ]
            .concat()
        };
        let told = |items: &[Vec<u8>]| {
            let count = u32::try_from(items.len()).unwrap().to_le_bytes();
            let error = read(&game, &[&count[..], &items.concat()].concat()).unwrap_err();
            error.to_string()
        };
        let bad = told(&[item(f32::NAN)]);
        assert!(bad.contains("(0, 0, NaN) is not a position"), "{bad}");
        let twice = told(&[item(1.0), item(2.0)]);
        assert!(
            twice.contains("made in play:000009 is there twice"),
            "{twice}"
        );
    }
}
