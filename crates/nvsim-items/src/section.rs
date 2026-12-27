// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection, Start, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
};
use nvsim_world::forms::reference::ReferenceForm;
use nvsim_world::stores::positions::POSITIONS;

use crate::holder::base_of;
use crate::stores::held::HELD;
use crate::stores::luck::{HOME, LUCK, luck};
use crate::stores::lying::{LYING, Lying};
use crate::thing::can_be_held;
use crate::{Contents, Details, Luck, Thing};

/// The section `items`: what everybody holds that somebody has looked into, and what lies in the world other than as its
/// plugin has it.
///
/// It is restored after the section of `nvsim-world`, because it takes the references out of the world again that
/// somebody has taken.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemsSection {
    /// The random numbers. Every game has them; they are missing only in what sleeps.
    luck: Option<Luck>,
    /// What each holds. In what sleeps, a holder can be one that is there and has things that are not.
    held: BTreeMap<StableKey, Contents<StableKey>>,
    /// The references that stand for more than one plain thing.
    lying: BTreeMap<StableKey, (Details<StableKey>, u32)>,
    /// The references that are not in the world.
    gone: BTreeSet<StableKey>,
}

impl DomainSection for ItemsSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let stable = |id: FormId| keys.to_stable(id);
        // An owner is a form that is there, so it has a key.
        let named = |details: Details| details.with_forms(|id| keys.to_stable(id).ok());
        let mut section = asleep;
        section.luck = Some(luck(stores.get(LUCK)));
        // Things of a holder whose plugin is here sleep only with a row of his own. When his cell was reset he has none,
        // and the things are gone with the rest. Things that sleep come back when he was looked into again since, because
        // nothing says that this happened.
        let held = stores.get(HELD);
        section.held.retain(|key, _| {
            let id = keys.from_stable(key);
            let id = id.filter(|id| base_of(stores.forms(), *id).is_some());
            id.is_none_or(|id| held.get(id).is_some())
        });
        for (holder, contents) in stores.get(HELD).iter() {
            let kept = section.held.entry(stable(holder)?).or_default();
            for (thing, count) in contents.stacks() {
                let base = stable(thing.base)?;
                let details = named(thing.details);
                // What sleeps is of a plugin that is not here, so it is no part of the same count.
                let _ = kept.put(Thing { base, details }, count);
            }
        }
        for (reference, lies) in stores.get(LYING).iter() {
            let lies = (named(lies.details), lies.count);
            section.lying.insert(stable(reference)?, lies);
        }
        let positions = stores.get(POSITIONS);
        // A reference of a plugin has a position from the start, so one without it lost it since.
        let made = stores.forms().made_ids_of::<ReferenceForm>();
        for reference in positions.touched().chain(made) {
            if positions.get(reference).is_none() {
                section.gone.insert(stable(reference)?);
            }
        }
        Ok(section)
    }

    /// A thing whose plugin is missing sleeps, and so does everything of a holder whose plugin is missing. A thing whose
    /// owner is gone is there and belongs to nobody.
    ///
    /// The body of a player who has left is out of the world, and what it holds is in the state all the same, as in the
    /// game that was saved. If it slept, whoever joins a session would have another state than the host.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        if let Some(luck) = self.luck.take() {
            let mut store = stores.get_mut(LUCK).at(Tick(0), &Start::ORIGIN);
            store.insert(HOME, luck);
        }
        let own = |details: Details<StableKey>| details.with_forms(|key| keys.from_stable(&key));
        self.gone.retain(|key| {
            let id = keys.from_stable(key);
            let id = id.filter(|id| stores.forms().get::<ReferenceForm>(*id).is_some());
            let Some(id) = id else { return true };
            let mut positions = stores.get_mut(POSITIONS).at(Tick(0), &Start::ORIGIN);
            positions.remove(id);
            false
        });
        self.lying.retain(|key, (details, count)| {
            let id = keys.from_stable(key);
            let id = id.filter(|id| stores.get(POSITIONS).get(*id).is_some());
            let Some(id) = id else { return true };
            let (details, count) = (own(details.clone()), *count);
            let mut lying = stores.get_mut(LYING).at(Tick(0), &Start::ORIGIN);
            lying.insert(id, Lying { details, count });
            false
        });
        self.held.retain(|key, kept| {
            let forms = stores.forms();
            let id = keys.from_stable(key);
            let id = id.filter(|id| base_of(forms, *id).is_some());
            let Some(id) = id else { return true };
            let (mut here, mut asleep) = (Contents::default(), Contents::default());
            for (thing, count) in kept.stacks() {
                let base = keys.from_stable(&thing.base);
                match base.filter(|base| can_be_held(forms, *base)) {
                    Some(base) => {
                        let details = own(thing.details.clone());
                        // All of one base form were in one save, so there is room for them.
                        let _ = here.put(Thing { base, details }, count);
                    }
                    None => {
                        let _ = asleep.put(thing.clone(), count);
                    }
                }
            }
            let mut held = stores.get_mut(HELD).at(Tick(0), &Start::ORIGIN);
            held.insert(id, here);
            *kept = asleep;
            !kept.is_empty()
        });
        self
    }
}

