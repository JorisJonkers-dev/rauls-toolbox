// SPDX-License-Identifier: GPL-3.0-only

//! Things that lie in the world, and how they get there and away.

use nvdata_resolve::FormId;
use nvsim_core::{Change, HashState, Refusal, Start, StateHash, StoreKey};
use nvsim_world::WorldEvent;
use nvsim_world::forms::reference::ReferenceForm;
use nvsim_world::stores::disabled::{DISABLED, is_enabled};
use nvsim_world::stores::positions::{POSITIONS, place_reference};

use super::held::{Open, impossible, not_zero, put, take};
use crate::events::{dropped, taken};
use crate::holder::space_of;
use crate::thing::can_be_taken;
use crate::{Details, ItemEvent, Thing};

/// What a reference in the world is besides one plain thing of its base form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lying {
    /// What sets the things apart from others of the base form.
    pub details: Details,
    /// How many there are. A reference can stand for a whole stack: `[documented]`, claim C5 of
    /// `specs/inventory/stacks.md`.
    pub count: u32,
}

/// One plain thing.
impl Default for Lying {
    fn default() -> Self {
        let details = Details::default();
        Self { details, count: 1 }
    }
}

impl HashState for Lying {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.details);
        hash.put(&self.count);
    }
}

/// The references that stand for more than one plain thing. One without an entry is one plain thing.
///
/// A plugin can give a reference a count, an owner and a condition too. They are not read yet, because the form of a
/// reference belongs to `nvsim-world` and does not have them.
pub const LYING: StoreKey<Lying> = StoreKey::new("items.lying");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(LYING, []);
}

/// Somebody or a container takes what a reference stands for, all of it. The reference is not in the world after that.
/// One event says so.
///
/// Its form stays, also when it was made in play, because a script can still hold its id. So does the form of every
/// thing that was dropped and taken again: `nvsim-world` cannot give one back yet.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such reference or holder, when the reference is
/// nothing that can be carried, or when there is no room. Nothing is changed then.
pub fn take_reference<E: From<ItemEvent>>(
    change: &mut Change<'_, E>,
    reference: FormId,
    by: FormId,
) -> Result<(), Refusal> {
    let is_there = change.read(POSITIONS).get(reference).is_some();
    let form = change.forms().get::<ReferenceForm>(reference);
    let base = form.filter(|_| is_there).map(|form| form.base);
    let base = base.ok_or_else(|| {
        impossible(format!(
            "there is no placed reference with the id {reference}"
        ))
    })?;
    if !is_enabled(change.read(DISABLED), reference) {
        return Err(impossible(format!("{reference} is switched off")));
    }
    if !can_be_taken(change.forms(), base) {
        return Err(impossible(format!("{reference} cannot be carried")));
    }
    let lies = change.read(LYING).get(reference).copied();
    let Lying { details, count } = lies.unwrap_or_default();
    let thing = Thing { base, details };
    let mut open = Open::new(change);
    let mut contents = open.holder(change, by)?;
    put(&mut contents, by, thing, count)?;

    // No function of `nvsim-world` takes a reference away, and what has no position is not in the world.
    change.write(POSITIONS).remove(reference);
    if lies.is_some() {
        change.write(LYING).remove(reference);
    }
    open.close(change, [(by, contents)]);
    let event = taken::Event {
        reference,
        by,
        thing,
        count,
    };
    change.emit(ItemEvent::from(event).into());
    Ok(())
}

