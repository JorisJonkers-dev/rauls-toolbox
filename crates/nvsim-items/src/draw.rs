// SPDX-License-Identifier: GPL-3.0-only

//! What a container or a person starts with, worked out from the base form.
//!
//! The claims named here are those of `specs/inventory/leveled-lists.md`. How a list is drawn from is mostly
//! `[hypothesis]`, and the request `leveled-draw` waits for it. All of that is in this file.

use nvdata_resolve::FormId;
use nvsim_core::Forms;

use crate::entry::Entry;
use crate::forms::list::List;
use crate::forms::stock::entries_of;
use crate::luck::Luck;
use crate::thing::{can_be_held, can_own, has_health};
use crate::{Contents, Details, Thing};

/// How many draws and gifts one holder can cost. Lists that name each other in a wide tree could go on for ever
/// otherwise.
const MOST_STEPS: u32 = 10_000;

/// A draw reads the whole list, so a longer one costs one step more for each of this many entries.
const ENTRIES_OF_A_STEP: usize = 256;

/// How deep a list can lie in others.
const DEEPEST: usize = 32;

/// What a base form gives to somebody who has nothing yet, and whether that is all of it: a list that contains itself,
/// that lies too deep or that asks for too much gives less.
pub(crate) fn draw(forms: Forms<'_>, base: FormId, luck: &mut Luck) -> (Contents, bool) {
    let mut draw = Draw::new(forms, luck);
    for entry in entries_of(forms, base) {
        match forms.get::<List>(entry.base) {
            Some(list) => draw.list(entry.base, list, entry.count, entry.details),
            None => draw.put(entry.base, entry.count, entry.details),
        }
    }
    (draw.contents, draw.whole)
}

/// What a levelled list gives when it is asked for this count, as if a container had it as its only entry, and whether
/// that is all of it. Nothing when there is no such list.
pub(crate) fn draw_list(
    forms: Forms<'_>,
    list: FormId,
    count: u32,
    luck: &mut Luck,
) -> Option<(Contents, bool)> {
    let form = forms.get::<List>(list)?;
    let mut draw = Draw::new(forms, luck);
    draw.list(list, form, count, Details::default());
    Some((draw.contents, draw.whole))
}

struct Draw<'a> {
    forms: Forms<'a>,
    luck: &'a mut Luck,
    contents: Contents,
    /// The lists that are drawn from now, each inside the one before.
    path: Vec<FormId>,
    steps: u32,
    whole: bool,
}

impl<'a> Draw<'a> {
    fn new(forms: Forms<'a>, luck: &'a mut Luck) -> Self {
        Self {
            forms,
            luck,
            contents: Contents::default(),
            path: Vec::new(),
            steps: MOST_STEPS,
            whole: true,
        }
    }

    /// Whether there is one more step. Without one the rest is left out.
    fn step(&mut self) -> bool {
        self.steps(1)
    }

    /// The same for something that costs more than one.
    fn steps(&mut self, count: u32) -> bool {
        self.steps = self.steps.saturating_sub(count);
        self.whole &= self.steps > 0;
        self.steps > 0
    }

    /// Gives what a list gives when it is asked for this count: C12.
    fn list(&mut self, id: FormId, list: &List, count: u32, details: Details) {
        if self.path.contains(&id) || self.path.len() == DEEPEST {
            self.whole = false;
            return;
        }
        self.path.push(id);
        let (draws, times) = if list.each { (count, 1) } else { (1, count) };
        let longer = u32::try_from(list.entries.len() / ENTRIES_OF_A_STEP);
        let cost = longer.unwrap_or(u32::MAX).saturating_add(1);
        for _ in 0..draws {
            if times == 0 || !self.steps(cost) {
                break;
            }
            // Once for each draw: C11.
            if list.chance_of_nothing > 0 && self.luck.below(100) < list.chance_of_nothing {
                continue;
            }
            if list.all {
                // Whatever their level: C13.
                for (_, entry) in &list.entries {
                    self.entry(entry, times, details);
                }
            } else if let Some(entry) = self.pick(list) {
                self.entry(entry, times, details);
            }
        }
        self.path.pop();
    }

