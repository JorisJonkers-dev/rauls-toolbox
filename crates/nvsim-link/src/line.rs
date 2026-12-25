// SPDX-License-Identifier: GPL-3.0-only

//! One connection, and how the three channels travel on it.
//!
//! Every stream goes one way, and its first byte says what is on it. The ordered channel is one stream per direction, in
//! which every message has its length before it. A message of the bulk channel is a stream of its own, and so is one of
//! the latest channel that does not fit into a packet. The others of that channel are datagrams (RFC 9221), which are
//! lost with their packet.

use std::collections::{BTreeMap, VecDeque};
use std::time::Instant;

use nvsim_net::limits::MESSAGE_BYTES;
use nvsim_net::{Channel, LinkId, LinkStats};
use quinn_proto::{Connection, Dir, Event, ReadError, StreamEvent, StreamId, VarInt, WriteError};

use crate::ended::Ended;
use crate::limits::{
    BULK_AT_ONCE, BULK_BYTES_AT_ONCE, HALF_ARRIVED, LARGE_LATEST_AT_ONCE, WAITING_BYTES,
};

/// How many bytes the length before a message of the ordered channel has. It is little-endian.
const LENGTH: usize = 4;

/// What a connection said since the last look.
pub enum Said {
    /// Both sides have shown who they are.
    Connected,
    /// A message arrived.
    Message(Channel, Vec<u8>),
    /// The connection is gone, or has to end because the other side does what no honest machine does.
    Over(Ended),
}

/// How far a connection is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Nobody has shown yet who they are. This side gives up at this time.
    Knocking(Instant),
    /// Messages travel. A host hangs up at this time when no message has come.
    Open(Option<Instant>),
    /// This side has closed the link. What was sent on the ordered channel still goes out until this time.
    Closing(Instant),
    /// It is over, and only the goodbye is still sent.
    Over,
}

/// Bytes on their way into one stream.
#[derive(Debug)]
struct Outgoing {
    channel: Channel,
    /// What the library has not taken yet.
    bytes: Vec<u8>,
    /// How many bytes there were.
    len: usize,
}

/// One connection.
pub struct Line {
    pub connection: Connection,
    pub stage: Stage,
    /// The number of the link. The host gives it with the first message.
    pub link: Option<LinkId>,
    /// The stream on which this side sends the ordered channel, and what the library has not taken yet.
    ordered: Option<StreamId>,
    ordered_bytes: Vec<u8>,
    /// Messages of the bulk channel whose turn has not come.
    bulk: VecDeque<Vec<u8>>,
    /// The newest message of the latest channel that is too large for a packet, while there is no room for it.
    newest: Option<Vec<u8>>,
    /// Messages with a stream of their own that have not arrived yet.
    on_their_way: BTreeMap<StreamId, Outgoing>,
    /// What has arrived of streams that are not complete.
    arriving: BTreeMap<StreamId, Vec<u8>>,
    /// The stream on which the other side sends the ordered channel.
    hears: Option<StreamId>,
}

impl Line {
    pub fn new(connection: Connection, until: Instant) -> Self {
        Self {
            connection,
            stage: Stage::Knocking(until),
            link: None,
            ordered: None,
            ordered_bytes: Vec::new(),
            bulk: VecDeque::new(),
            newest: None,
            on_their_way: BTreeMap::new(),
            arriving: BTreeMap::new(),
            hears: None,
        }
    }

    /// Takes a message. It leaves with the next packets.
    pub fn send(&mut self, channel: Channel, bytes: Vec<u8>) {
        match channel {
            Channel::Ordered => {
                // The other side refuses what is that long.
                let len = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
                self.ordered_bytes.extend(len.to_le_bytes());
                self.ordered_bytes.extend(bytes);
            }
            Channel::Latest => {
                let fits = self.connection.datagrams().max_size();
                if fits.is_some_and(|most| bytes.len() <= most) {
                    // Whatever waits longest makes room. When even that is not enough, this one is lost.
                    let _ = self.connection.datagrams().send(bytes.into(), true);
                } else {
                    self.newest = Some(bytes);
                }
            }
            Channel::Bulk => self.bulk.push_back(bytes),
        }
        self.write();
    }

