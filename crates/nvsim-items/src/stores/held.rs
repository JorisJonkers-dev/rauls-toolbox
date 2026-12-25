// SPDX-License-Identifier: GPL-3.0-only

//! What every container and person holds, and everything that changes it.
//!
//! Commands, scripts and systems call the same functions. Each looks at everything first and writes after that, so it
//! happens whole or not at all.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, Start, StoreKey};

use crate::contents::{Full, Only};
use crate::draw::{draw, draw_list};
use crate::events::{added, filled, moved, removed};
use crate::holder::holder_base;
use crate::luck::Luck;
use crate::stores::luck::{HOME, LUCK, luck};
use crate::thing::{can_be_held, can_own};
use crate::{Contents, ItemEvent, Thing};

/// What each container and person holds that somebody has looked into. One without an entry is as its plugin has it.
pub const HELD: StoreKey<Contents> = StoreKey::new("items.held");

/// Adds the store of this file. The build calls it. Nothing is worked out for a container that nobody looks into, so
/// the store is empty when a game starts.
pub fn register(start: &mut Start<'_>) {
    start.store(HELD, []);
}

/// Makes things out of nothing and gives them to a container or a person, and says so with one event.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such holder or thing, when the owner in the details
/// is nobody, when the count is 0, or when there is no room for so many. Nothing is changed then.
pub fn add<E: From<ItemEvent>>(
    change: &mut Change<'_, E>,
    holder: FormId,
    thing: Thing,
    count: u32,
) -> Result<(), Refusal> {
    not_zero(count)?;
    let mut open = Open::new(change);
    let mut contents = open.holder(change, holder)?;
    let forms = change.forms();
    if !can_be_held(forms, thing.base) {
        return Err(no_thing(thing.base));
    }
    if let Some(owner) = thing.details.owner
        && !can_own(forms, owner.form)
    {
        let form = owner.form;
        return Err(impossible(format!("{form} is nobody who can own a thing")));
    }
    let thing = thing.tidy(forms);
    put(&mut contents, holder, thing, count)?;
    open.close(change, [(holder, contents)]);
    let quiet = false;
    let event = added::Event {
        holder,
        thing,
        count,
        quiet,
    };
    change.emit(ItemEvent::from(event).into());
    Ok(())
}

/// Destroys things that a container or a person holds, and says so with one event.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such holder, when the count is 0, or when it does
/// not hold so many of exactly this thing. Nothing is changed then.
pub fn remove<E: From<ItemEvent>>(
    change: &mut Change<'_, E>,
    holder: FormId,
    thing: Thing,
    count: u32,
) -> Result<(), Refusal> {
    not_zero(count)?;
    let mut open = Open::new(change);
    let mut contents = open.holder(change, holder)?;
    let thing = thing.tidy(change.forms());
    take(&mut contents, holder, thing, count)?;
    open.close(change, [(holder, contents)]);
    let quiet = false;
    let event = removed::Event {
        holder,
        thing,
        count,
        quiet,
    };
    change.emit(ItemEvent::from(event).into());
    Ok(())
}

/// Makes plain things of one base form, or what a levelled list gives, and says so with one event for each stack. A
/// script function that names only a form uses it. What a list gives when it is asked for a count is a `[hypothesis]`, as
/// for the entry of a container: claim C12 of `specs/inventory/leveled-lists.md`.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] like [`add`], and when a list contains itself or gives too much for one time. Nothing
/// is changed then.
pub fn add_any<E: From<ItemEvent>>(
    change: &mut Change<'_, E>,
    holder: FormId,
    base: FormId,
    count: u32,
    quiet: bool,
) -> Result<(), Refusal> {
    not_zero(count)?;
    let mut open = Open::new(change);
    let mut contents = open.holder(change, holder)?;
    let forms = change.forms();
    let given = match draw_list(forms, base, count, &mut open.luck) {
        Some((given, true)) => given
            .stacks()
            .map(|(thing, count)| (*thing, count))
            .collect(),
        Some((_, false)) => {
            let reason = format!("the list {base} contains itself, or it gives too much");
            return Err(impossible(reason));
        }
        None if can_be_held(forms, base) => vec![(Thing::plain(base), count)],
        None => return Err(no_thing(base)),
    };
    for (thing, count) in &given {
        put(&mut contents, holder, *thing, *count)?;
    }
    open.close(change, [(holder, contents)]);
    for (thing, count) in given {
        let event = added::Event {
            holder,
            thing,
            count,
            quiet,
        };
        change.emit(ItemEvent::from(event).into());
    }
    Ok(())
}

