// SPDX-License-Identifier: GPL-3.0-only

//! Who plays, and what a save says about that and about the game at this moment.

use std::collections::BTreeMap;
use std::time::Duration;

use nvengine_loop::RunningGame;
use nvengine_ui::Game;
use nvsim_actors::stores::players::PLAYERS;
use nvsim_actors::{CharacterId, FIRST};
use nvsim_save::{SaveCard, SaveKind, SavedCharacter, SavedClock};

use super::{place, when};
use crate::Names;

/// Who plays the game that runs. The simulation knows only the numbers, because a name changes nothing in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Played {
    pub id: CharacterId,
    pub name: String,
    /// How long this character was played.
    pub time: Duration,
    /// The names of the others that are in the save, by their numbers.
    others: BTreeMap<u64, String>,
}

impl Played {
    /// Somebody who played alone until now.
    pub const fn new(id: CharacterId, name: String, time: Duration) -> Self {
        Self {
            id,
            name,
            time,
            others: BTreeMap::new(),
        }
    }

    /// Whoever this save belongs to.
    pub fn of(card: &SaveCard) -> Option<Self> {
        let (owner, others) = card.characters.split_first()?;
        let others = others.iter().map(|other| (other.id, other.name.clone()));
        let time = Duration::from_secs(card.played);
        let id = CharacterId(owner.id);
        Some(Self {
            others: others.collect(),
            ..Self::new(id, owner.name.clone(), time)
        })
    }
}

/// What a save of this moment says. It belongs to whoever runs the game, and it names every character that was in it.
///
/// Nothing in the simulation has a level yet, so no save says one.
pub fn of(
    game: &RunningGame,
    names: &Names,
    played_in: Game,
    played: &Played,
    (kind, saved): (SaveKind, u64),
) -> SaveCard {
    let stores = game.world().stores();
    let someone = |id: u64, name: &str| SavedCharacter {
        id,
        name: name.to_owned(),
        level: None,
    };
    let everybody = stores.get(PLAYERS).iter().map(|(_, character)| character);
    // The one of this machine gets its number with the next tick when the save had none.
    let others = everybody.filter(|one| one.player() != Some(FIRST) && one.id != played.id);
    let others = others.map(|one| {
        let name = played.others.get(&one.id.0);
        someone(one.id.0, name.map_or("", |name| name))
    });
    let when = when(stores);
    SaveCard {
        characters: std::iter::once(someone(played.id.0, &played.name))
            .chain(others)
            .collect(),
        kind,
        title: String::new(),
        saved,
        played: played.time.as_secs(),
        game: played_in.own().word.to_owned(),
        place: place(stores, names).unwrap_or_default().to_owned(),
        clock: Some(SavedClock {
            year: when.year,
            month: when.month,
            day: when.day,
            hour: when.hour,
            minute: when.minute,
        }),
    }
}
