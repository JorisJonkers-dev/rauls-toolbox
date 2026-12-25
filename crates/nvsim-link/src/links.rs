// SPDX-License-Identifier: GPL-3.0-only

//! All connections of one machine, and the packets that belong to them.
//!
//! The library behind it (`quinn-proto`) is a state machine: it gets packets and the time, and gives packets and events
//! back. This file moves them whenever the program asks. There is no thread, and nothing here waits.

use std::collections::BTreeMap;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use nvsim_net::{Channel, Incoming, LinkId, LinkStats};
use quinn_proto::crypto::rustls::{QuicClientConfig, QuicServerConfig};
use quinn_proto::{
    ClientConfig, ConnectionHandle, DatagramEvent, Endpoint, EndpointConfig, IdleTimeout,
    ServerConfig, TransportConfig, VarInt,
};

use crate::code::Code;
use crate::ended::Ended;
use crate::keys::{self, Fingerprint, Word};
use crate::limits::{
    ALIVE_EVERY, CLOSING_WITHIN, FIRST_MESSAGE_WITHIN, KNOCKING, KNOCKING_WITHIN, LATEST_ARRIVED,
    LATEST_WAITING, LINES, PACKET_BYTES, PACKETS_PER_POLL, RECEIVE_WINDOW, SEND_WINDOW,
    SILENT_AFTER, STREAM_WINDOW, STREAMS, WAITING_BYTES,
};
use crate::line::{Line, Said, Stage};
use crate::wire::Wire;

/// The link of a guest to its host.
pub const HOST: LinkId = LinkId(0);

/// All connections of one machine.
pub struct Links<W> {
    pub wire: W,
    endpoint: Endpoint,
    pub lines: BTreeMap<usize, Line>,
    side: Side,
    /// A packet that the system did not take. It goes before all others.
    stuck: Option<(SocketAddr, Vec<u8>)>,
    /// Room for one packet that comes in.
    packet: Vec<u8>,
}

enum Side {
    Host {
        word: Word,
        /// How many links have a number.
        links: u32,
    },
    Guest(Guest),
}

/// What a guest knows about its one link. It knocks at all addresses of the code at the same time, and the first
/// connection becomes the link.
#[derive(Default)]
struct Guest {
    /// What was sent before the link was there.
    waiting: Vec<(Channel, Vec<u8>)>,
    is_linked: bool,
    is_over: bool,
    why: Option<Ended>,
}

impl<W: Wire> Links<W> {
    /// The side that others join, and the fingerprint of its key.
    pub fn host(wire: W, word: Word) -> io::Result<(Self, Fingerprint)> {
        let (crypto, fingerprint) = keys::host(word)?;
        Ok((Self::host_with(crypto, wire, word), fingerprint))
    }

    /// `crypto` says how the handshake goes. A test does it wrong.
    pub fn host_with(crypto: QuicServerConfig, wire: W, word: Word) -> Self {
        let mut config = ServerConfig::with_crypto(Arc::new(crypto));
        config.transport_config(Arc::new(transport()));
        // This side decides at once about everybody who knocks.
        config.max_incoming(1);
        let side = Side::Host { word, links: 0 };
        Self::new(wire, Some(config), side)
    }

    /// The side that joins.
    pub fn guest(wire: W, code: &Code, now: Instant) -> io::Result<Self> {
        Self::guest_with(keys::guest(code.word, code.fingerprint), wire, code, now)
    }

    /// `crypto` says how the handshake goes. A test does it wrong.
    pub fn guest_with(
        crypto: QuicClientConfig,
        wire: W,
        code: &Code,
        now: Instant,
    ) -> io::Result<Self> {
        let mut links = Self::new(wire, None, Side::Guest(Guest::default()));
        let mut config = ClientConfig::new(Arc::new(crypto));
        config.transport_config(Arc::new(transport()));
        for &address in &code.addresses {
            let knock = code.word.knock()?;
            config.initial_dst_cid_provider(Arc::new(move || knock));
            let address = (address, code.port).into();
            // The name is for certificates, and there are none.
            let connected = links
                .endpoint
                .connect(now, config.clone(), address, "host.invalid");
            // It fails for an address that no machine can have.
            if let Ok((handle, connection)) = connected {
                let line = Line::new(connection, now + KNOCKING_WITHIN);
                links.lines.insert(handle.0, line);
            }
        }
        links.transmit(now);
        Ok(links)
    }