/// Destroys this many things of one base form, whatever their details, or all of them when there are not so many. It says
/// so with one event for each stack that gave some, and returns how many there were. A script function that names only a
/// form uses it. From which stacks they come is told at [`Contents`].
///
/// That a script takes what there is when it asks for more is a `[hypothesis]` with the request
/// `script-quest-functions`. A move between two holders takes all or none.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such holder. Nothing is changed then.
pub fn remove_any<E: From<ItemEvent>>(
    change: &mut Change<'_, E>,
    holder: FormId,
    base: FormId,
    count: u32,
    quiet: bool,
) -> Result<u32, Refusal> {
    let count = count.min(count_of(change, holder, base)?);
    if count == 0 {
        return Ok(0);
    }
    let mut contents = change.read(HELD).get(holder).cloned().unwrap_or_default();
    let picked = contents.pick(&base, count);
    let picked = picked.map_err(|only| too_few(holder, base, count, only))?;
    for (thing, count) in &picked {
        take(&mut contents, holder, *thing, *count)?;
    }
    change.write(HELD).insert(holder, contents);
    for (thing, count) in picked {
        let event = removed::Event {
            holder,
            thing,
            count,
            quiet,
        };
        change.emit(ItemEvent::from(event).into());
    }
    Ok(count)
}

/// How many things of one base form a container or a person holds, whatever their details. When nobody has looked before,
/// that is somebody who looks now: see [`look`].
///
/// # Errors
///
/// As [`look`].
pub fn count_of<E: From<ItemEvent>>(
    change: &mut Change<'_, E>,
    holder: FormId,
    base: FormId,
) -> Result<u32, Refusal> {
    // A script asks in every tick, so what was looked into is not copied.
    if holder_base(change, holder).is_none() || change.read(HELD).get(holder).is_none() {
        look(change, holder)?;
    }
    let contents = change.read(HELD).get(holder);
    Ok(contents.map_or(0, |contents| contents.count_of(&base)))
}

/// Moves things from one container or person to another, and says so with one event. No thing is made and none is lost.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when one of the two is no holder, when both are the same, when the
/// count is 0, when the first does not hold so many of exactly this thing, or when the second has no room for them.
/// Nothing is changed then.
pub fn move_things<E: From<ItemEvent>>(
    change: &mut Change<'_, E>,
    from: FormId,
    to: FormId,
    thing: Thing,
    count: u32,
) -> Result<(), Refusal> {
    not_zero(count)?;
    if from == to {
        return Err(impossible(format!(
            "{from} cannot give something to itself"
        )));
    }
    let mut open = Open::new(change);
    let mut gives = open.holder(change, from)?;
    let mut gets = open.holder(change, to)?;
    let thing = thing.tidy(change.forms());
    take(&mut gives, from, thing, count)?;
    put(&mut gets, to, thing, count)?;
    open.close(change, [(from, gives), (to, gets)]);
    let event = moved::Event {
        from,
        to,
        thing,
        count,
    };
    change.emit(ItemEvent::from(event).into());
    Ok(())
}

/// Somebody looks at what a container or a person holds. When nobody has done so before, it is worked out now. After that
/// it is in [`HELD`], and only what somebody does changes it.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such holder. Nothing is changed then.
pub fn look<E: From<ItemEvent>>(change: &mut Change<'_, E>, holder: FormId) -> Result<(), Refusal> {
    let mut open = Open::new(change);
    let contents = open.holder(change, holder)?;
    if !open.filled.is_empty() {
        open.close(change, [(holder, contents)]);
    }
    Ok(())
}

/// The holders that one change is about. It works on copies, and nothing is written until [`Open::close`].
pub(super) struct Open {
    luck: Luck,
    /// Who was looked into for the first time.
    filled: Vec<filled::Event>,
}

impl Open {
    pub(super) fn new<E>(change: &Change<'_, E>) -> Self {
        let luck = luck(change.read(LUCK));
        let filled = Vec::new();
        Self { luck, filled }
    }

