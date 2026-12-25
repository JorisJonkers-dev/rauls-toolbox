// SPDX-License-Identifier: GPL-3.0-only

//! Things go from hand to hand in random orders, and there are always as many.

use nvdata_resolve::FormId;
use proptest::prelude::*;

use crate::commands::{add, drop, move_, take};
use crate::testing::{ANN, BOB, BOX, COIN, CRATE, CUP, GUILD, Game, LAID, made, of};
use crate::{Condition, Contents, ItemCommand, Owner, Thing};

const MOST: u32 = Contents::<FormId>::MOST;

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

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn no_order_of_moves_makes_or_loses_a_thing(
        start in prop::collection::vec((holder(), thing(), count()), 1..12),
        commands in prop::collection::vec(command(), 1..60),
        saved_at in 0..60_usize,
    ) {
        let mut game = Game::new();
        for (holder, thing, count) in start {
            // Some are refused, and those give nothing.
            let _ = game.does(add::Command { holder, thing, count });
        }
        let count = |game: &Game| [CUP, COIN].map(|base| game.counted(of(base)));
        let there = count(&game);
        for (at, command) in commands.into_iter().enumerate() {
            let before = game.hash();
            let stacks = [BOX, CRATE, ANN, BOB].map(|holder| game.holds(of(holder)));
            if game.does(command.clone()).is_err() {
                let after = [BOX, CRATE, ANN, BOB].map(|holder| game.holds(of(holder)));
                prop_assert_eq!(stacks, after, "{:?} was refused", command);
            }
            prop_assert_eq!(count(&game), there, "after {:?}", command);
            prop_assert_ne!(game.hash(), before);
            if at == saved_at {
                let mut other = Game::new();
                other.load(&game.save());
                prop_assert_eq!(other.hash(), game.hash());
                game = other;
            }
        }
    }
}