    fn new(wire: W, host: Option<ServerConfig>, side: Side) -> Self {
        let endpoint = Arc::new(EndpointConfig::default());
        Self {
            wire,
            endpoint: Endpoint::new(endpoint, host.map(Arc::new), true, None),
            lines: BTreeMap::new(),
            side,
            stuck: None,
            packet: vec![0; PACKET_BYTES],
        }
    }

    /// How many connections there are, those included that the program does not hear of.
    pub fn connections(&self) -> usize {
        self.lines.len()
    }

    /// Why the link of a guest is gone.
    pub fn ended(&self) -> Option<Ended> {
        match &self.side {
            Side::Guest(guest) => guest.why.filter(|_| guest.is_over),
            Side::Host { .. } => None,
        }
    }

    /// Whether a link that this side closed still sends what was on the ordered channel.
    pub fn is_closing(&self) -> bool {
        let mut lines = self.lines.values();
        lines.any(|line| matches!(line.stage, Stage::Closing { .. }))
    }

    fn open(&mut self, id: LinkId) -> Option<(usize, &mut Line)> {
        let mut lines = self.lines.iter_mut();
        let line =
            lines.find(|(_, line)| line.link == Some(id) && matches!(line.stage, Stage::Open(_)));
        line.map(|(&handle, line)| (handle, line))
    }

    pub fn send(&mut self, now: Instant, to: LinkId, channel: Channel, bytes: Vec<u8>) {
        if let Some((handle, line)) = self.open(to) {
            line.send(channel, bytes);
            self.transmit_on(now, handle);
        } else if let Side::Guest(guest) = &mut self.side
            && to == HOST
            && !guest.is_linked
            && !guest.is_over
        {
            guest.waiting.push((channel, bytes));
        }
    }

    pub fn stats(&self, id: LinkId) -> LinkStats {
        let line = self.lines.values().find(|line| line.link == Some(id));
        line.map_or_default(Line::stats)
    }

    pub fn close(&mut self, now: Instant, id: LinkId) {
        if let Some((handle, line)) = self.open(id) {
            line.stage = Stage::Closing(now + CLOSING_WITHIN);
            if line.finish() {
                hang_up(line, now);
            }
            self.transmit_on(now, handle);
        }
        if let Side::Guest(guest) = &mut self.side
            && id == HOST
            && !guest.is_over
        {
            guest.is_over = true;
            guest.why = None;
            guest.waiting.clear();
        }
    }

    /// Ends every link at once. What is still on its way is lost.
    pub fn drop_all(&mut self, now: Instant) {
        for line in self.lines.values_mut() {
            hang_up(line, now);
        }
        self.transmit(now);
    }

    pub fn poll(&mut self, now: Instant) -> Vec<Incoming> {
        let mut arrived = Vec::new();
        for _ in 0..PACKETS_PER_POLL {
            match self.wire.receive(&mut self.packet) {
                Ok((len, from)) => self.take(now, from, len, &mut arrived),
                Err(why) if why.kind() == io::ErrorKind::WouldBlock => break,
                // Windows says here that a packet which was sent before found nobody, and every system has reasons of
                // its own. None is about the packets that come next.
                Err(_) => {}
            }
        }
        self.look_after_lines(now, &mut arrived);
        self.transmit(now);
        arrived
    }