/// Puts things that a container or a person holds into the world at X, Y and Z, as one reference for the whole count,
/// and returns its id. It is in the space of the holder. It keeps the details, as the drop functions of an extender do: `[documented]`, claim C5 of
/// `specs/inventory/stacks.md`.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason like [`remove`](super::held::remove) and
/// [`place_reference`], and when the holder is in no space. Nothing is changed then.
pub fn drop_things<E: From<ItemEvent> + From<WorldEvent>>(
    change: &mut Change<'_, E>,
    holder: FormId,
    thing: Thing,
    count: u32,
    at: [f32; 3],
) -> Result<FormId, Refusal> {
    not_zero(count)?;
    let mut open = Open::new(change);
    let mut contents = open.holder(change, holder)?;
    let thing = thing.tidy(change.forms());
    take(&mut contents, holder, thing, count)?;
    let space = space_of(change, holder).ok_or_else(|| {
        impossible(format!(
            "{holder} is in no space, so nothing can lie beside it"
        ))
    })?;
    // The last thing that can be refused, and it changes nothing then.
    let reference = place_reference(change, thing.base, space, at)?;
    open.close(change, [(holder, contents)]);
    let details = thing.details;
    let lies = Lying { details, count };
    if lies != Lying::default() {
        change.write(LYING).insert(reference, lies);
    }
    let event = dropped::Event {
        holder,
        reference,
        thing,
        count,
    };
    change.emit(ItemEvent::from(event).into());
    Ok(reference)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{add, drop, take};
    use crate::rows::lying::LyingRow;
    use crate::testing::{ANN, BOB, BOX, COIN, CUP, Game, LAID, SMITH, WORN, made, of, room};
    use crate::{Condition, Contents, ItemCommand};
    use nvsim_core::{Answer, CommandSource, PeerId};
    use nvsim_world::commands::{move_, place};
    use nvsim_world::rows::reference::ReferenceRow;

    fn take(reference: FormId, by: u32) -> take::Command {
        let by = of(by);
        take::Command { reference, by }
    }

    fn drop(holder: u32, thing: Thing, count: u32, x: f32) -> drop::Command {
        let (holder, at) = (of(holder), [x, 0.0, 0.0]);
        drop::Command {
            holder,
            thing,
            count,
            at,
        }
    }

    #[test]
    fn a_thing_is_taken_dropped_and_taken_again() {
        let mut game = Game::new();
        let cup = Thing::plain(of(CUP));
        let (mut world, _) = game.sim.world().subscribe::<ReferenceRow>();
        let (mut lying, _) = game.sim.world().subscribe::<LyingRow>();
        assert_eq!(game.counted(of(CUP)), 1);

        game.does(take(of(LAID), ANN)).unwrap();
        assert_eq!(game.holds(of(ANN)), Some(vec![(cup, 1)]));
        assert_eq!(game.sim.world().project(&mut world).removed, [of(LAID)]);

        // It lies there again, as another reference, and one plain thing has no row of its own.
        let lies = game.does(drop(ANN, cup, 1, 5.0)).unwrap().unwrap();
        assert_eq!(lies, made(0));
        assert_eq!(game.holds(of(ANN)), Some(vec![]));
        let row = &game.sim.world().project(&mut world).added[0];
        assert_eq!((row.0, row.1.base), (lies, of(CUP)));
        assert_eq!(row.1.space, Some(room()));
        assert_eq!(row.1.position.xyz(), [5.0, 0.0, 0.0]);
        assert_eq!(game.sim.world().project(&mut lying).added, []);

        game.does(take(lies, BOB)).unwrap();
        assert_eq!(game.holds(of(BOB)), Some(vec![(cup, 1)]));
        assert_eq!(game.counted(of(CUP)), 1);
        let said = game.said();
        assert_eq!(said.len(), 3);
        let event = taken::Event {
            reference: lies,
            by: of(BOB),
            thing: cup,
            count: 1,
        };
        assert_eq!(said[2], event.into());
    }

    #[test]
    fn a_stack_lies_there_as_one_reference_with_all_that_it_was() {
        let mut game = Game::new();
        let mut thing = Thing::plain(of(COIN));
        thing.details.condition = Condition::new(WORN);
        let (holder, count) = (of(BOX), 40);
        game.does(add::Command {
            holder,
            thing,
            count,
        })
        .unwrap();
        let lies = game.does(drop(BOX, thing, 30, 1.0)).unwrap().unwrap();
        let (_, rows) = game.sim.world().subscribe::<LyingRow>();
        let details = thing.details;
        assert_eq!(rows.added, [(lies, LyingRow(Lying { details, count: 30 }))]);
        assert_eq!(game.counted(of(COIN)), 40);
        game.does(take(lies, ANN)).unwrap();
        assert_eq!(game.holds(of(ANN)), Some(vec![(thing, 30)]));
        assert!(game.stores().get(LYING).is_empty());
    }

    #[test]
    fn what_cannot_be_taken_or_dropped_is_refused_and_uses_no_id_up() {
        let mut game = Game::new();
        let cup = Thing::plain(of(CUP));
        let most = add::Command {
            holder: of(BOB),
            thing: cup,
            count: Contents::<FormId>::MOST,
        };
        game.does(most).unwrap();
        let none = "there is no placed reference with the id";
        let cases = [
            (
                take(of(LAID), BOB).into(),
                "00000023 has no room for 1 more",
            ),
            (take(of(0x99), ANN).into(), none),
            (take(of(CUP), ANN).into(), none),
            (take(of(ANN), BOB).into(), none),
            (take(of(BOX), ANN).into(), "00000020 cannot be carried"),
            (
                take(of(LAID), SMITH).into(),
                "there is no container and nobody",
            ),
            (drop(ANN, cup, 1, 0.0).into(), "holds 0 of that"),
            (drop(BOB, cup, 0, 0.0).into(), "0 things"),
            (drop(BOB, cup, 1, f32::NAN).into(), "is not a position"),
        ];
        for (command, told) in cases {
            let command: ItemCommand = command;
            let refusal = game.does(command.clone()).unwrap_err();
            assert!(refusal.contains(told), "{command:?}: {refusal}");
        }
        assert_eq!(game.does(drop(BOB, cup, 1, 0.0)), Ok(Some(made(0))));
        let all = u64::from(Contents::<FormId>::MOST) + 1;
        assert_eq!(game.counted(of(CUP)), all);
    }

    #[test]
    fn a_reference_that_is_taken_is_not_there_for_the_world_either() {
        let mut game = Game::new();
        game.does(take(of(LAID), ANN)).unwrap();
        let reference = of(LAID);
        let to = [0.0; 3];
        game.send_as(
            CommandSource::Lab,
            nvsim_world::WorldCommand::from(move_::Command { reference, to }),
        );
        // What the console places is one plain thing.
        let (base, space, at) = (of(CUP), room(), [0.0; 3]);
        game.send_as(
            CommandSource::Lab,
            nvsim_world::WorldCommand::from(place::Command { base, space, at }),
        );
        let answers = game.tick();
        assert!(matches!(answers[0], Answer::Refused(_)), "{answers:?}");
        game.does(take(made(0), ANN)).unwrap();
        assert_eq!(game.holds(of(ANN)), Some(vec![(Thing::plain(base), 2)]));
    }

    /// Two players want one thing in one tick. The order of the commands decides, on every machine alike.
    #[test]
    fn the_first_of_two_players_gets_it_and_the_other_is_told_why_not() {
        let mut game = Game::new();
        let (first, second) = (
            CommandSource::Peer(PeerId(1)),
            CommandSource::Peer(PeerId(2)),
        );
        game.send_as(second, ItemCommand::from(take(of(LAID), BOB)));
        game.send_as(first, ItemCommand::from(take(of(LAID), ANN)));
        let answers = game.tick();
        assert!(matches!(answers[0], Answer::Applied { .. }));
        let Answer::Refused(why) = &answers[1] else {
            panic!("{answers:?}")
        };
        let told = "there is no placed reference with the id 00000024";
        assert_eq!(why.to_string(), told);
        assert_eq!(game.holds(of(ANN)).unwrap().len(), 1);
        assert_eq!(game.holds(of(BOB)), None);
        assert_eq!(game.counted(of(CUP)), 1);
    }
}
