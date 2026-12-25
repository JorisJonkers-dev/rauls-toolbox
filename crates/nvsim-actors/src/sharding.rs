// SPDX-License-Identifier: GPL-3.0-only

//! How the state of this domain is cut, so that two machines find and repair what differs without a copy of the whole
//! state. The rows of the people are not cut: nobody compares what is in them.

use nvdata_resolve::FormId;
use nvsim_core::{PeerId, Place, Sharding, StoreKey};
use nvsim_save::{SaveError, SectionId, SectionReader, SectionWriter, SessionKeys};

use crate::Character;
use crate::section::values;
use crate::stores::players::PLAYERS;
use crate::stores::values::{Altered, VALUES};
use crate::stores::wishes::{Asked, WISHES};

/// Every player who is there is a shard. The characters that nobody plays are one together.
#[derive(Debug)]
pub struct Players;

impl Sharding for Players {
    type Value = Character;
    const STORE: StoreKey<Character> = PLAYERS;
    const SECTION: SectionId = SectionId::new("players");

    fn place(_: FormId, character: &Character) -> Place {
        character.player().map_or(Place::Whole, Place::Player)
    }

    fn write(
        character: &Character,
        _: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        character.write(out);
        Ok(())
    }

    fn read(input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Character, SaveError> {
        Character::read(input)
    }
}

/// What everybody wants is one shard, because a body does not say whose it is.
#[derive(Debug)]
pub struct Wishes;

impl Sharding for Wishes {
    type Value = Asked;
    const STORE: StoreKey<Asked> = WISHES;
    const SECTION: SectionId = SectionId::new("wishes");

    fn place(_: FormId, _: &Asked) -> Place {
        Place::Whole
    }

    fn write(asked: &Asked, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        asked.write(out);
        Ok(())
    }

    fn read(input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Asked, SaveError> {
        Asked::read(input)
    }
}

/// What was changed in the values of a player who is there is in the shard of that player. That of everybody else is one
/// shard.
#[derive(Debug)]
pub struct Values;

impl Sharding for Values {
    type Value = Altered;
    const STORE: StoreKey<Altered> = VALUES;
    const SECTION: SectionId = SectionId::new("values");

    fn place(_: FormId, altered: &Altered) -> Place {
        altered.player.map_or(Place::Whole, Place::Player)
    }

    fn write(
        altered: &Altered,
        _: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.bool(altered.player.is_some());
        if let Some(PeerId(player)) = altered.player {
            out.u16(player);
        }
        values::write(&altered.values, out)
    }

    fn read(input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Altered, SaveError> {
        let player = input.bool()?.then(|| input.u16()).transpose()?;
        Ok(Altered {
            player: player.map(PeerId),
            values: values::read(input)?,
        })
    }
}
