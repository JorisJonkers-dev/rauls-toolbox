// SPDX-License-Identifier: GPL-3.0-only

//! The [`Transport`] over a real network.

use std::fmt;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Instant;

use nvsim_net::{Channel, Incoming, LinkId, LinkStats, Transport};

use crate::code::{Code, NoCode};
use crate::ended::Ended;
use crate::keys::{Fingerprint, Word};
use crate::links::{self, Links};
use crate::wire::Udp;

/// The links of one machine over UDP, encrypted with TLS 1.3.
///
/// A host opens it with [`UdpTransport::host`] and gives out a [`Code`]. A guest opens it with [`UdpTransport::join`].
/// It has no thread: packets move whenever [`Transport::poll`], [`Transport::send`] or [`Transport::close`] is called,
/// so a session that is called in every frame keeps it going. None of them waits for the network.
///
/// A message is as long as [`MESSAGE_BYTES`](nvsim_net::limits::MESSAGE_BYTES) at most, as every
/// [`Message`](nvsim_net::Message) is. The other side ends the link when one is longer.
///
/// A machine that knocks has no link and is not mentioned until it has shown that it knows the word of the code, and
/// has sent a message. When this is dropped, the other sides are told that their links are gone, as far as one packet
/// can do that.
pub struct UdpTransport {
    links: Links<Udp>,
}

/// What a host needs to make a [`Code`]. It is a secret like the code itself.
#[derive(Debug, Clone)]
pub struct Invite {
    port: u16,
    word: Word,
    fingerprint: Fingerprint,
}

impl Invite {
    /// The code for a session that others reach at these addresses. All of them have the port at which this machine
    /// listens, so a router has to pass on that very port.
    ///
    /// # Errors
    ///
    /// Returns [`NoCode`] when there is no address, when there are too many, or when one is not that of a machine.
    pub fn code(&self, addresses: &[IpAddr]) -> Result<Code, NoCode> {
        Code::new(self.port, addresses, self.word, self.fingerprint)
    }

    /// The port at which this machine listens.
    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port
    }
}

impl UdpTransport {
    /// The link of a guest to its host: the only one that it has.
    pub const HOST: LinkId = links::HOST;

    /// Opens a session for others, at this port on every network of the machine. Port 0 is any that is free.
    ///
    /// The key and the word are made here, and are gone with the session.
    ///
    /// # Errors
    ///
    /// Returns an error when the port is taken, or when the system has no socket or no random numbers.
    pub fn host(port: u16) -> io::Result<(Self, Invite)> {
        Self::on(Udp::everywhere(port)?)
    }

    /// Opens a session for others at one address of this machine.
    ///
    /// # Errors
    ///
    /// The same as for [`UdpTransport::host`], and when the machine does not have that address.
    pub fn host_at(address: SocketAddr) -> io::Result<(Self, Invite)> {
        Self::on(Udp::at(address)?)
    }

    fn on(udp: Udp) -> io::Result<(Self, Invite)> {
        let port = udp.address()?.port();
        let word = Word::random()?;
        let (links, fingerprint) = Links::host(udp, word)?;
        let invite = Invite {
            port,
            word,
            fingerprint,
        };
        Ok((Self { links }, invite))
    }

    /// Looks for the host that made this code, at all of its addresses at the same time.
    ///
    /// It returns at once. Messages can be sent to [`UdpTransport::HOST`] already, and go out when the link is there.
    /// When it cannot be made, [`Incoming::Gone`] follows, and [`UdpTransport::ended`] says why.
    ///
    /// # Errors
    ///
    /// Returns an error when the system has no socket or no random numbers.
    pub fn join(code: &Code) -> io::Result<Self> {
        // A session on this machine alone needs nothing of the network, and no firewall asks about it.
        let udp = if code.addresses.iter().all(|ip| *ip == Ipv4Addr::LOCALHOST) {
            Udp::at((Ipv4Addr::LOCALHOST, 0).into())
        } else if code.addresses.iter().all(|ip| *ip == Ipv6Addr::LOCALHOST) {
            Udp::at((Ipv6Addr::LOCALHOST, 0).into())
        } else {
            Udp::everywhere(0)
        }?;
        let links = Links::guest(udp, code, Instant::now())?;
        Ok(Self { links })
    }

    /// Why the link of a guest is gone, when it is and this side did not close it.
    #[must_use]
    pub fn ended(&self) -> Option<Ended> {
        self.links.ended()
    }

    /// Whether a link that was closed still sends what was on [`Channel::Ordered`]. A program that ends calls
    /// [`Transport::poll`] until this is false. That takes a few seconds at most.
    #[must_use]
    pub fn is_closing(&self) -> bool {
        self.links.is_closing()
    }
}

impl Transport for UdpTransport {
    fn send(&mut self, to: LinkId, channel: Channel, bytes: Vec<u8>) {
        self.links.send(Instant::now(), to, channel, bytes);
    }

    fn poll(&mut self) -> Vec<Incoming> {
        self.links.poll(Instant::now())
    }

    fn stats(&self, link: LinkId) -> LinkStats {
        self.links.stats(link)
    }

    fn close(&mut self, link: LinkId) {
        self.links.close(Instant::now(), link);
    }
}

impl Drop for UdpTransport {
    fn drop(&mut self) {
        self.links.drop_all(Instant::now());
    }
}

impl fmt::Debug for UdpTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let connections = self.links.connections();
        f.debug_struct("UdpTransport")
            .field("connections", &connections)
            .finish_non_exhaustive()
    }
}
