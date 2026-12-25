// SPDX-License-Identifier: GPL-3.0-only

//! The socket.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};

use socket2::{Domain, Protocol, Socket, Type};

use crate::limits::SOCKET_BYTES;

/// What carries packets, so that a test can say what goes wrong with them. Neither call waits: both say
/// [`io::ErrorKind::WouldBlock`] instead.
pub trait Wire {
    /// Sends one packet.
    fn send(&self, to: SocketAddr, packet: &[u8]) -> io::Result<()>;

    /// Reads one packet and says how long it is and where it comes from.
    fn receive(&self, into: &mut [u8]) -> io::Result<(usize, SocketAddr)>;
}

/// A UDP socket, for IPv4, IPv6 or both.
#[derive(Debug)]
pub struct Udp {
    socket: UdpSocket,
    speaks_v6: bool,
}

impl Udp {
    /// A socket that hears the whole network on this port, over IPv4 and over IPv6 when the machine has it.
    pub fn everywhere(port: u16) -> io::Result<Self> {
        // When another program has the port for one version only, it is up to the system whether a socket for both is an
        // error. Without one nobody could join over that version, and nobody would know why.
        if port != 0 {
            for any in [Ipv4Addr::UNSPECIFIED.into(), Ipv6Addr::UNSPECIFIED.into()] {
                let alone = Self::bound(SocketAddr::new(any, port), true);
                if let Err(why) = alone
                    && why.kind() == io::ErrorKind::AddrInUse
                {
                    return Err(why);
                }
            }
        }
        match Self::at((Ipv6Addr::UNSPECIFIED, port).into()) {
            Err(why) if why.kind() != io::ErrorKind::AddrInUse => {
                Self::at((Ipv4Addr::UNSPECIFIED, port).into())
            }
            opened => opened,
        }
    }

    /// A socket at this address. Port 0 is any that is free.
    pub fn at(address: SocketAddr) -> io::Result<Self> {
        let socket = Self::bound(address, !address.ip().is_unspecified())?;
        // A system that gives less than that has slower copies, and nothing else goes wrong.
        let _ = socket.set_recv_buffer_size(SOCKET_BYTES);
        let _ = socket.set_send_buffer_size(SOCKET_BYTES);
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket: socket.into(),
            speaks_v6: address.is_ipv6(),
        })
    }

    /// A socket of the system at this address. One for IPv6 hears IPv4 too, unless it is `alone`.
    fn bound(address: SocketAddr, alone: bool) -> io::Result<Socket> {
        let socket = Socket::new(
            Domain::for_address(address),
            Type::DGRAM,
            Some(Protocol::UDP),
        )?;
        if address.is_ipv6() {
            // Windows says yes here when nobody asks, the others say no.
            socket.set_only_v6(alone)?;
        }
        socket.bind(&address.into())?;
        Ok(socket)
    }

    /// Where it hears.
    pub fn address(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }
}

impl Wire for Udp {
    fn send(&self, to: SocketAddr, packet: &[u8]) -> io::Result<()> {
        // A socket for both writes an IPv4 address as one of IPv6. The rest of the crate sees only the plain form.
        let to = match to.ip() {
            IpAddr::V4(ip) if self.speaks_v6 => (ip.to_ipv6_mapped(), to.port()).into(),
            _ => to,
        };
        self.socket.send_to(packet, to).map(drop)
    }

    fn receive(&self, into: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        let (len, from) = self.socket.recv_from(into)?;
        Ok((len, (from.ip().to_canonical(), from.port()).into()))
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn a_port_that_is_taken_for_one_version_is_an_error() {
        let v4 = Udp::at((Ipv4Addr::UNSPECIFIED, 0).into()).unwrap();
        let error = Udp::everywhere(v4.address().unwrap().port()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AddrInUse);
        if Udp::at((Ipv6Addr::LOCALHOST, 0).into()).is_err() {
            // This computer has no IPv6.
            return;
        }
        let socket = Udp::bound((Ipv6Addr::UNSPECIFIED, 0).into(), true).unwrap();
        let taken = socket.local_addr().unwrap().as_socket().unwrap();
        let error = Udp::everywhere(taken.port()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AddrInUse);
    }

    /// A frame can be slow while a copy arrives: what comes meanwhile is still there afterwards.
    #[test]
    fn a_burst_that_arrives_while_nobody_looks_is_kept() {
        let here = Udp::at((Ipv4Addr::LOCALHOST, 0).into()).unwrap();
        let there = Udp::at((Ipv4Addr::LOCALHOST, 0).into()).unwrap();
        let to = here.address().unwrap();
        // A system without this setting raised gives at least 200 KiB, and these are 40 KiB.
        for number in 0..40 {
            there.send(to, &[number; 1000]).unwrap();
        }
        let mut packet = [0; 1000];
        let since = Instant::now();
        let mut read = 0;
        while read < 40 && since.elapsed() < Duration::from_secs(1) {
            match here.receive(&mut packet) {
                Ok(_) => read += 1,
                Err(why) => assert_eq!(why.kind(), io::ErrorKind::WouldBlock),
            }
        }
        assert_eq!(read, 40);
    }

    #[test]
    fn an_address_has_its_plain_form() {
        let both = Udp::everywhere(0).unwrap();
        let other = Udp::at((Ipv4Addr::LOCALHOST, 0).into()).unwrap();
        let to = (Ipv4Addr::LOCALHOST, both.address().unwrap().port()).into();
        let mut packet = [0; 8];
        let nothing = both.receive(&mut packet).unwrap_err();
        assert_eq!(nothing.kind(), io::ErrorKind::WouldBlock);
        other.send(to, b"hello").unwrap();
        let end = Instant::now() + Duration::from_secs(20);
        let from = loop {
            assert!(Instant::now() < end, "it does not arrive");
            if let Ok((len, from)) = both.receive(&mut packet) {
                assert_eq!(&packet[..len], b"hello");
                break from;
            }
            std::thread::yield_now();
        };
        assert_eq!(from, other.address().unwrap());
        both.send(from, b"back").unwrap();
    }
}
