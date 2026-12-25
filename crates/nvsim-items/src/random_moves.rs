// SPDX-License-Identifier: GPL-3.0-only

//! Things go from hand to hand in random orders, and there are always as many.

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvsim_core::Precision;
use nvsim_world::stores::positions::POSITIONS;
use proptest::prelude::*;

use crate::commands::{add, drop, look, move_, take};
use crate::stores::held::HELD;
use crate::stores::luck::LUCK;
use crate::stores::lying::LYING;
use crate::testing::{
    ANN, BOB, BOX, CHEST, COIN, CRATE, CUP, GUILD, Game, LAID, SMITH, bare, entry, list, made, of,
    records,
};
use crate::{Condition, Contents, ItemCommand, Owner, Thing};

const MOST: u32 = Contents::<FormId>::MOST;

const LIST: u32 = 0x60;

/// The world of the tests, in which a chest starts with a list of cups and coins and everybody with ten coins.
fn game() -> Game {
    let mut records = records();
    records.retain(|record| ![bare(*b"CONT", CHEST), bare(*b"NPC_", SMITH)].contains(record));
    records.push(bare(*b"CONT", CHEST).sub(b"CNTO", &entry(LIST, 8)));
    records.push(bare(*b"NPC_", SMITH).sub(b"CNTO", &entry(COIN, 10)));
    records.push(list(LIST, 0, 2, &[(1, CUP, 1), (1, COIN, 1)]));
    Game::of(&[("Base.esm", &[], &records)])
}

/// Somebody, a container, or an id that holds nothing.
fn holder() -> impl Strategy<Value = FormId> {
    prop::sample::select(vec![BOX, CRATE, ANN, BOB, LAID]).prop_map(of)
}

fn thing() -> impl Strategy<Value = Thing> {
    let base = prop::sample::select(vec![CUP, COIN]).prop_map(of);
    (base, any::<bool>(), any::<bool>()).prop_map(|(base, worn, owned)| {
        let mut thing = Thing::plain(base);
        let (form, rank) = (of(GUILD), 0);
        thing.details.condition = worn.then(|| Condition::new(0.5).unwrap());
        thing.details.owner = owned.then_some(Owner { form, rank });
        thing
    })
}

fn count() -> impl Strategy<Value = u32> {
    prop_oneof![
        12 => 0..6_u32,
        1 => prop::sample::select(vec![MOST - 2, MOST, MOST + 1, u32::MAX]),
    ]
}

/// The cup of the plugin, or what was dropped first, second and so on, also when it was not dropped yet.
fn reference() -> impl Strategy<Value = FormId> {
    (0..12_u32).prop_map(|at| at.checked_sub(1).map_or(of(LAID), made))
}

fn command() -> impl Strategy<Value = ItemCommand> {
    prop_oneof![
        (holder(), holder(), thing(), count()).prop_map(|(from, to, thing, count)| {
            move_::Command {
                from,
                to,
                thing,
                count,
            }
            .into()
        }),
        (holder(), thing(), count()).prop_map(|(holder, thing, count)| {
            let at = [0.0; 3];
            drop::Command {
                holder,
                thing,
                count,
                at,
            }
            .into()
        }),
        (reference(), holder()).prop_map(|(reference, by)| take::Command { reference, by }.into()),
    ]
}

/// What the commands of these tests can change, without the clock, which goes on in every tick.
fn state(game: &Game) -> [Sha256; 4] {
    let stores = game.stores();
    let exact = Precision::Exact;
    [
        stores.get(HELD).digest(exact),
        stores.get(LYING).digest(exact),
        stores.get(LUCK).digest(exact),
        stores.get(POSITIONS).digest(exact),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn no_order_of_moves_makes_or_loses_a_thing(
        start in prop::collection::vec((holder(), thing(), count()), 1..12),
        commands in prop::collection::vec(command(), 1..60),
        saved_at in 0..60_usize,
    ) {
        let mut game = game();
        for holder in [BOX, CRATE, ANN, BOB].map(of) {
            game.does(look::Command { holder }).unwrap();
        }
        for (holder, thing, count) in start {
            // Some are refused, and those give nothing.
            let _ = game.does(add::Command { holder, thing, count });
        }
        let count = |game: &Game| [CUP, COIN].map(|base| game.counted(of(base)));
        let there = count(&game);
        prop_assert!(there.iter().sum::<u64>() >= 37);
        for (at, command) in commands.into_iter().enumerate() {
            let before = state(&game);
            let done = game.does(command.clone());
            // A refusal changes nothing, and everything else changes something.
            let is_same = state(&game) == before;
            prop_assert_eq!(done.is_err(), is_same, "{:?} gave {:?}", command, done);
            prop_assert_eq!(count(&game), there, "after {:?}", command);
            if at == saved_at {
                let mut other = self::game();
                other.load(&game.save());
                prop_assert_eq!(other.hash(), game.hash());
                game = other;
            }
        }
    }
}