/// Version 1 is whether there are random numbers, and then the seed and how many were drawn as `u64` and the level as
/// `u32`. Then come three lists. An item of the first is a holder and the list of its stacks: the base form, the details and
/// the count as `u32`. An item of the second is a reference, the details and the count. The third is references that are
/// not in the world.
impl SaveSection for ItemsSection {
    type State = Self;
    const ID: SectionId = SectionId::new("items");
    const VERSION: u32 = 1;
    // Without it everybody would hold again what the plugins say, and what was taken would lie in the world again.
    const CAN_START_EMPTY: bool = false;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.bool(state.luck.is_some());
        if let Some(luck) = state.luck {
            out.u64(luck.seed);
            out.u64(luck.drawn);
            out.u32(luck.level);
        }
        out.list(&state.held, |out, (holder, contents)| {
            out.form(holder)?;
            out.list(contents.stacks(), |out, (thing, count)| {
                out.form(&thing.base)?;
                write_stack(&thing.details, count, out)
            })
        })?;
        out.list(&state.lying, |out, (reference, (details, count))| {
            out.form(reference)?;
            write_stack(details, *count, out)
        })?;
        out.list(&state.gone, SectionWriter::form)
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut section = Self::default();
        if input.bool()? {
            section.luck = Some(Luck {
                seed: input.u64()?,
                drawn: input.u64()?,
                level: input.u32()?,
            });
        }
        input.list(|input| {
            let holder = input.form()?;
            let mut contents = Contents::default();
            input.list(|input| {
                let base = input.form()?;
                let (details, count) = read_stack(input)?;
                let thing = Thing { base, details };
                if contents.count(&thing) > 0 {
                    return Err(input.wrong(format!("{holder} has two stacks of one thing")));
                }
                let put = contents.put(thing, count);
                put.map_err(|_| input.wrong(format!("{holder} holds too many of one thing")))
            })?;
            if section.held.contains_key(&holder) {
                return Err(input.wrong(format!("{holder} is there twice")));
            }
            section.held.insert(holder, contents);
            Ok(())
        })?;
        input.list(|input| {
            let reference = input.form()?;
            let lies = read_stack(input)?;
            if section.lying.contains_key(&reference) {
                return Err(input.wrong(format!("{reference} lies there twice")));
            }
            section.lying.insert(reference, lies);
            Ok(())
        })?;
        section.gone = input.list(SectionReader::form)?.into_iter().collect();
        Ok(section)
    }
}

fn write_stack(
    details: &Details<StableKey>,
    count: u32,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    details.write(out, |form, out| out.form(form))?;
    out.u32(count);
    Ok(())
}

