// SPDX-License-Identifier: GPL-3.0-only

//! A machine that asks a host whether it may join.

use std::fmt;
use std::time::Duration;

use nvbase_digest::Sha256;
use nvsim_actors::CharacterId;
use nvsim_core::ModId;
use nvsim_game::Simulation;
use nvsim_net::{
    Channel, Hello, Incoming, LinkId, Message, ModPin, PlayedGame, Refusal, Rules, Transport,
    Unreadable, WhyOver,
};

use crate::door::is_played_by;
use crate::host::send;
use crate::pace::Awake;
use crate::{Numbers, Peer, SessionEvent};

/// What a machine brings into a session of another one.
#[derive(Debug, Clone)]
pub struct JoinSetup {
    /// The character that the player plays. The program of the player makes the number once and keeps it, so in the next
    /// session of this game the player has the same character again.
    pub character: CharacterId,
    /// What is played here, with the plugins of the simulation in its order. The host needs the same.
    pub played: PlayedGame,
    /// The mods that change the game, in their order. The host needs the same.
    pub gameplay_mods: Vec<ModPin>,
    /// The mods that only show something.
    pub display_mods: Vec<ModId>,
    /// The numbers of this machine. Where the rules of the host say something else, they count.
    pub numbers: Numbers,
}

impl JoinSetup {
    /// A machine with this game and without mods, whose player plays this character.
    #[must_use]
    pub fn new(character: CharacterId, played: PlayedGame) -> Self {
        Self {
            character,
            played,
            gameplay_mods: Vec::new(),
            display_mods: Vec::new(),
            numbers: Numbers::default(),
        }
    }
}

/// A machine that is not in the session yet: it says what it has, and its player reads the rules of the host.
///
/// When the player agrees, a [`Peer`] takes its place.
pub struct Joining {
    /// It is there until a [`Peer`] takes it.
    simulation: Option<Simulation>,
    setup: JoinSetup,
    /// The digest of what is played here.
    played: Sha256,
    host: LinkId,
    awake: Awake,
    /// When the host was asked.
    asked: Option<Duration>,
    /// The rules that the player reads.
    offer: Option<Rules>,
    over: bool,
    events: Vec<SessionEvent>,
}

impl fmt::Debug for Joining {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Joining")
            .field("offer", &self.offer)
            .field("over", &self.over)
            .finish_non_exhaustive()
    }
}

impl Joining {
    pub(crate) fn new(simulation: Simulation, host: LinkId, setup: JoinSetup) -> Self {
        assert!(
            is_played_by(&setup.played, &simulation),
            "the session has other plugins than the simulation"
        );
        Self {
            simulation: Some(simulation),
            played: setup.played.digest(),
            setup,
            host,
            awake: Awake::default(),
            asked: None,
            offer: None,
            over: false,
            events: Vec::new(),
        }
    }

    /// The simulation that this machine brought. The state of the host takes the place of its own.
    pub(crate) const fn simulation(&self) -> &Simulation {
        let simulation = self.simulation.as_ref();
        simulation.expect("only the peer that takes the place of this has it")
    }

    /// The rules that wait for the answer of the player.
    #[must_use]
    pub const fn offer(&self) -> Option<&Rules> {
        self.offer.as_ref()
    }

    pub(crate) fn poll(&mut self, now: Duration, link: &mut dyn Transport) -> Vec<SessionEvent> {
        let now = self.awake.until(now, self.setup.numbers.longest_pause);
        if !self.over && self.asked.is_none() {
            self.asked = Some(now);
            self.knock(link);
        }
        for incoming in link.poll() {
            match incoming {
                _ if self.over => break,
                Incoming::Message { from, bytes, .. } if from == self.host => {
                    self.hear(&bytes, link);
                }
                Incoming::Gone(from) if from == self.host => {
                    self.end(SessionEvent::Over(WhyOver::LinkGone));
                }
                _ => {}
            }
        }
        // While the player reads, the host has nothing to say. It closes the link when that takes too long.
        let asked = self.asked.filter(|_| self.offer.is_none() && !self.over);
        if asked.is_some_and(|asked| now.saturating_sub(asked) > self.setup.numbers.drop_after) {
            self.give_up(WhyOver::Silent, link);
        }
        std::mem::take(&mut self.events)
    }

    pub(crate) fn leave(&mut self, link: &mut dyn Transport) -> Vec<SessionEvent> {
        if !self.over {
            self.give_up(WhyOver::Left, link);
        }
        std::mem::take(&mut self.events)
    }

    /// The player agrees to the rules, so a peer takes the place of this. Without an offer there is none.
    pub(crate) fn accept(&mut self, link: &mut dyn Transport) -> Option<Peer> {
        let rules = self.offer.take()?;
        let simulation = self.simulation.take()?;
        let accept = Message::Accept(self.setup.character.0);
        send(link, self.host, Channel::Ordered, &accept);
        let numbers = self.setup.numbers.clone();
        Some(Peer::new(simulation, self.host, rules, numbers))
    }

    fn knock(&self, link: &mut dyn Transport) {
        let mut hello = Hello {
            played: self.played,
            game: self.setup.played.clone(),
            gameplay_mods: self.setup.gameplay_mods.clone(),
            display_mods: self.setup.display_mods.clone(),
        };
        // Whoever has the same plugins gets in all the same. Only the host cannot say any more what differs.
        if Message::Hello(hello.clone()).to_bytes().is_err() {
            hello.game.plugins.clear();
        }
        send(link, self.host, Channel::Ordered, &Message::Hello(hello));
    }

    fn hear(&mut self, bytes: &[u8], link: &mut dyn Transport) {
        match Message::read(bytes) {
            Ok(Message::Offer(rules)) if self.offer.is_none() && self.fits(&rules) => {
                self.events.push(SessionEvent::Offered(rules.clone()));
                self.offer = Some(rules);
            }
            Ok(Message::Refuse(reasons)) => self.refused(reasons, link),
            Ok(Message::Leave(why)) => self.end(SessionEvent::Over(why)),
            // Neither side can read the other, but the version is in the same place in every version.
            Err(Unreadable::Version(refused)) => {
                self.refused(vec![Refusal::Version(refused.found)], link);
            }
            _ => self.give_up(WhyOver::Broken, link),
        }
    }

    /// A host offers only what it asked for. The limits of the numbers were checked when the message was read.
    fn fits(&self, rules: &Rules) -> bool {
        rules.played == self.played && rules.gameplay_mods == self.setup.gameplay_mods
    }

    fn refused(&mut self, reasons: Vec<Refusal>, link: &mut dyn Transport) {
        link.close(self.host);
        self.end(SessionEvent::Refused(reasons));
    }

    fn give_up(&mut self, why: WhyOver, link: &mut dyn Transport) {
        send(link, self.host, Channel::Ordered, &Message::Leave(why));
        link.close(self.host);
        self.end(SessionEvent::Over(why));
    }

    fn end(&mut self, event: SessionEvent) {
        self.over = true;
        self.offer = None;
        self.events.push(event);
    }
}
