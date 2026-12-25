// SPDX-License-Identifier: GPL-3.0-only

//! The bodies of the rows in `catalogue/vanilla_items.toml`.
//!
//! Each of the players who a script means gets, gives or is asked by himself: [`BodyCtx::who_gets`] and
//! [`BodyCtx::who_pays`]. When one of them cannot, the others still do, and then the script stops with the reason.
//!
//! What no saved page says is a `[hypothesis]` with the request `script-quest-functions`: what a count of 0 or less
//! does, that a script takes all there is when it asks for more, and that a script goes on after both.

use nvdata_resolve::FormId;
use nvsim_script::{BodyCtx, CallError, FunctionTable, Value, form_at, int_at};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("GetItemCount", get_item_count);
    table.register("AddItem", |ctx, args| {
        let to = ctx.who_gets(ctx.reference()?);
        each(args, &to, |holder, item, count, quiet| {
            ctx.inventory()?.add(holder, item, count, quiet)
        })
    });
    table.register("RemoveItem", |ctx, args| {
        let from = ctx.who_pays(ctx.reference()?);
        each(args, &from, |holder, item, count, quiet| {
            ctx.inventory()?.remove(holder, item, count, quiet)
        })
    });
}

/// Of several players the one who has the most counts. So a script that asks whether the player has enough goes on when
/// one of them has, as a condition does, and one that asks for none finds out that nobody has any.
fn get_item_count(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<Value, CallError> {
    let item = form_at(args, 0, "thing")?;
    let mut most = 0;
    for holder in ctx.who_pays(ctx.reference()?) {
        most = most.max(ctx.inventory()?.count(holder, item)?);
    }
    Ok(Value::Int(most.into()))
}

/// Does it for each of the holders, and then says what was refused first.
fn each(
    args: &[Value],
    holders: &[FormId],
    mut does: impl FnMut(FormId, FormId, u32, bool) -> Result<(), CallError>,
) -> Result<Value, CallError> {
    let item = form_at(args, 0, "thing")?;
    let count = int_at(args, 1).unwrap_or_default();
    if count < 0 {
        return Err(CallError::Failed(format!("{count} is no count of things")));
    }
    // Nobody can hold more than this many.
    let count = u32::try_from(count).unwrap_or(u32::MAX);
    let quiet = int_at(args, 2).unwrap_or_default() != 0;
    let mut done = Ok(Value::Nothing);
    if count > 0 {
        for holder in holders {
            let one = does(*holder, item, count, quiet);
            done = done.and_then(|nothing| one.map(|()| nothing));
        }
    }
    done
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use nvdata_script::Catalogue;
    use nvsim_core::{Change, EventLog, EventSeq, Origin, Tick};
    use nvsim_script::capabilities::{NullLog, WITH_A_TRAIT};
    use nvsim_script::{BindProblem, Players, Recording};

    use super::*;
    use crate::ScriptInventory;
    use crate::stores::held::HELD;
    use crate::testing::{ANN, BOB, BOX, CHEST, CUP, Event, Game, of};

    /// The player as a script names him.
    const PLAYER: u32 = 0x14;

    /// The rows of the game with the bodies of this crate.
    fn functions() -> FunctionTable {
        let mut table = FunctionTable::new(Catalogue::builtin().unwrap(), &WITH_A_TRAIT);
        crate::functions::register(&mut table);
        table
    }

    /// Calls a function on somebody for the players of a script, with a cup as the thing.
    fn call(
        asked: &mut Recording,
        on: u32,
        name: &str,
        numbers: &[i64],
    ) -> Result<Value, CallError> {
        let mut args = vec![Value::Form(Some(of(CUP)))];
        args.extend(numbers.iter().map(|number| Value::Int(*number)));
        functions().call(&mut asked.ctx().on(of(on)), name, &args)
    }

    /// Ann has 5 cups and Bob has 2.
    fn two(players: impl FnOnce(Vec<FormId>) -> Players) -> Recording {
        let mut asked = Recording::new(Origin::Script(of(BOX)));
        asked.players = players([ANN, BOB].map(of).to_vec());
        let held = [((of(ANN), of(CUP)), 5), ((of(BOB), of(CUP)), 2)];
        asked.inventory.held = held.into();
        asked
    }

    fn has(asked: &Recording) -> [u32; 2] {
        [ANN, BOB].map(|who| asked.inventory.held[&(of(who), of(CUP))])
    }

    #[test]
    fn every_row_of_the_things_has_its_body_here_and_every_body_its_row() {
        let table = functions();
        let groups = table.catalogue().groups().iter();
        let mut rows = groups.filter(|group| group.name == "vanilla_items");
        let rows = &rows.next().unwrap().functions;
        assert!(rows.iter().all(|row| table.is_built(&row.name)));
        let problems = table.problems();
        let mut others = problems.iter();
        assert!(
            others.all(|problem| matches!(problem, BindProblem::RowWithoutBody(_))),
            "{problems:?}"
        );
    }

    #[test]
    fn everyone_gets_the_reward_of_a_quest_and_the_one_who_acted_pays() {
        let quest = |acting| move |here| Players::of_a_quest(acting, here);
        let mut asked = two(quest(Some(of(BOB))));
        call(&mut asked, PLAYER, "AddItem", &[3]).unwrap();
        assert_eq!(has(&asked), [8, 5]);
        call(&mut asked, PLAYER, "RemoveItem", &[4]).unwrap();
        assert_eq!(has(&asked), [8, 1]);
        // Without anybody who acted each of them pays, as much as he has.
        let mut asked = two(quest(None));
        call(&mut asked, PLAYER, "RemoveItem", &[4]).unwrap();
        assert_eq!(has(&asked), [1, 0]);
        // Another script gives to the one who acted.
        let mut asked = two(|here| Players::new(Some(of(ANN)), here));
        call(&mut asked, PLAYER, "AddItem", &[1]).unwrap();
        assert_eq!(has(&asked), [6, 2]);
    }

    #[test]
    fn a_question_to_the_player_asks_who_acted_or_else_who_has_the_most() {
        let count = |asked: &mut Recording, on| call(asked, on, "GetItemCount", &[]);
        let mut asked = two(|here| Players::new(Some(of(BOB)), here));
        assert_eq!(count(&mut asked, PLAYER), Ok(Value::Int(2)));
        assert_eq!(count(&mut asked, ANN), Ok(Value::Int(5)));
        let mut asked = two(|here| Players::new(None, here));
        assert_eq!(count(&mut asked, PLAYER), Ok(Value::Int(5)));
        // Nobody plays, so nobody has anything, and a gift is no fault.
        let mut asked = two(|_| Players::default());
        assert_eq!(count(&mut asked, PLAYER), Ok(Value::Int(0)));
        assert_eq!(
            call(&mut asked, PLAYER, "AddItem", &[1]),
            Ok(Value::Nothing)
        );
        assert_eq!(has(&asked), [5, 2]);
    }

    #[test]
    fn the_last_number_hides_the_message() {
        for name in ["AddItem", "RemoveItem"] {
            let mut asked = two(|here| Players::new(None, here));
            call(&mut asked, ANN, name, &[1]).unwrap();
            call(&mut asked, ANN, name, &[1, 0]).unwrap();
            assert_eq!(asked.inventory.quiet, []);
            call(&mut asked, ANN, name, &[1, 1]).unwrap();
            assert_eq!(asked.inventory.quiet, [(of(ANN), of(CUP))]);
        }
    }

    #[test]
    fn a_count_of_nothing_does_nothing_and_less_than_that_stops_the_script() {
        for name in ["AddItem", "RemoveItem"] {
            let mut asked = two(|here| Players::new(None, here));
            // Nobody is asked then, so nobody can refuse.
            asked.inventory.refuse = vec![of(ANN)];
            assert_eq!(call(&mut asked, ANN, name, &[0]), Ok(Value::Nothing));
            asked.inventory.refuse.clear();
            let refused = call(&mut asked, ANN, name, &[-1]).unwrap_err();
            assert_eq!(refused.to_string(), "-1 is no count of things");
            assert_eq!(has(&asked), [5, 2]);
            // Cut to 32 bits it would be 1.
            call(&mut asked, ANN, name, &[0x1_0000_0001]).unwrap();
            assert_eq!(has(&asked)[0], if name == "AddItem" { u32::MAX } else { 0 });
        }
    }

    #[test]
    fn one_who_cannot_take_it_does_not_keep_the_others_from_it() {
        let mut asked = two(|here| Players::of_a_quest(None, here));
        asked.inventory.refuse = vec![of(ANN)];
        let refused = call(&mut asked, PLAYER, "AddItem", &[1]).unwrap_err();
        assert_eq!(refused.to_string(), "00000022 refuses");
        assert_eq!(has(&asked), [5, 3]);
        for name in ["GetItemCount", "AddItem", "RemoveItem"] {
            let mut args = vec![Value::Form(None)];
            args.extend((name != "GetItemCount").then_some(Value::Int(1)));
            let refused = functions().call(&mut asked.ctx().on(of(ANN)), name, &args);
            assert_eq!(
                refused.unwrap_err().to_string(),
                "the script names no thing"
            );
        }
    }

    #[test]
    fn a_script_changes_the_state_of_the_game_and_is_told_why_not() {
        let mut stores = Game::new().fresh();
        let mut events = EventLog::<Event>::new(4, EventSeq(0));
        let origin = Origin::Script(of(BOX));
        let change = Change::new(&mut stores, &mut events, Tick(1), origin.clone());
        let change = RefCell::new(change);
        let (table, players) = (functions(), Players::new(Some(of(ANN)), vec![of(ANN)]));
        let call = |name, on, item, numbers: &[i64]| {
            let (mut held, mut log) = (ScriptInventory::new(&change), NullLog);
            let ctx = BodyCtx::new(&mut log, &origin).on(of(on));
            let mut ctx = ctx.with_players(&players).with_inventory(&mut held);
            let mut args = vec![Value::Form(Some(of(item)))];
            args.extend(numbers.iter().map(|number| Value::Int(*number)));
            let gave = table.call(&mut ctx, name, &args);
            gave.map_err(|why| why.to_string())
        };
        assert_eq!(call("AddItem", PLAYER, CUP, &[7]), Ok(Value::Nothing));
        assert_eq!(call("RemoveItem", PLAYER, CUP, &[3, 1]), Ok(Value::Nothing));
        assert_eq!(call("GetItemCount", ANN, CUP, &[]), Ok(Value::Int(4)));
        assert_eq!(call("RemoveItem", PLAYER, CUP, &[9]), Ok(Value::Nothing));
        assert_eq!(call("GetItemCount", PLAYER, CUP, &[]), Ok(Value::Int(0)));
        let no_thing = call("AddItem", PLAYER, CHEST, &[1]).unwrap_err();
        assert_eq!(no_thing, "00000010 is no thing that can be held");
        let nobody = call("GetItemCount", CUP, CUP, &[]).unwrap_err();
        assert!(
            nobody.contains("there is no container and nobody"),
            "{nobody}"
        );
        drop(change);
        assert!(stores.get(HELD).get(of(ANN)).unwrap().is_empty());
    }
}