    /// What this one holds. When nobody has looked before, it is worked out now.
    pub(super) fn holder<E>(
        &mut self,
        change: &Change<'_, E>,
        holder: FormId,
    ) -> Result<Contents, Refusal> {
        let base = holder_base(change, holder).ok_or_else(|| {
            let reason = format!("there is no container and nobody with the id {holder}");
            impossible(reason)
        })?;
        if let Some(contents) = change.read(HELD).get(holder) {
            return Ok(contents.clone());
        }
        let (contents, whole) = draw(change.forms(), base, &mut self.luck);
        self.filled.push(filled::Event { holder, whole });
        Ok(contents)
    }

    /// Writes what the holders have from now on.
    pub(super) fn close<E: From<ItemEvent>, const N: usize>(
        self,
        change: &mut Change<'_, E>,
        holders: [(FormId, Contents); N],
    ) {
        if self.luck != luck(change.read(LUCK)) {
            change.write(LUCK).insert(HOME, self.luck);
        }
        for (holder, contents) in holders {
            change.write(HELD).insert(holder, contents);
        }
        for event in self.filled {
            change.emit(ItemEvent::from(event).into());
        }
    }
}

pub(super) fn put(
    contents: &mut Contents,
    holder: FormId,
    thing: Thing,
    count: u32,
) -> Result<(), Refusal> {
    contents.put(thing, count).map_err(|Full| {
        let base = thing.base;
        impossible(format!("{holder} has no room for {count} more of {base}"))
    })
}

pub(super) fn take(
    contents: &mut Contents,
    holder: FormId,
    thing: Thing,
    count: u32,
) -> Result<(), Refusal> {
    let done = contents.take(&thing, count);
    done.map_err(|only| too_few(holder, thing.base, count, only))
}

fn no_thing(base: FormId) -> Refusal {
    impossible(format!("{base} is no thing that can be held"))
}

fn too_few(holder: FormId, base: FormId, count: u32, Only(there): Only) -> Refusal {
    impossible(format!(
        "{holder} holds {there} of that {base}, and not {count}"
    ))
}

pub(super) fn not_zero(count: u32) -> Result<(), Refusal> {
    if count == 0 {
        return Err(impossible("0 things cannot be moved".to_owned()));
    }
    Ok(())
}

