// SPDX-License-Identifier: GPL-3.0-only

//! Who can hold things.

use nvdata_resolve::FormId;
use nvsim_core::{Change, FormKind, Forms, Store};
use nvsim_world::forms::reference::ReferenceForm;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::{Position, Space};

use crate::forms::person;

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
    base_in(change.forms(), change.read(POSITIONS), id)
}

/// The same from outside a tick.
pub(crate) fn base_in(forms: Forms<'_>, positions: &Store<Position>, id: FormId) -> Option<FormId> {
    if let Some(base) = person::base(forms, id) {
        return Some(base);
    }
    let base = forms.get::<ReferenceForm>(id)?.base;
    let is_there = positions.get(id).is_some();
    let holds = || {
        forms
            .record_kind(base)
            .is_some_and(|kind| HOLDERS.contains(&kind))
    };
    (is_there && holds()).then_some(base)
}

/// The space in which a container or a person is. Nothing for one that its plugin has in no cell.
pub(crate) fn space_of(forms: Forms<'_>, id: FormId) -> Option<Space> {
    let reference = |id| forms.get::<ReferenceForm>(id)?.space;
    person::space(forms, id).or_else(|| reference(id))
}

#[cfg(test)]
mod tests {
    use crate::Thing;
    use crate::commands::{look, move_};
    use crate::testing::{ANN, CHEST, CUP, Game, SMITH, bare, entry, of, records, room};
    use nvsim_core::{Answer, CommandSource};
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
}