    /// One of the entries that can come, each with equal chance: C8 to C10. How far below the level an entry can lie
    /// (C14) has no limit here, because the value of that setting is not known.
    fn pick<'l>(&mut self, list: &'l List) -> Option<&'l Entry> {
        let levels = list.entries.iter().map(|(level, _)| *level);
        let highest = levels.filter(|level| *level <= self.luck.level).max()?;
        let can_come = |level: u32| level == highest || (list.all_levels && level < highest);
        let there = || list.entries.iter().filter(|(level, _)| can_come(*level));
        let count = u32::try_from(there().count()).unwrap_or(u32::MAX);
        // An entry that is alone needs no luck.
        let place = if count > 1 { self.luck.below(count) } else { 0 };
        there().nth(place as usize).map(|(_, entry)| entry)
    }

    /// Gives an entry of a list so many times. What the outer entry says about its things counts before what the inner
    /// one says.
    fn entry(&mut self, entry: &Entry, times: u32, outer: Details) {
        let count = times.saturating_mul(entry.count);
        let own = entry.details;
        let forms = self.forms;
        let Some(list) = forms.get::<List>(entry.base) else {
            let details = Details {
                condition: outer.condition.or(own.condition),
                owner: outer.owner.or(own.owner),
            };
            self.put(entry.base, count, details);
            return;
        };
        // The condition of an entry that is a list is no condition of a thing: C5.
        let details = Details {
            condition: outer.condition,
            owner: outer.owner.or(own.owner),
        };
        // An inner list is drawn from once for each: C12.
        for _ in 0..count {
            if !self.step() {
                break;
            }
            self.list(entry.base, list, 1, details);
        }
    }

    /// Gives things, as many as there is room for. One whose base form is not there is left out.
    fn put(&mut self, base: FormId, count: u32, mut details: Details) {
        if !can_be_held(self.forms, base) || !self.step() {
            return;
        }
        // The records have a condition for things without health as well.
        if !has_health(self.forms, base) {
            details.condition = None;
        }
        // An owner who is neither a person nor a faction is nobody.
        details.owner = details
            .owner
            .filter(|owner| can_own(self.forms, owner.form));
        let thing = Thing { base, details }.tidy(self.forms);
        let room = Contents::<FormId>::MOST - self.contents.count_of(&base);
        self.whole &= count <= room;
        let _ = self.contents.put(thing, count.min(room));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CHEST, COIN, CUP, GUILD, Game, SMITH, bare, entry, list, more, of};
    use crate::{Condition, Owner};
    use nvdata_testkit::plugin_file::RecordSpec;

    const SWORD: u32 = 0x50;
    const LIST: u32 = 0x60;
    const INNER: u32 = 0x61;

    /// What a chest with these entries gives when the level is 5, and whether that is all.
    fn draws(chest: RecordSpec, lists: &[RecordSpec], seed: u64) -> (Vec<(Thing, u32)>, bool) {
        let mut records = vec![
            bare(*b"MISC", CUP),
            bare(*b"CMNY", COIN),
            bare(*b"WEAP", SWORD),
            bare(*b"NPC_", SMITH),
            bare(*b"FACT", GUILD),
            chest,
        ];
        records.extend_from_slice(lists);
        let game = Game::of(&[("Base.esm", &[], &records)]);
        assert!(game.problems.is_empty(), "{:?}", game.problems);
        let mut luck = Luck {
            seed,
            level: 5,
            ..Luck::default()
        };
        let (contents, whole) = draw(game.stores().forms(), of(CHEST), &mut luck);
        let stacks = contents.stacks().map(|(thing, count)| (*thing, count));
        (stacks.collect(), whole)
    }

    /// A chest with one list, asked for this count.
    fn chest(count: i32) -> RecordSpec {
        bare(*b"CONT", CHEST).sub(b"CNTO", &entry(LIST, count))
    }

    /// How many plain cups and coins a chest with this list gives.
    fn plain(count: i32, lists: &[RecordSpec], seed: u64) -> [u32; 2] {
        let (stacks, whole) = draws(chest(count), lists, seed);
        assert!(whole);
        [CUP, COIN].map(|base| {
            let of_base = stacks
                .iter()
                .find(|(thing, _)| *thing == Thing::plain(of(base)));
            of_base.map_or(0, |(_, count)| *count)
        })
    }

    #[test]
    fn the_highest_level_that_is_not_above_counts_unless_all_levels_do() {
        let entries = [(1, COIN, 1), (5, CUP, 1), (6, SWORD, 1)];
        for seed in 0..20 {
            assert_eq!(plain(9, &[list(LIST, 0, 0, &entries)], seed), [9, 0]);
        }
        let any = list(LIST, 0, 1 | 2, &entries);
        let [cups, coins] = plain(1000, &[any], 1);
        assert_eq!(cups + coins, 1000);
        assert!((430..570).contains(&cups), "{cups}");
        // Nobody has the level for any entry.
        assert_eq!(plain(9, &[list(LIST, 0, 0, &[(6, CUP, 1)])], 1), [0, 0]);
    }

    #[test]
    fn a_count_is_one_draw_unless_each_is_drawn_and_an_entry_multiplies_it() {
        let entries = [(1, COIN, 3), (1, CUP, 3), (1, CUP, 3)];
        let once = |seed| plain(10, &[list(LIST, 0, 0, &entries)], seed);
        assert!(
            (0..20)
                .map(once)
                .all(|gives| gives == [30, 0] || gives == [0, 30])
        );
        let [cups, coins] = plain(1000, &[list(LIST, 0, 2, &entries)], 1);
        assert_eq!(cups + coins, 3000);
        // The entry that stands there twice comes twice as often.
        assert!((1850..2150).contains(&cups), "{cups}");
    }

    #[test]
    fn nothing_comes_by_its_chance_once_for_each_draw() {
        let entries = [(1, CUP, 1)];
        let [cups, _] = plain(1000, &[list(LIST, 25, 2, &entries)], 1);
        assert!((700..800).contains(&cups), "{cups}");
        assert_eq!(plain(10, &[list(LIST, 100, 2, &entries)], 1), [0, 0]);
        assert_eq!(plain(10, &[list(LIST, 255, 4, &entries)], 1), [0, 0]);
    }

    #[test]
    fn a_list_can_give_all_and_can_lie_in_another() {
        let all = [(1, CUP, 2), (50, COIN, 3)];
        assert_eq!(plain(2, &[list(LIST, 0, 4, &all)], 1), [4, 6]);
        // The inner list is drawn from once for each of the count.
        let outer = list(LIST, 0, 0, &[(1, INNER, 500)]);
        let inner = list(INNER, 0, 0, &[(1, CUP, 1), (1, COIN, 1)]);
        let [cups, coins] = plain(2, &[outer, inner], 1);
        assert_eq!(cups + coins, 1000);
        assert!((430..570).contains(&cups), "{cups}");
    }

    #[test]
    fn a_list_that_contains_itself_ends_and_so_does_one_that_grows() {
        let itself = list(LIST, 0, 4, &[(1, CUP, 1), (1, LIST, 1)]);
        let cup = Thing::plain(of(CUP));
        assert_eq!(draws(chest(1), &[itself], 1), (vec![(cup, 1)], false));

        let one = list(LIST, 0, 4, &[(1, INNER, 1)]);
        let other = list(INNER, 0, 4, &[(1, LIST, 9), (1, CUP, 1)]);
        assert_eq!(draws(chest(1), &[one, other], 1), (vec![(cup, 1)], false));

        // Each list asks for the next one 60,000 times.
        let grows = |last: u32| -> Vec<_> {
            let next = |local: u32| if local == last { CUP } else { local + 1 };
            let lists = LIST..=last;
            lists
                .map(|local| list(local, 0, 0, &[(1, next(local), 60_000)]))
                .collect()
        };
        let (stacks, whole) = draws(chest(1), &grows(LIST + 8), 1);
        assert!(!whole && stacks[0].1 > 60_000, "{stacks:?}");
        let (stacks, whole) = draws(chest(i32::MAX), &[list(LIST, 0, 2, &[(1, CUP, 1)])], 1);
        assert!(!whole && stacks[0].1 < MOST_STEPS, "{stacks:?}");
        // A draw from a list of 10,000 entries costs 40 steps, and one more for what it gives.
        let long = list(LIST, 0, 2, &vec![(1, CUP, 1); 10_000]);
        let (stacks, whole) = draws(chest(1000), &[long], 1);
        assert_eq!((stacks, whole), (vec![(cup, 243)], false));
        // A hundred lists, each in the one before.
        let deep = |local: u32| {
            let next = if local == LIST + 99 { CUP } else { local + 1 };
            list(local, 0, 0, &[(1, next, 1)])
        };
        let deep: Vec<_> = (LIST..LIST + 100).map(deep).collect();
        assert_eq!(draws(chest(1), &deep, 1), (vec![], false));
    }

    #[test]
    fn an_entry_says_whose_a_thing_is_and_how_good() {
        let chest = bare(*b"CONT", CHEST)
            .sub(b"CNTO", &entry(SWORD, 1))
            .sub(b"COED", &more(GUILD, 3, 0.5))
            .sub(b"CNTO", &entry(SWORD, 2))
            .sub(b"COED", &more(0, 0, 1.0))
            // The four bytes of a rank are the id of a global for a person, and a cup has no health.
            .sub(b"CNTO", &entry(CUP, 1))
            .sub(b"COED", &more(SMITH, 0x99, 0.5))
            // Nobody owns a coin that belongs to a cup.
            .sub(b"CNTO", &entry(COIN, 1))
            .sub(b"COED", &more(CUP, 0, 1.0))
            // No entry, so what follows it says nothing about the coin either.
            .sub(b"CNTO", &entry(0, 1))
            .sub(b"COED", &more(GUILD, 0, 1.0))
            .sub(b"CNTO", &entry(LIST, 1))
            .sub(b"COED", &more(GUILD, 1, 0.0));
        let list = list(LIST, 0, 4, &[(1, COIN, 5)])
            .sub(
                b"LVLO",
                &[[1, 0, 0, 0], SWORD.to_le_bytes(), [4, 0, 0, 0]].concat(),
            )
            .sub(b"COED", &more(SMITH, 0, 0.25));
        let thing = |base: u32, condition: Option<f32>, owner: Option<(u32, i32)>| {
            let condition = condition.map(|part| Condition::new(part).unwrap());
            let owner = owner.map(|(form, rank)| Owner {
                form: of(form),
                rank,
            });
            let base = of(base);
            let details = Details { condition, owner };
            Thing { base, details }
        };
        let (stacks, whole) = draws(chest, &[list], 1);
        assert!(whole);
        let expected = [
            (thing(CUP, None, Some((SMITH, 0))), 1),
            (thing(COIN, None, None), 1),
            (thing(COIN, None, Some((GUILD, 1))), 5),
            (thing(SWORD, None, None), 2),
            // What the entry of the chest says counts for all that the list gives.
            (thing(SWORD, Some(0.0), Some((GUILD, 1))), 4),
            (thing(SWORD, Some(0.5), Some((GUILD, 3))), 1),
        ];
        assert_eq!(stacks, expected);
    }

    #[test]
    fn what_cannot_be_held_is_left_out_and_a_count_ends_at_the_most() {
        let chest = bare(*b"CONT", CHEST)
            .sub(b"CNTO", &entry(CHEST, 1))
            .sub(b"CNTO", &entry(0x99, 1))
            .sub(b"CNTO", &entry(COIN, -5))
            .sub(b"CNTO", &entry(COIN, 0))
            .sub(b"CNTO", &entry(CUP, i32::MAX));
        let cup = Thing::plain(of(CUP));
        let most = Contents::<FormId>::MOST;
        let all = (vec![(cup, most)], true);
        assert_eq!(draws(chest.clone(), &[], 1), all);
        let chest = chest.sub(b"CNTO", &entry(CUP, 1));
        assert_eq!(draws(chest, &[], 1), (vec![(cup, most)], false));
    }
}