    /// Hands to the library what it takes.
    pub fn write(&mut self) {
        if self.ordered.is_none() && !self.ordered_bytes.is_empty() {
            self.ordered = self.connection.streams().open(Dir::Uni);
            if let Some(stream) = self.ordered {
                self.ordered_bytes.insert(0, name(Channel::Ordered));
                let _ = self.connection.send_stream(stream).set_priority(2);
            }
        }
        if let Some(stream) = self.ordered {
            push(&mut self.connection, stream, &mut self.ordered_bytes);
        }
        for (stream, outgoing) in &mut self.on_their_way {
            if !outgoing.bytes.is_empty() {
                push(&mut self.connection, *stream, &mut outgoing.bytes);
                if outgoing.bytes.is_empty() {
                    let _ = self.connection.send_stream(*stream).finish();
                }
            }
        }
        if self.count(Channel::Latest) < LARGE_LATEST_AT_ONCE
            && let Some(bytes) = self.newest.take()
        {
            self.newest = self.begin(Channel::Latest, bytes).err();
        }
        while let Some(next) = self.bulk.front()
            && self.count(Channel::Bulk) < BULK_AT_ONCE
            // The library counts the byte with the name too.
            && self.bulk_on_its_way() + next.len() < BULK_BYTES_AT_ONCE
            && let Some(bytes) = self.bulk.pop_front()
        {
            if let Err(bytes) = self.begin(Channel::Bulk, bytes) {
                self.bulk.push_front(bytes);
                break;
            }
        }
    }

    /// Begins a stream for this message. Gives it back when there is none.
    fn begin(&mut self, channel: Channel, message: Vec<u8>) -> Result<(), Vec<u8>> {
        let Some(stream) = self.connection.streams().open(Dir::Uni) else {
            return Err(message);
        };
        let mut bytes = Vec::with_capacity(1 + message.len());
        bytes.push(name(channel));
        bytes.extend(message);
        let len = bytes.len();
        let mut sends = self.connection.send_stream(stream);
        let _ = sends.set_priority(i32::from(channel == Channel::Latest));
        push(&mut self.connection, stream, &mut bytes);
        if bytes.is_empty() {
            let _ = self.connection.send_stream(stream).finish();
        }
        let outgoing = Outgoing {
            channel,
            bytes,
            len,
        };
        self.on_their_way.insert(stream, outgoing);
        Ok(())
    }

    fn of(&self, channel: Channel) -> impl Iterator<Item = &Outgoing> {
        let outgoing = self.on_their_way.values();
        outgoing.filter(move |outgoing| outgoing.channel == channel)
    }

    fn count(&self, channel: Channel) -> usize {
        self.of(channel).count()
    }

    /// How many bytes of the bulk channel the library has taken that have not arrived yet.
    fn bulk_on_its_way(&self) -> usize {
        self.of(Channel::Bulk).map(|outgoing| outgoing.len).sum()
    }

    pub fn stats(&self) -> LinkStats {
        let begun = self.bulk_on_its_way();
        // As many bytes as the window allows are in the network. The library keeps the others.
        let window = self.connection.stats().path.cwnd;
        let window = usize::try_from(window).unwrap_or(usize::MAX);
        let waiting: usize = self.bulk.iter().map(Vec::len).sum();
        LinkStats {
            round_trip: self.connection.rtt(),
            bulk_waiting: waiting + begun.saturating_sub(window),
        }
    }

    /// Lets go of everything but the ordered channel, on which nothing is sent any more. Returns whether everything on it
    /// has arrived.
    pub fn finish(&mut self) -> bool {
        self.bulk.clear();
        self.newest = None;
        for stream in self.on_their_way.keys() {
            let _ = self
                .connection
                .send_stream(*stream)
                .reset(VarInt::default());
        }
        self.on_their_way.clear();
        self.write();
        if !self.ordered_bytes.is_empty() {
            return false;
        }
        if let Some(stream) = self.ordered {
            // From the second time on it says that this was done already.
            let _ = self.connection.send_stream(stream).finish();
        }
        self.connection.streams().send_streams() == 0
    }