fn read_stack(input: &mut SectionReader<'_>) -> Result<(Details<StableKey>, u32), SaveError> {
    let details = Details::read(input, SectionReader::form)?;
    let count = input.u32()?;
    if count == 0 || count > Contents::<StableKey>::MOST {
        return Err(input.wrong(format!("a stack cannot have {count} things")));
    }
    Ok((details, count))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{add, drop, take};
    use crate::testing::{
        ANN, BOX, CHEST, COIN, CUP, Game, LAID, SMITH, bare, id, made, object, of, person, placed,
        records, room,
    };
    use crate::{Condition, Owner};
    use nvsim_core::{Answer, CommandSource};
    use nvsim_world::WorldCommand;
    use nvsim_world::commands::place;

    /// A thing that the mod has.
    const LAMP: u32 = 0x40;

    fn give(holder: FormId, thing: Thing, count: u32) -> add::Command {
        add::Command {
            holder,
            thing,
            count,
        }
    }

    #[test]
    fn what_was_taken_and_dropped_stays_so_after_a_load() {
        let mut game = Game::new();
        let (reference, by) = (of(LAID), of(ANN));
        game.does(take::Command { reference, by }).unwrap();
        let cup = Thing::plain(of(CUP));
        let mut worn = cup;
        worn.details.condition = Condition::new(0.5);
        game.does(give(by, worn, 7)).unwrap();
        for (thing, count) in [(cup, 1), (worn, 3), (worn, 2)] {
            let (holder, at) = (by, [0.0; 3]);
            let dropped = drop::Command {
                holder,
                thing,
                count,
                at,
            };
            game.does(dropped).unwrap();
        }
        // The second one that was dropped is taken again, so its form is there and it is not in the world.
        let reference = made(1);
        game.does(take::Command { reference, by }).unwrap();

        let mut other = Game::new();
        other.load(&game.save());
        assert_eq!(other.hash(), game.hash());
        assert_eq!(other.asleep(), ItemsSection::default());
        assert_eq!(other.holds(by), Some(vec![(worn, 5)]));
        assert_eq!(other.counted(of(CUP)), 8);
        assert_eq!(
            other.save().to_bytes().unwrap(),
            game.save().to_bytes().unwrap()
        );
    }

    /// Puts a body into the world, as a player gets one.
    fn joins(game: &mut Game, base: FormId) -> FormId {
        let (space, at) = (room(), [0.0; 3]);
        let places = WorldCommand::from(place::Command { base, space, at });
        game.send_as(CommandSource::Lab, places);
        let answer = game.tick().remove(0);
        let Answer::Applied { created, .. } = answer else {
            panic!("{answer:?}");
        };
        created.unwrap()
    }

    #[test]
    fn who_has_left_holds_the_same_after_a_load() {
        let mut game = Game::new();
        let body = joins(&mut game, of(SMITH));
        let mut worn = Thing::plain(of(CUP));
        worn.details.condition = Condition::new(0.5);
        let two = vec![(worn, 2), (Thing::plain(of(COIN)), 7)];
        for (thing, count) in &two {
            game.does(give(body, *thing, *count)).unwrap();
        }
        game.takes_out(body);
        assert_eq!(game.holds(body), Some(two.clone()));

        let mut other = Game::new();
        other.load(&game.save());
        assert_eq!(other.holds(body), Some(two));
        assert_eq!(other.hash(), game.hash());
        assert_eq!(other.asleep(), ItemsSection::default());
        assert_eq!(
            other.save().to_bytes().unwrap(),
            game.save().to_bytes().unwrap()
        );
    }

    #[test]
    fn what_a_missing_plugin_has_of_who_has_left_sleeps_until_it_is_back() {
        let base = records();
        let from_base = |local| 0x0100_0000 | local;
        let mods = [
            bare(*b"MISC", from_base(LAMP)),
            bare(*b"NPC_", from_base(0x41)),
        ];
        let base = ("Base.esm", &[][..], &base[..]);
        let whole = || Game::of(&[base, ("Lamps.esp", &["Base.esm"], &mods)]);
        let mut game = whole();
        let (lamp, cup) = (Thing::plain(id(1, LAMP)), Thing::plain(of(CUP)));
        // The second one holds nothing else, and the third one is a person of the mod.
        let bodies = [of(SMITH), of(SMITH), id(1, 0x41)].map(|base| joins(&mut game, base));
        let [human, poor, stranger] = bodies;
        let gifts = [
            (human, cup, 2),
            (human, lamp, 1),
            (poor, lamp, 4),
            (stranger, cup, 3),
        ];
        for (body, thing, count) in gifts {
            game.does(give(body, thing, count)).unwrap();
        }
        for body in bodies {
            game.takes_out(body);
        }

        let mut without = Game::of(&[base]);
        without.load(&game.save());
        assert_eq!(without.holds(human), Some(vec![(cup, 2)]));
        assert_eq!(without.holds(poor), Some(Vec::new()));
        assert_eq!(without.holds(stranger), None);

        let mut back = whole();
        back.load(&without.save());
        assert_eq!(back.asleep(), ItemsSection::default());
        assert_eq!(back.holds(human), Some(vec![(cup, 2), (lamp, 1)]));
        assert_eq!(back.holds(poor), Some(vec![(lamp, 4)]));
        assert_eq!(back.holds(stranger), Some(vec![(cup, 3)]));
        assert_eq!(back.hash(), game.hash());
    }

    #[test]
    fn what_a_missing_plugin_has_sleeps_until_it_is_back() {
        let base = records();
        let from_base = |local| 0x0100_0000 | local;
        let mods = [
            bare(*b"MISC", from_base(LAMP)),
            bare(*b"NPC_", from_base(0x41)),
            placed(from_base(0x42), CHEST, [0.0; 3]),
        ];
        let base = ("Base.esm", &[][..], &base[..]);
        let whole = || Game::of(&[base, ("Lamps.esp", &["Base.esm"], &mods)]);
        let mut game = whole();
        let (lamp, cup) = (Thing::plain(id(1, LAMP)), Thing::plain(of(CUP)));
        let mut owned = cup;
        owned.details.owner = Some(Owner {
            form: id(1, 0x41),
            rank: 0,
        });
        game.does(give(of(BOX), lamp, 4)).unwrap();
        game.does(give(of(BOX), cup, 1)).unwrap();
        game.does(give(of(ANN), owned, 2)).unwrap();
        game.does(give(id(1, 0x42), cup, 3)).unwrap();
        let (holder, thing, count, at) = (of(BOX), lamp, 3, [0.0; 3]);
        let dropped = drop::Command {
            holder,
            thing,
            count,
            at,
        };
        game.does(dropped).unwrap();

        let mut without = Game::of(&[base]);
        without.load(&game.save());
        assert_eq!(without.holds(of(BOX)), Some(vec![(cup, 1)]));
        // The owner is gone, and the things are there.
        assert_eq!(without.holds(of(ANN)), Some(vec![(cup, 2)]));
        without.does(give(of(BOX), cup, 1)).unwrap();

        let mut back = whole();
        back.load(&without.save());
        assert_eq!(back.asleep(), ItemsSection::default());
        assert_eq!(back.holds(of(BOX)), Some(vec![(cup, 2), (lamp, 1)]));
        assert_eq!(back.holds(id(1, 0x42)), Some(vec![(cup, 3)]));
        assert_eq!(back.counted(id(1, LAMP)), 4);
    }

    #[test]
    fn a_reference_that_is_no_thing_any_more_and_a_holder_that_is_gone_sleep() {
        let mut game = Game::new();
        game.does(give(of(ANN), Thing::plain(of(CUP)), 3)).unwrap();
        game.does(give(of(BOX), Thing::plain(of(CUP)), 1)).unwrap();
        // The next version of the plugin has a rock where the cup was, and no person.
        let mut records: Vec<_> = records();
        records.retain(|record| record != &person(ANN, SMITH));
        records.retain(|record| record != &bare(*b"MISC", CUP));
        records.push(object(CUP));
        let mut next = Game::of(&[("Base.esm", &[], &records)]);
        next.load(&game.save());
        assert_eq!(next.holds(of(ANN)), None);
        // A container can have a rock, by the layout of its record.
        assert_eq!(next.holds(of(BOX)).unwrap().len(), 1);
        game.load(&next.save());
        assert_eq!(game.holds(of(ANN)).unwrap()[0].1, 3);
    }

    #[test]
    fn a_section_that_cannot_be_true_is_refused() {
        let game = Game::new();
        let number = |n: u32| n.to_le_bytes().to_vec();
        // Two forms that were made in play: they need no name of a plugin.
        let form = |n: u32| [number(0), number(n)].concat();
        let list = |items: &[Vec<u8>]| {
            [number(u32::try_from(items.len()).unwrap()), items.concat()].concat()
        };
        let stack = |base: u32, count: u32| [form(base), vec![0, 0], number(count)].concat();
        let worn = |part: f32| {
            let part = part.to_le_bytes().to_vec();
            [form(1), vec![1], part, vec![0], number(1)].concat()
        };
        let holder = |stacks: &[Vec<u8>]| [form(9), list(stacks)].concat();
        let most = Contents::<StableKey>::MOST;
        let none = || list(&[]);
        let good = [
            list(&[holder(&[stack(1, most), stack(2, 1)])]),
            none(),
            none(),
        ];
        // No random numbers, and then the lists.
        let read = |parts: &[Vec<u8>]| game.read([&[0], parts.concat().as_slice()].concat());
        assert!(read(&good).is_ok());
        let cases = [
            (
                [list(&[holder(&[stack(1, 0)])]), none(), none()],
                "a stack cannot have 0 things",
            ),
            (
                [list(&[holder(&[stack(1, most + 1)])]), none(), none()],
                "a stack cannot have 2147483648",
            ),
            (
                [list(&[holder(&[stack(1, 1), stack(1, 1)])]), none(), none()],
                "has two stacks of one thing",
            ),
            (
                [
                    list(&[holder(&[stack(1, most), worn(0.5)])]),
                    none(),
                    none(),
                ],
                "holds too many of one thing",
            ),
            (
                [list(&[holder(&[worn(-1.0)])]), none(), none()],
                "-1 is no condition",
            ),
            (
                [list(&[holder(&[]), holder(&[])]), none(), none()],
                "is there twice",
            ),
            (
                [none(), list(&[stack(1, 1), stack(1, 1)]), none()],
                "lies there twice",
            ),
        ];
        for (parts, told) in cases {
            let error = read(&parts).unwrap_err().to_string();
            assert!(error.contains(told), "{told}: {error}");
        }
    }
}