    /// Hands a packet to the connection to which it belongs.
    fn take(&mut self, now: Instant, from: SocketAddr, len: usize, arrived: &mut Vec<Incoming>) {
        let packet = &self.packet[..len];
        // The first bit says whether the sender has a connection already, in every version of QUIC (RFC 8999).
        let has_a_connection = packet.first().is_some_and(|first| first & 0x80 == 0);
        let mut answer = Vec::new();
        let event = self
            .endpoint
            .handle(now, from, None, None, packet.into(), &mut answer);
        let handle = match event {
            Some(DatagramEvent::ConnectionEvent(handle, event)) => {
                if let Some(line) = self.lines.get_mut(&handle.0) {
                    line.connection.handle_event(event);
                }
                handle.0
            }
            Some(DatagramEvent::NewConnection(incoming)) => {
                let Side::Host { word, .. } = &self.side else {
                    return self.endpoint.ignore(incoming);
                };
                let is_knocking = |line: &&Line| matches!(line.stage, Stage::Knocking(_));
                if !word.is_knock(incoming.orig_dst_cid())
                    || self.lines.len() >= LINES
                    || self.lines.values().filter(is_knocking).count() >= KNOCKING
                {
                    return self.endpoint.ignore(incoming);
                }
                let Ok((handle, connection)) =
                    self.endpoint.accept(incoming, now, &mut answer, None)
                else {
                    return;
                };
                let line = Line::new(connection, now + KNOCKING_WITHIN);
                self.lines.insert(handle.0, line);
                handle.0
            }
            // Only a machine that had a connection is told that it is gone. A stranger gets no answer at all.
            Some(DatagramEvent::Response(transmit)) if has_a_connection => {
                answer.truncate(transmit.size);
                self.put(transmit.destination, answer);
                return;
            }
            Some(DatagramEvent::Response(_)) | None => return,
        };
        self.listen(handle, now, arrived);
    }

    /// Does what is due on every connection, and forgets those that are over.
    fn look_after_lines(&mut self, now: Instant, arrived: &mut Vec<Incoming>) {
        let handles: Vec<usize> = self.lines.keys().copied().collect();
        for &handle in &handles {
            if let Some(line) = self.lines.get_mut(&handle) {
                let due = line.connection.poll_timeout();
                if due.is_some_and(|due| due <= now) {
                    line.connection.handle_timeout(now);
                }
                self.listen(handle, now, arrived);
            }
        }
        self.look_after_guest(now, arrived);
        for handle in handles {
            let Some(line) = self.lines.get_mut(&handle) else {
                continue;
            };
            match line.stage {
                Stage::Knocking(until) | Stage::Open(Some(until)) if until <= now => {
                    hang_up(line, now);
                }
                Stage::Closing(until) => {
                    if line.finish() || until <= now {
                        hang_up(line, now);
                    }
                }
                Stage::Open(_) => line.write(),
                Stage::Knocking(_) | Stage::Over => {}
            }
            while let Some(event) = line.connection.poll_endpoint_events() {
                let is_last = event.is_drained();
                let handle = ConnectionHandle(handle);
                if let Some(event) = self.endpoint.handle_event(handle, event) {
                    line.connection.handle_event(event);
                }
                if is_last {
                    self.lines.remove(&handle.0);
                    break;
                }
            }
        }
    }

    /// A guest has one link. The connections to other addresses end when it is there, and when it is over.
    fn look_after_guest(&mut self, now: Instant, arrived: &mut Vec<Incoming>) {
        let Side::Guest(guest) = &mut self.side else {
            return;
        };
        let is_knocking = |line: &Line| matches!(line.stage, Stage::Knocking(until) if until > now);
        let waiting: usize = guest.waiting.iter().map(|(_, bytes)| bytes.len()).sum();
        if guest.is_linked || guest.is_over {
            let others = self.lines.values_mut().filter(|line| line.link.is_none());
            others.for_each(|line| hang_up(line, now));
        } else if waiting > WAITING_BYTES || !self.lines.values().any(is_knocking) {
            guest.is_over = true;
            guest.waiting.clear();
            guest.why = guest.why.max(Some(Ended::NoAnswer));
            arrived.push(Incoming::Gone(HOST));
        }
    }