    /// Reads everything that the connection has to say.
    pub fn listen(&mut self) -> Vec<Said> {
        let mut said = Vec::new();
        while let Some(event) = self.connection.poll() {
            let went_well = match event {
                Event::Connected => {
                    said.push(Said::Connected);
                    true
                }
                Event::ConnectionLost { reason } => {
                    let was_open = !matches!(self.stage, Stage::Knocking(_));
                    said.push(Said::Over(Ended::from(&reason, was_open)));
                    true
                }
                Event::DatagramReceived => {
                    while let Some(bytes) = self.connection.datagrams().recv() {
                        said.push(Said::Message(Channel::Latest, bytes.into()));
                    }
                    true
                }
                Event::Stream(StreamEvent::Opened { .. }) => {
                    let mut went_well = true;
                    while let Some(stream) = self.connection.streams().accept(Dir::Uni) {
                        self.arriving.insert(stream, Vec::new());
                        went_well &= self.read(stream, &mut said);
                    }
                    went_well
                }
                Event::Stream(StreamEvent::Readable { id }) => self.read(id, &mut said),
                Event::Stream(StreamEvent::Finished { id }) => {
                    self.on_their_way.remove(&id);
                    true
                }
                // Nobody asks the other side to stop.
                Event::Stream(StreamEvent::Stopped { .. }) => false,
                Event::Stream(_) | Event::HandshakeDataReady | Event::DatagramsUnblocked => true,
            };
            if !went_well {
                said.push(Said::Over(Ended::Broken));
                return said;
            }
        }
        if self.waiting() > WAITING_BYTES {
            said.push(Said::Over(Ended::Broken));
        }
        said
    }

    fn waiting(&self) -> usize {
        self.ordered_bytes.len() + self.bulk.iter().map(Vec::len).sum::<usize>()
    }

    /// Reads what has arrived on a stream. Returns whether that is what an honest machine sends.
    fn read(&mut self, stream: StreamId, said: &mut Vec<Said>) -> bool {
        let Some(bytes) = self.arriving.get_mut(&stream) else {
            return true;
        };
        let ended = loop {
            let mut stream = self.connection.recv_stream(stream);
            let Ok(mut chunks) = stream.read(true) else {
                break Some(false);
            };
            match chunks.next(usize::MAX) {
                Ok(Some(chunk)) => bytes.extend_from_slice(&chunk.bytes),
                Ok(None) => break Some(true),
                Err(ReadError::Blocked) => break None,
                Err(ReadError::Reset(_)) => break Some(false),
            }
        };
        let channel = match bytes.first() {
            Some(&first) => channel(first),
            None if ended == Some(false) => Some(Channel::Bulk),
            None => return ended.is_none(),
        };
        match channel {
            Some(Channel::Ordered) => {
                if *self.hears.get_or_insert(stream) != stream || ended == Some(false) {
                    return false;
                }
                if !messages(bytes, said) {
                    return false;
                }
            }
            Some(_) if bytes.len() > 1 + MESSAGE_BYTES => return false,
            Some(channel) if ended == Some(true) => {
                let mut bytes = std::mem::take(bytes);
                bytes.remove(0);
                said.push(Said::Message(channel, bytes));
            }
            Some(_) => {}
            None => return false,
        }
        if ended.is_some() {
            self.arriving.remove(&stream);
        }
        self.arriving.values().map(Vec::len).sum::<usize>() <= HALF_ARRIVED
    }
}

/// Takes every complete message of the ordered channel out of these bytes, whose first one is the name of the channel.
/// Returns whether none is too long.
fn messages(bytes: &mut Vec<u8>, said: &mut Vec<Said>) -> bool {
    let mut read = 1;
    while let Some((len, rest)) = bytes[read..].split_first_chunk::<LENGTH>() {
        let len = usize::try_from(u32::from_le_bytes(*len)).unwrap_or(usize::MAX);
        if len > MESSAGE_BYTES {
            return false;
        }
        let Some(message) = rest.get(..len) else {
            break;
        };
        said.push(Said::Message(Channel::Ordered, message.to_vec()));
        read += LENGTH + len;
    }
    bytes.drain(1..read);
    true
}

/// Gives the library as many of these bytes as it takes.
fn push(connection: &mut Connection, stream: StreamId, bytes: &mut Vec<u8>) {
    let mut taken = 0;
    while taken < bytes.len() {
        match connection.send_stream(stream).write(&bytes[taken..]) {
            Ok(more) => taken += more,
            Err(WriteError::Blocked) => break,
            // The other side does not want it. The library says so with an event of its own.
            Err(WriteError::Stopped(_) | WriteError::ClosedStream) => taken = bytes.len(),
        }
    }
    bytes.drain(..taken);
}

/// The first byte of a stream.
const fn name(channel: Channel) -> u8 {
    match channel {
        Channel::Ordered => 0,
        Channel::Latest => 1,
        Channel::Bulk => 2,
    }
}

const fn channel(name: u8) -> Option<Channel> {
    match name {
        0 => Some(Channel::Ordered),
        1 => Some(Channel::Latest),
        2 => Some(Channel::Bulk),
        _ => None,
    }
}
