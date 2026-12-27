// SPDX-License-Identifier: GPL-3.0-only

//! What the plugins place in the world, which cells are near a player, and what is behind a door.

pub use nvsim_world::{WorldCommand as Command, WorldEvent as Event};

use std::sync::Arc;

use nvsim_actors::stores::players::PLAYERS;
use nvsim_actors::stores::wishes::ask;
use nvsim_actors::{Look, Used, Wish};
use nvsim_ai::forms::placed::Thing;
use nvsim_ai::turned;
use nvsim_core::{Access, Change, Refusal};
use nvsim_items::count_of;
use nvsim_world::forms::reference;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, behind, send_reference, space_of};
use nvsim_world::{Around, Attend, Body, WorldSection};

use crate::Parts;
use crate::ground::Looks;
use crate::parts::{Kept, Phase};

/// Where the players are, which `nvsim-world` does not know itself.
struct Players;

impl Around<crate::Event> for Players {
    fn access(&self, access: Access) -> Access {
        access.reads(PLAYERS).reads(POSITIONS).reads(SPACES)
    }

    fn players(&self, change: &Change<'_, crate::Event>) -> Vec<Body> {
        let (forms, spaces) = (change.forms(), change.read(SPACES));
        let positions = change.read(POSITIONS);
        let characters = change.read(PLAYERS).iter();
        let played = characters.filter(|(_, character)| character.player().is_some());
        let bodies = played.filter_map(|(id, _)| {
            let space = space_of(forms, spaces, id)?;
            let at = *positions.get(id)?;
            Some(Body { id, space, at })
        });
        bodies.collect()
    }
}

/// A player goes through a door: in this moment they are on the other side, turned as the door says, and stand there.
///
/// The lock is asked first. Who has the key passes, and so does the owner, and the door stays locked behind them:
/// nobody reads yet whether a lock of the original is open after that.
fn pass(change: &mut Change<'_, crate::Event>, used: Used) -> Result<(), Refusal> {
    let Used { body, thing, .. } = used;
    let forms = change.forms();
    let lock = forms.get::<Thing>(thing).and_then(|it| it.lock.as_deref());
    let base = reference::find(forms, body).map(|body| body.base);
    let opens = lock.is_none_or(|lock| {
        let has = |key| count_of(change, body, key).is_some_and(|count| count > 0);
        base.is_some_and(|base| lock.opens_for(base, has))
    });
    if !opens {
        let reason = format!("{thing} is locked");
        return Err(Refusal::Impossible { reason });
    }
    let way = behind(change, thing).ok_or_else(|| used.useless())?;
    send_reference(change, body, way.space, way.at)?;
    // The look of a body is with its wish. No turn of a door is up or down.
    let around = way.at.turn.map_or(0, |[_, _, z]| turned(z));
    ask(change, body, Wish::stand(Look::level(around)))
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_world::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_world::stores::register);
    parts.systems_from.push((Phase::Near, |given| {
        Some(Box::new(Attend::new(Players, given.forms)))
    }));
    parts.systems_from.push((Phase::End, |given| {
        Some(Box::new(Looks(Arc::clone(given.ground))))
    }));
    parts.used_as([*b"DOOR"], pass);
    parts.sections.push(Kept::of::<WorldSection>());
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::{Plugins, placed};

    use crate::Simulation;
    use crate::testing::setup;

    /// Several domains read a placed record, so each of them has to refuse the same ones in the same words.
    #[test]
    fn a_placed_record_that_is_wrong_is_told_once() {
        let bare = |kind: &[u8; 4], local| RecordSpec::new(kind, local);
        let named =
            |kind: &[u8; 4], local, base: u8| bare(kind, local).sub(b"NAME", &[base, 0, 0, 0]);
        let odd = |kind: &[u8; 4], local| {
            let mut record = placed(local, 7, [f32::NAN, 0.0, 0.0]);
            record.sig = *kind;
            record
        };
        let records = [
            bare(b"REFR", 0x10),
            named(b"REFR", 0x11, 0),
            named(b"REFR", 0x12, 7),
            named(b"REFR", 0x13, 7).sub(b"DATA", &[0; 5]),
            odd(b"REFR", 0x14),
            bare(b"ACHR", 0x20),
            named(b"ACHR", 0x21, 0),
            // Whoever is nowhere is no fault.
            named(b"ACHR", 0x22, 7),
            named(b"ACRE", 0x23, 7).sub(b"DATA", &[0; 5]),
            odd(b"ACRE", 0x24),
        ];
        let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
        let started = Simulation::start(setup(&plugins), |plugin| plugins.open(plugin));
        let (_, problems) = started.unwrap();
        let problems: Vec<_> = problems.iter().map(ToString::to_string).collect();
        let told = |local: u32, how: &str| {
            let named = format!(" Base.esm:{local:06X} is left out{how}: ");
            problems.iter().filter(|line| line.contains(&named)).count()
        };
        let whole = [0x10, 0x11, 0x12, 0x13, 0x14, 0x20, 0x21].map(|local| told(local, ""));
        // Who somebody is can still be read when the place is wrong.
        let in_part = [0x23, 0x24].map(|local| told(local, " in part"));
        assert_eq!((whole, in_part), ([1; 7], [1; 2]), "{problems:#?}");
        assert_eq!(problems.len(), 9, "{problems:#?}");
    }
}
