// SPDX-License-Identifier: GPL-3.0-only

//! What every container and person holds, and everything that changes it.
//!
//! Commands, scripts and systems call the same functions. Each looks at everything first and writes after that, so it
//! happens whole or not at all.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, Start, StoreKey};

use crate::contents::{Full, Only};
use crate::events::{added, moved, removed};
use crate::holder::holder_base;
use crate::thing::{can_be_held, can_own};
use crate::{Contents, ItemEvent, Thing};

/// What each container and person holds that somebody has looked into. One without an entry is as its plugin has it.
pub const HELD: StoreKey<Contents> = StoreKey::new("items.held");

/// Adds the store of this file. The build calls it. Nothing is worked out for a container that nobody looks into, so
/// the store is empty when a game starts.
pub fn register(start: &mut Start<'_>) {
    start.store(HELD, []);
}

/// Makes things out of nothing and gives them to a container or a person, and says so with one event. A script function
/// that adds an item uses it.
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
    let mut contents = open(change, holder)?;
    let forms = change.forms();
    if !can_be_held(forms, thing.base) {
        let base = thing.base;
        return Err(impossible(format!("{base} is no thing that can be held")));
    }
    if let Some(owner) = thing.details.owner
        && !can_own(forms, owner.form)
    {
        let form = owner.form;
        return Err(impossible(format!("{form} is nobody who can own a thing")));
    }
    put(&mut contents, holder, thing, count)?;
    close(change, holder, contents);
    let event = added::Event {
        holder,
        thing,
        count,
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
    let mut contents = open(change, holder)?;
    take(&mut contents, holder, thing, count)?;
    close(change, holder, contents);
    let event = removed::Event {
        holder,
        thing,
        count,
    };
    change.emit(ItemEvent::from(event).into());
    Ok(())
}

/// Destroys this many things of one base form, whatever their details, and says so with one event for each stack that
/// gave some. A script function that names only the base form uses it. From which stacks they come is told at
/// [`Contents`].
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] like [`remove`]. Nothing is changed then.
pub fn remove_any<E: From<ItemEvent>>(
    change: &mut Change<'_, E>,
    holder: FormId,
    base: FormId,
    count: u32,
) -> Result<(), Refusal> {
    not_zero(count)?;
    let mut contents = open(change, holder)?;
    let picked = contents.pick(&base, count);
    let picked = picked.map_err(|only| too_few(holder, base, count, only))?;
    for (thing, count) in &picked {
        take(&mut contents, holder, *thing, *count)?;
    }
    close(change, holder, contents);
    for (thing, count) in picked {
        let event = removed::Event {
            holder,
            thing,
            count,
        };
        change.emit(ItemEvent::from(event).into());
    }
    Ok(())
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
    let (mut gives, mut gets) = (open(change, from)?, open(change, to)?);
    take(&mut gives, from, thing, count)?;
    put(&mut gets, to, thing, count)?;
    close(change, from, gives);
    close(change, to, gets);
    let event = moved::Event {
        from,
        to,
        thing,
        count,
    };
    change.emit(ItemEvent::from(event).into());
    Ok(())
}

/// What a holder holds now, to change it. Nothing is written until [`close`].
pub(super) fn open<E>(change: &Change<'_, E>, holder: FormId) -> Result<Contents, Refusal> {
    if holder_base(change, holder).is_none() {
        let reason = format!("there is no container and nobody with the id {holder}");
        return Err(impossible(reason));
    }
    Ok(change.read(HELD).get(holder).cloned().unwrap_or_default())
}

/// Writes what a holder holds from now on.
pub(super) fn close<E>(change: &mut Change<'_, E>, holder: FormId, contents: Contents) {
    change.write(HELD).insert(holder, contents);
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
    use crate::testing::{ANN, BOX, CHEST, COIN, CRATE, CUP, GUILD, Game, LAID, SMITH, of};
    use crate::{Condition, Details, Owner};
    use nvsim_core::{EventLog, EventSeq, Origin, Stores, SystemId, Tick};

    const MOST: u32 = Contents::<FormId>::MOST;

    fn owned(base: u32, owner: u32) -> Thing {
        let owner = Some(Owner {
            form: of(owner),
            rank: 2,
        });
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
        let gone = removed::Event {
            holder,
            thing,
            count,
        };
        assert_eq!(said[4], gone.into());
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

    /// A script that names only the base form, with the state in its hands.
    fn script(stores: &mut Stores, base: u32, count: u32) -> Result<usize, String> {
        let mut events = EventLog::<crate::testing::Event>::new(4, EventSeq(0));
        let rule = Origin::System(SystemId("a rule"));
        let mut change = Change::new(stores, &mut events, Tick(1), rule);
        let mut change = change.for_script(of(BOX));
        for thing in [Thing::plain(of(CUP)), owned(CUP, SMITH)] {
            super::add(&mut change, of(BOX), thing, 2).unwrap();
        }
        let done = remove_any(&mut change, of(BOX), of(base), count);
        done.map_err(|refusal| refusal.to_string())?;
        Ok(change.events().since(EventSeq(2)).unwrap().len())
    }

    #[test]
    fn a_script_takes_any_of_a_base_form_and_all_or_none() {
        let mut stores = Game::new().fresh();
        assert_eq!(script(&mut stores, CUP, 3), Ok(2));
        let left = stores.get(HELD).get(of(BOX)).unwrap();
        let left: Vec<_> = left
            .stacks()
            .map(|(thing, count)| (*thing, count))
            .collect();
        assert_eq!(left, [(owned(CUP, SMITH), 1)]);
        let mark = stores.get(HELD).mark(of(BOX)).unwrap();
        assert_eq!(mark.origin, Origin::Script(of(BOX)));

        let mut stores = Game::new().fresh();
        let refusal = script(&mut stores, CUP, 5).unwrap_err();
        assert!(
            refusal.contains("holds 4 of that 00000011, and not 5"),
            "{refusal}"
        );
        assert_eq!(stores.get(HELD).get(of(BOX)).unwrap().count_of(&of(CUP)), 4);
    }
}