pub(super) fn impossible(reason: String) -> Refusal {
    Refusal::Impossible { reason }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{add, move_, remove};
    use crate::testing::{
        ANN, BOX, CHEST, COIN, CRATE, CUP, GUILD, Game, LAID, SMITH, bare, entry, list, of, records,
    };
    use crate::{Condition, Details, Owner};
    use nvsim_core::{EventLog, EventSeq, Origin, Stores, SystemId, Tick};

    const MOST: u32 = Contents::<FormId>::MOST;

    fn owned(base: u32, owner: u32) -> Thing {
        // Only a faction has ranks.
        let rank = if owner == GUILD { 2 } else { 0 };
        let form = of(owner);
        let owner = Some(Owner { form, rank });
        let condition = Condition::new(0.5);
        let details = Details { condition, owner };
        let base = of(base);
        Thing { base, details }
    }

    fn give(holder: u32, thing: Thing, count: u32) -> add::Command {
        let holder = of(holder);
        add::Command {
            holder,
            thing,
            count,
        }
    }

    fn pass_on(from: u32, to: u32, thing: Thing, count: u32) -> move_::Command {
        let (from, to) = (of(from), of(to));
        move_::Command {
            from,
            to,
            thing,
            count,
        }
    }

    #[test]
    fn things_are_made_moved_and_destroyed_and_events_say_so() {
        let mut game = Game::new();
        assert_eq!(game.holds(of(BOX)), None);
        let (cup, own) = (Thing::plain(of(CUP)), owned(CUP, GUILD));
        game.does(give(BOX, cup, 5)).unwrap();
        game.does(give(BOX, own, 1)).unwrap();
        game.does(pass_on(BOX, ANN, cup, 2)).unwrap();
        game.does(pass_on(BOX, ANN, own, 1)).unwrap();
        let holder = of(ANN);
        let count = 1;
        let thing = cup;
        game.does(remove::Command {
            holder,
            thing,
            count,
        })
        .unwrap();
        assert_eq!(game.holds(of(BOX)), Some(vec![(cup, 3)]));
        assert_eq!(game.holds(of(ANN)), Some(vec![(cup, 1), (own, 1)]));
        let said = game.said();
        let moved = moved::Event {
            from: of(BOX),
            to: of(ANN),
            thing: cup,
            count: 2,
        };
        assert_eq!(said.len(), 5);
        assert_eq!(said[2], moved.into());
        let quiet = false;
        let gone = removed::Event {
            holder,
            thing,
            count,
            quiet,
        };
        assert_eq!(said[4], gone.into());

        // A whole condition says nothing, so this is the same cup.
        let mut whole = cup;
        whole.details.condition = Some(Condition::WHOLE);
        game.does(pass_on(ANN, BOX, whole, 1)).unwrap();
        game.does(give(ANN, whole, 1)).unwrap();
        assert_eq!(game.holds(of(BOX)), Some(vec![(cup, 4)]));
    }

    #[test]
    fn what_cannot_be_moved_is_refused_and_nothing_is_half_done() {
        let mut game = Game::new();
        let (cup, coin) = (Thing::plain(of(CUP)), Thing::plain(of(COIN)));
        game.does(give(BOX, cup, 2)).unwrap();
        game.does(give(BOX, coin, 9)).unwrap();
        game.does(give(ANN, coin, MOST)).unwrap();
        let before = (game.holds(of(BOX)), game.holds(of(ANN)), game.said().len());
        let nobody = "there is no container and nobody with the id";
        let cases = [
            (
                pass_on(BOX, ANN, cup, 3).into(),
                "holds 2 of that 00000011, and not 3",
            ),
            (
                pass_on(BOX, ANN, owned(CUP, GUILD), 1).into(),
                "holds 0 of that",
            ),
            (pass_on(BOX, ANN, cup, 0).into(), "0 things cannot be moved"),
            (
                pass_on(BOX, ANN, coin, 1).into(),
                "has no room for 1 more of 00000012",
            ),
            (
                pass_on(BOX, BOX, cup, 1).into(),
                "00000020 cannot give something to itself",
            ),
            (pass_on(BOX, 0x99, cup, 1).into(), nobody),
            // A cup that lies there, a base form and somebody's base form hold nothing.
            (pass_on(BOX, LAID, cup, 1).into(), nobody),
            (pass_on(CHEST, BOX, cup, 1).into(), nobody),
            (pass_on(BOX, SMITH, cup, 1).into(), nobody),
            (give(ANN, owned(COIN, GUILD), 1).into(), "has no room"),
            (
                give(BOX, Thing::plain(of(CHEST)), 1).into(),
                "is no thing that can be held",
            ),
            (
                give(BOX, Thing::plain(of(0x99)), 1).into(),
                "is no thing that can be held",
            ),
            (
                give(BOX, owned(CUP, CHEST), 1).into(),
                "is nobody who can own a thing",
            ),
        ];
        for (command, told) in cases {
            let command: crate::ItemCommand = command;
            let refusal = game.does(command.clone()).unwrap_err();
            assert!(refusal.contains(told), "{command:?}: {refusal}");
        }
        assert_eq!(before, (game.holds(of(BOX)), game.holds(of(ANN)), before.2));
        assert_eq!(game.holds(of(CRATE)), None);
    }

    /// What a script does that names only the base form, in the first tick of a game. Gives what the box holds after it,
    /// and what was said.
    fn script<T>(
        game: &Game,
        does: impl FnOnce(&mut Change<'_, crate::testing::Event>) -> T,
    ) -> (T, Stores, Vec<ItemEvent>) {
        let mut stores = game.fresh();
        let mut events = EventLog::<crate::testing::Event>::new(4, EventSeq(0));
        let rule = Origin::System(SystemId("a rule"));
        let mut change = Change::new(&mut stores, &mut events, Tick(1), rule);
        let done = does(&mut change.for_script(of(BOX)));
        let said = events.since(EventSeq(0)).unwrap().map(|record| {
            let crate::testing::Event::Items(event) = &record.event else {
                panic!("{:?}", record.event)
            };
            event.clone()
        });
        (done, stores, said.collect())
    }

    fn stacks(stores: &Stores) -> Vec<(Thing, u32)> {
        let held = stores.get(HELD).get(of(BOX)).into_iter();
        let stacks = held.flat_map(Contents::stacks);
        stacks.map(|(thing, count)| (*thing, count)).collect()
    }

    #[test]
    fn a_script_takes_any_of_a_base_form_and_no_more_than_there_are() {
        let game = Game::new();
        let takes = |count| {
            script(&game, |change| {
                for thing in [Thing::plain(of(CUP)), owned(CUP, SMITH)] {
                    super::add(change, of(BOX), thing, 2).unwrap();
                }
                remove_any(change, of(BOX), of(CUP), count, true)
            })
        };
        let (done, stores, said) = takes(3);
        assert_eq!(done, Ok(3));
        assert_eq!(stacks(&stores), [(owned(CUP, SMITH), 1)]);
        let mark = stores.get(HELD).mark(of(BOX)).unwrap();
        assert_eq!(mark.origin, Origin::Script(of(BOX)));
        // One for the first look, two for what was given, and one for each stack.
        let quiet = said.iter().map(|event| match event {
            ItemEvent::Added(event) => Some((event.count, event.quiet)),
            ItemEvent::Removed(event) => Some((event.count, event.quiet)),
            _ => None,
        });
        let quiet: Vec<_> = quiet.flatten().collect();
        assert_eq!(quiet, [(2, false), (2, false), (2, true), (1, true)]);

        let (done, stores, _) = takes(5);
        assert_eq!((done, stacks(&stores)), (Ok(4), vec![]));
        let nobody = script(&game, |change| {
            remove_any(change, of(LAID), of(CUP), 1, false)
        });
        assert!(nobody.0.is_err() && nobody.2.is_empty());
    }

    #[test]
    fn a_question_opens_a_container_once_and_counts_all_stacks_of_a_base_form() {
        let mut records = records();
        let entry = entry(CUP, 3);
        records[0] = bare(*b"CONT", CHEST).sub(b"CNTO", &entry);
        let game = Game::of(&[("Base.esm", &[], &records)]);
        let (counts, stores, said) = script(&game, |change| {
            let first = count_of(change, of(BOX), of(CUP));
            super::add(change, of(BOX), owned(CUP, SMITH), 2).unwrap();
            let coins = count_of(change, of(BOX), of(COIN));
            [first, count_of(change, of(BOX), of(CUP)), coins].map(Result::unwrap)
        });
        assert_eq!(counts, [3, 5, 0]);
        assert_eq!(stacks(&stores).len(), 2);
        let filled = said.iter().filter(|it| matches!(it, ItemEvent::Filled(_)));
        assert_eq!(filled.count(), 1);
        let nobody = script(&game, |change| {
            // Even when there is something about it from before, such as from another version of a plugin.
            let left = change.read(HELD).get(of(BOX)).cloned().unwrap_or_default();
            change.write(HELD).insert(of(LAID), left);
            count_of(change, of(LAID), of(CUP))
        });
        assert!(nobody.0.is_err());
    }

    #[test]
    fn a_script_gives_plain_things_and_what_a_list_gives() {
        const BOTH: u32 = 0x40;
        const ITSELF: u32 = 0x41;
        let mut records = records();
        // The mark 4 gives every entry.
        records.push(list(BOTH, 0, 4, &[(1, CUP, 1), (1, COIN, 5)]));
        records.push(list(ITSELF, 0, 4, &[(1, CUP, 1), (1, ITSELF, 1)]));
        let game = Game::of(&[("Base.esm", &[], &records)]);
        let gives = |base, count| {
            let (done, stores, said) = script(&game, |change| {
                add_any(change, of(BOX), of(base), count, true)
            });
            let all_quiet = said.iter().all(|event| match event {
                ItemEvent::Added(event) => event.quiet,
                _ => true,
            });
            assert!(all_quiet);
            let done = done.map_err(|refusal| refusal.to_string());
            done.map(|()| stacks(&stores))
        };
        let (cup, coin) = (Thing::plain(of(CUP)), Thing::plain(of(COIN)));
        assert_eq!(gives(CUP, 2), Ok(vec![(cup, 2)]));
        assert_eq!(gives(BOTH, 2), Ok(vec![(cup, 2), (coin, 10)]));
        let refused = |base, count| gives(base, count).unwrap_err();
        assert!(refused(ITSELF, 1).contains("contains itself"));
        assert!(refused(CHEST, 1).contains("is no thing that can be held"));
        assert!(refused(CUP, 0).contains("0 things"));
        assert!(refused(CUP, u32::MAX).contains("has no room for"));
    }
}
