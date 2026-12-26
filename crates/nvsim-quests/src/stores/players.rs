// SPDX-License-Identifier: GPL-3.0-only

//! Who plays.
//!
//! A quest is shared, so this domain has to know whom a reward is for. Whoever runs the session says who is here, with
//! the command `player`. It moves out of this crate when there is a domain of its own for the players.

use nvdata_resolve::FormId;
use nvsim_core::{Change, CommandSource, HashState, Origin, PeerId, Refusal, Start, StateHash};
use nvsim_core::{Store, StoreKey};

use crate::QuestEvent;
use crate::events::player;
use crate::stores::progress::impossible;

/// From where the commands of a player come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seat {
    /// The machine that runs the simulation.
    Here,
    /// A machine of a session.
    Peer(PeerId),
}

impl Seat {
    /// The number of the player. Whoever is alone has the number that the host of a session has, so nothing about them
    /// changes when a game becomes a session.
    #[must_use]
    pub const fn player(self) -> PeerId {
        match self {
            Self::Here => PeerId(0),
            Self::Peer(peer) => peer,
        }
    }

    /// The seat of whoever sent a command, when it was a player.
    const fn of(source: &CommandSource) -> Option<Self> {
        match source {
            CommandSource::Input => Some(Self::Here),
            CommandSource::Peer(peer) => Some(Self::Peer(*peer)),
            _ => None,
        }
    }
}

impl HashState for Seat {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&match self {
            Self::Here => None,
            Self::Peer(peer) => Some(peer.0),
        });
    }
}

/// The players whose character is in the world, each under the reference of the character.
pub const PLAYERS: StoreKey<Seat> = StoreKey::new("quests.players");

/// Adds the store of this file. The build calls it. Nobody is here until somebody says so.
pub fn register(start: &mut Start<'_>) {
    start.store(PLAYERS, []);
}

/// Says that a player with this character is here, or that the character is not in the world any more. A seat has one
/// character, so another one that had it is gone.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such character. Nothing is changed then.
pub fn set_player<E: From<QuestEvent>>(
    change: &mut Change<'_, E>,
    character: FormId,
    seat: Option<Seat>,
) -> Result<(), Refusal> {
    let player = seat.map(Seat::player);
    if change
        .read(PLAYERS)
        .get(character)
        .copied()
        .map(Seat::player)
        == player
    {
        return Ok(());
    }
    let mut leaves = Vec::new();
    if let Some(seat) = seat {
        if change.forms().record_kind(character).is_none() {
            return Err(impossible(format!("there is no character {character}")));
        }
        let players = change.read(PLAYERS).iter();
        let had_it =
            players.filter(|(other, taken)| taken.player() == seat.player() && *other != character);
        leaves.extend(had_it.map(|(other, _)| other));
        change.write(PLAYERS).insert(character, seat);
    } else {
        leaves.push(character);
    }
    for gone in leaves {
        change.write(PLAYERS).remove(gone);
        let (character, is_here) = (gone, false);
        change.emit(QuestEvent::from(player::Event { character, is_here }).into());
    }
    if seat.is_some() {
        let is_here = true;
        change.emit(QuestEvent::from(player::Event { character, is_here }).into());
    }
    Ok(())
}

/// Every player who is here, in the order of the ids of their characters.
#[must_use]
pub fn everyone(players: &Store<Seat>) -> Vec<FormId> {
    players.iter().map(|(character, _)| character).collect()
}

/// The character of the player whose command is being applied. Nobody when it comes from somebody else, such as the
/// console, or when a system or a script writes: that one has to say who acts.
#[must_use]
pub fn sender<E>(change: &Change<'_, E>) -> Option<FormId> {
    let Origin::Command { source, .. } = change.origin() else {
        return None;
    };
    let player = Seat::of(source)?.player();
    let mut players = change.read(PLAYERS).iter();
    let sent = players.find(|(_, taken)| taken.player() == player);
    sent.map(|(character, _)| character)
}

/// The same player, when he is still here. One who has left counts as nobody (P17 in `docs/design/README.md`).
pub(crate) fn if_here<E>(change: &Change<'_, E>, player: Option<FormId>) -> Option<FormId> {
    player.filter(|player| change.read(PLAYERS).get(*player).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{ANN, BOB, Game, of};
    use nvsim_core::{EventLog, EventSeq, Tick};

    #[test]
    fn the_player_who_is_alone_is_the_one_at_the_host_of_a_session() {
        let mut stores = Game::of(&[]).first_stores();
        let mut events = EventLog::<QuestEvent>::new(4, EventSeq(0));
        let host = || CommandSource::Peer(PeerId(0));
        let mut plays = |character, seat| {
            let origin = |source| Origin::Command { source, seq: 1 };
            let mut change = Change::new(&mut stores, &mut events, Tick(1), origin(host()));
            set_player(&mut change, of(character), Some(seat)).unwrap();
            assert_eq!(everyone(change.read(PLAYERS)), [of(character)]);
            let said = change.events().end();
            let guest = CommandSource::Peer(PeerId(1));
            let senders = [CommandSource::Input, host(), guest, CommandSource::Lab];
            let senders = senders.map(|source| {
                let change = Change::new(&mut stores, &mut events, Tick(1), origin(source));
                sender(&change)
            });
            (senders, said)
        };
        let is = |character| [Some(of(character)), Some(of(character)), None, None];
        assert_eq!(plays(ANN, Seat::Here).0, is(ANN));
        // They have the same seat, and nobody plays two characters.
        let (senders, said) = plays(BOB, Seat::Peer(PeerId(0)));
        assert_eq!(senders, is(BOB));
        // Another name for the same seat is no news.
        assert_eq!(plays(BOB, Seat::Here), (is(BOB), said));
    }
}
