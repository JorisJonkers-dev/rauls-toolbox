// SPDX-License-Identifier: GPL-3.0-only

//! What a session tells the program that runs it.

use nvdata_resolve::FormId;
use nvsim_actors::CharacterId;
use nvsim_core::{Answer, PeerId};
use nvsim_game::Command;
use nvsim_net::{Refusal, Rules, WhyOver};

use crate::mend::Repair;

/// The player at the host.
pub const HOST: PeerId = PeerId(0);

/// Something that the program has to know. What happens in the game is in the event log of the simulation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionEvent {
    /// What became of a command of the player at this machine. Every command that was sent gets one of these.
    Answered {
        /// The number that [`Session::send`](crate::Session::send) gave.
        seq: u64,
        /// What became of it.
        outcome: Outcome,
    },
    /// The host lets this machine in under these rules, when its player agrees: [`Session::accept`](crate::Session::accept)
    /// or [`Session::leave`](crate::Session::leave).
    Offered(Rules),
    /// The host does not let this machine in, and these are the first reasons. That is the end: no
    /// [`SessionEvent::Over`] follows.
    Refused(Vec<Refusal>),
    /// A player plays from now on. The host says it of everybody, and a peer of the player at its own machine.
    Joined(PeerId),
    /// A player who has [`Joined`](SessionEvent::Joined) is not in the session any more. Only the host says it.
    Left(PeerId, WhyOver),
    /// The state of this machine differed from the host's and was put right. The program writes it into its run log. Only
    /// a peer says it.
    Repaired(Repair),
    /// The session is over for this machine.
    Over(WhyOver),
}

/// What became of a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The simulation answered it.
    Answer(Answer),
    /// The session was over before its tick.
    Lost,
}

/// Why a command was not sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotSent {
    /// This machine does not play: it is not in yet, or the session is over.
    NotPlaying,
    /// The command has more bytes than one can have.
    TooLarge,
}

impl std::fmt::Display for NotSent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotPlaying => "this machine is not playing in a session",
            Self::TooLarge => "the command is too large for a session",
        })
    }
}

impl std::error::Error for NotSent {}

/// Which commands bring the character of a player into the world and take it out again.
///
/// The host asks when a player joins and leaves, and puts the command into a batch as one of its own, so it applies in
/// the same tick on every machine. So a machine only says which character it plays, and never sends the command itself.
/// [`Bodies`](crate::Bodies) does it for a game in which everybody walks about.
pub trait Characters {
    /// Brings this character of this player into the world. The number is that of the machine of the player, which the
    /// host cannot check. Nobody else in the session has it: the host refuses such a newcomer.
    fn enter(&mut self, peer: PeerId, character: CharacterId) -> Option<Command>;

    /// Takes it out. `form` is the one that the command of [`Characters::enter`] made, when it made one.
    fn leave(&mut self, peer: PeerId, form: Option<FormId>) -> Option<Command>;
}

/// Players without a character.
impl Characters for () {
    fn enter(&mut self, _: PeerId, _: CharacterId) -> Option<Command> {
        None
    }

    fn leave(&mut self, _: PeerId, _: Option<FormId>) -> Option<Command> {
        None
    }
}
