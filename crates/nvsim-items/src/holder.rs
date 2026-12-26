// SPDX-License-Identifier: GPL-3.0-only

//! Who can hold things.

use nvdata_resolve::FormId;
use nvsim_core::{Change, FormKind, Forms};
use nvsim_world::Space;
use nvsim_world::forms::reference::ReferenceForm;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{self, SPACES};

use crate::draw::draw;
use crate::forms::person;
use crate::stores::held::HELD;
use crate::stores::luck::{LUCK, luck};

/// The objects that hold things: a container, a person and a creature.
const HOLDERS: [FormKind; 3] = [
    FormKind::new(*b"CONT"),
    FormKind::new(*b"NPC_"),
    FormKind::new(*b"CREA"),
];

/// The base form of a container, a person or a creature that is in the world. Nobody else holds something.
///
/// The body of a player is a reference that was made in play, with the record of a person as its object, so a player
/// holds things like others.
pub(crate) fn holder_base<E>(change: &Change<'_, E>, id: FormId) -> Option<FormId> {
    let forms = change.forms();
    // Somebody whose record says no place holds things still.
    let is_there = || change.read(POSITIONS).get(id).is_some() || person::base(forms, id).is_some();
    base_of(forms, id).filter(|_| is_there())
}

/// The same for one who can be out of the world, as the body of a player who has left is. Nobody gives it anything there or
/// takes something from it, and it keeps what it holds. So a save asks this.
pub(crate) fn base_of(forms: Forms<'_>, id: FormId) -> Option<FormId> {
    if let Some(base) = person::base(forms, id) {
        return Some(base);
    }
    let base = forms.get::<ReferenceForm>(id)?.base;
    let kind = forms.record_kind(base)?;
    HOLDERS.contains(&kind).then_some(base)
}

/// How many things of this base form somebody holds. One into whom nobody has looked holds what the first look would give
/// him now, so it does not matter whether somebody was there before.
///
/// Nothing is written, so there is no answer when that takes random numbers, and none for whoever cannot hold things.
#[must_use]
pub fn count_of<E>(change: &Change<'_, E>, holder: FormId, item: FormId) -> Option<u32> {
    if let Some(held) = change.read(HELD).get(holder) {
        return Some(held.count_of(&item));
    }
    let base = holder_base(change, holder)?;
    let before = luck(change.read(LUCK));
    let mut after = before;
    let (contents, _) = draw(change.forms(), base, &mut after);
    (after == before).then(|| contents.count_of(&item))
}

/// The space in which a container or a person is now. Nothing for one that its plugin has in no cell.
pub(crate) fn space_of<E>(change: &Change<'_, E>, id: FormId) -> Option<Space> {
    let forms = change.forms();
    let space = spaces::space_of(forms, change.read(SPACES), id);
    // Somebody whose record says no place is not in the world, and holds things still.
    space.or_else(|| person::space(forms, id))
}

#[cfg(test)]
mod tests {
    use super::count_of;
    use crate::Thing;
    use crate::commands::{look, move_};
    use crate::stores::held::{self, HELD};
    use crate::testing::{
        ANN, BOX, CHEST, COIN, CUP, Event, Game, SMITH, bare, entry, list, of, records, room,
    };
    use nvsim_core::{Answer, Change, CommandSource, EventLog, EventSeq, Origin, SystemId, Tick};
    use nvsim_world::WorldCommand;
    use nvsim_world::commands::place;

    const HOUND: u32 = 0x40;

    #[test]
    fn a_body_that_was_made_in_play_holds_things_like_one_of_a_plugin() {
        let mut all = records();
        all.retain(|record| record.form_id != SMITH);
        all.push(bare(*b"NPC_", SMITH).sub(b"CNTO", &entry(CUP, 3)));
        all.push(bare(*b"CREA", HOUND));
        let mut game = Game::of(&[("Base.esm", &[], &all)]);
        let mut made = |base| {
            let (base, space, at) = (of(base), room(), [0.0; 3]);
            let places = WorldCommand::from(place::Command { base, space, at });
            game.send_as(CommandSource::Lab, places);
            let answer = game.tick().remove(0);
            let Answer::Applied { created, .. } = answer else {
                panic!("{answer:?}");
            };
            created.unwrap()
        };
        let bodies = [SMITH, HOUND, CHEST].map(&mut made);
        let cup = made(CUP);
        let look = |holder| look::Command { holder };
        for holder in bodies {
            game.does(look(holder)).unwrap();
        }
        assert_eq!(
            game.holds(bodies[0]),
            Some(vec![(Thing::plain(of(CUP)), 3)])
        );
        assert!(game.does(look(cup)).is_err());
        let gives = move_::Command {
            from: bodies[0],
            to: of(ANN),
            thing: Thing::plain(of(CUP)),
            count: 1,
        };
        game.does(gives).unwrap();
        assert_eq!(
            game.holds(bodies[0]),
            Some(vec![(Thing::plain(of(CUP)), 2)])
        );
    }
    #[test]
    fn a_question_gets_what_the_first_look_gives_unless_luck_decides() {
        const LIST: u32 = 0x41;
        let mut all = records();
        all.retain(|record| ![SMITH, CHEST].contains(&record.form_id));
        all.push(bare(*b"NPC_", SMITH).sub(b"CNTO", &entry(CUP, 3)));
        all.push(bare(*b"CONT", CHEST).sub(b"CNTO", &entry(LIST, 40)));
        all.push(list(LIST, 0, 2, &[(1, CUP, 1), (1, COIN, 1)]));
        let game = Game::of(&[("Base.esm", &[], &all)]);
        let mut stores = game.fresh();
        let mut events = EventLog::<Event>::new(4, EventSeq(0));
        let rule = Origin::System(SystemId("a rule"));
        let mut change = Change::new(&mut stores, &mut events, Tick(1), rule);
        // Nothing holds a thing by its base form.
        let asks = |change: &Change<'_, Event>| {
            [ANN, BOX, SMITH].map(|holder| count_of(change, of(holder), of(CUP)))
        };
        assert_eq!(asks(&change), [Some(3), None, None]);
        for holder in [ANN, BOX] {
            held::look(&mut change, of(holder)).unwrap();
        }
        let cups = change.read(HELD).get(of(BOX)).unwrap().count_of(&of(CUP));
        assert!(cups > 0);
        assert_eq!(asks(&change), [Some(3), Some(cups), None]);
    }
}
