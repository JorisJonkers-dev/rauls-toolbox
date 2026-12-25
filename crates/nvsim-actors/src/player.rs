// SPDX-License-Identifier: GPL-3.0-only

//! Who plays.

use nvsim_core::{CommandSource, PeerId};

/// The number of the player who is alone in a game. In a session the player at the host has it, so nothing about them
/// changes when a game becomes a session. It is the number that `nvsim-coop` gives the host.
pub const FIRST: PeerId = PeerId(0);

/// The player who sends commands from this source. A code mod, the console and the tools are no player.
///
/// Every machine of a session gives the same answer: the host gives all commands the numbers of their players, its own
/// too, before any machine sees them.
///
/// The number says who plays now and not who somebody is, because a player has a new one in the next session.
#[must_use]
pub const fn player_of(source: &CommandSource) -> Option<PeerId> {
    match source {
        CommandSource::Input => Some(FIRST),
        CommandSource::Peer(peer) => Some(*peer),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_player_plays_and_one_who_is_alone_has_the_number_of_a_host() {
        let peer = PeerId(3);
        assert_eq!(player_of(&CommandSource::Peer(peer)), Some(peer));
        assert_eq!(player_of(&CommandSource::Input), Some(FIRST));
        assert_eq!(player_of(&CommandSource::Peer(FIRST)), Some(FIRST));
        let a_mod = || "a-mod".parse().unwrap();
        for source in [
            CommandSource::CodeMod(a_mod()),
            CommandSource::DllHost(a_mod()),
            CommandSource::Console,
            CommandSource::Lab,
            CommandSource::Editor,
        ] {
            assert_eq!(player_of(&source), None, "{source:?}");
        }
    }
}