    /// Hears what one connection says, and passes on what concerns the program.
    fn listen(&mut self, handle: usize, now: Instant, arrived: &mut Vec<Incoming>) {
        let Some(line) = self.lines.get_mut(&handle) else {
            return;
        };
        for said in line.listen() {
            match (said, &mut self.side) {
                (Said::Connected, Side::Host { .. }) => {
                    line.stage = Stage::Open(Some(now + FIRST_MESSAGE_WITHIN));
                }
                (Said::Connected, Side::Guest(guest)) => {
                    line.stage = Stage::Open(None);
                    if !guest.is_linked && !guest.is_over {
                        guest.is_linked = true;
                        line.link = Some(HOST);
                        for (channel, bytes) in guest.waiting.drain(..) {
                            line.send(channel, bytes);
                        }
                    }
                }
                (Said::Message(channel, bytes), side) => {
                    if !matches!(line.stage, Stage::Open(_)) {
                        continue;
                    }
                    let from = match (line.link, side) {
                        (Some(id), _) => id,
                        (None, Side::Host { links, .. }) => {
                            *links += 1;
                            LinkId(*links)
                        }
                        (None, Side::Guest(_)) => continue,
                    };
                    line.link = Some(from);
                    line.stage = Stage::Open(None);
                    arrived.push(Incoming::Message {
                        from,
                        channel,
                        bytes,
                    });
                }
                (Said::Over(why), side) => {
                    let was_open = matches!(line.stage, Stage::Open(_));
                    hang_up(line, now);
                    if let Side::Guest(guest) = side
                        && !guest.is_over
                    {
                        if line.link.is_some() {
                            guest.is_over = true;
                            guest.why = Some(why);
                        } else if !guest.is_linked {
                            guest.why = guest.why.max(Some(why));
                        }
                    }
                    if was_open && let Some(id) = line.link {
                        arrived.push(Incoming::Gone(id));
                    }
                }
            }
        }
    }

    /// Sends what the connections have to send, until the system takes no more.
    fn transmit(&mut self, now: Instant) {
        let handles: Vec<usize> = self.lines.keys().copied().collect();
        for handle in handles {
            self.transmit_on(now, handle);
        }
    }

    fn transmit_on(&mut self, now: Instant, handle: usize) {
        if let Some((to, packet)) = self.stuck.take() {
            self.put(to, packet);
        }
        while self.stuck.is_none()
            && let Some(line) = self.lines.get_mut(&handle)
        {
            let mut packet = Vec::with_capacity(PACKET_BYTES);
            let Some(transmit) = line.connection.poll_transmit(now, 1, &mut packet) else {
                break;
            };
            packet.truncate(transmit.size);
            self.put(transmit.destination, packet);
        }
    }

    /// Gives a packet to the system, or keeps it when that is busy.
    fn put(&mut self, to: SocketAddr, packet: Vec<u8>) {
        match self.wire.send(to, &packet) {
            Err(why) if why.kind() == io::ErrorKind::WouldBlock => self.stuck = Some((to, packet)),
            // Nobody can be reached there right now. The packet counts as lost, and the library sends again what was
            // in it.
            Ok(()) | Err(_) => {}
        }
    }
}

/// Says goodbye. What is still on its way is lost.
fn hang_up(line: &mut Line, now: Instant) {
    let nothing = VarInt::default();
    line.connection.close(now, nothing, Vec::new().into());
    line.stage = Stage::Over;
}

/// How the library behaves on every connection.
fn transport() -> TransportConfig {
    let mut transport = TransportConfig::default();
    let silent = IdleTimeout::try_from(SILENT_AFTER).expect("half a minute is short enough");
    transport
        .max_idle_timeout(Some(silent))
        .keep_alive_interval(Some(ALIVE_EVERY))
        .max_concurrent_bidi_streams(0_u32.into())
        .max_concurrent_uni_streams(STREAMS.into())
        .stream_receive_window(STREAM_WINDOW.into())
        .receive_window(RECEIVE_WINDOW.into())
        .send_window(SEND_WINDOW)
        .datagram_send_buffer_size(LATEST_WAITING)
        .datagram_receive_buffer_size(Some(LATEST_ARRIVED))
        // Longer packets are found by trying, which needs a socket that forbids the system to cut them. The standard
        // library has no such socket, and 1200 bytes pass everywhere.
        .mtu_discovery_config(None)
        .enable_segmentation_offload(false);
    transport
}
