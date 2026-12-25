// SPDX-License-Identifier: GPL-3.0-only

//! A copy of the state on its way, in pieces.

use std::collections::BTreeMap;

use nvsim_core::Tick;
use nvsim_net::{Channel, Copied, LinkId, Message, Piece, Transport, limits};

use crate::host::send;

/// A copy that the host sends.
#[derive(Debug)]
pub struct Sending {
    copy: u32,
    of: Copied,
    tick: Tick,
    bytes: Vec<u8>,
    count: u32,
    next: u32,
}

impl Sending {
    /// The copy with this number, of the state at the end of `tick`. More bytes than a copy can have give none.
    pub fn new(copy: u32, of: Copied, tick: Tick, bytes: Vec<u8>) -> Option<Self> {
        let count = bytes.len().div_ceil(limits::PIECE_BYTES).max(1);
        let count = u32::try_from(count).ok();
        let count = count.filter(|count| *count <= limits::PIECES)?;
        Some(Self {
            copy,
            of,
            tick,
            bytes,
            count,
            next: 0,
        })
    }

    /// The copy is the state at the end of this tick.
    pub const fn tick(&self) -> Tick {
        self.tick
    }

    /// Sends pieces until as many bytes as `ahead` wait for the link, so that a large copy does not fill the memory of
    /// the transport. Says whether all are sent.
    pub fn go_on(&mut self, to: LinkId, link: &mut dyn Transport, ahead: usize) -> bool {
        let mut waiting = link.stats(to).bulk_waiting;
        while self.next < self.count && waiting < ahead {
            let from = self.next as usize * limits::PIECE_BYTES;
            let end = self.bytes.len().min(from + limits::PIECE_BYTES);
            let bytes = self.bytes[from..end].to_vec();
            waiting += bytes.len().max(1);
            let piece = Message::Piece(Piece {
                copy: self.copy,
                of: self.of,
                tick: self.tick,
                index: self.next,
                count: self.count,
                bytes,
            });
            send(link, to, Channel::Bulk, &piece);
            self.next += 1;
        }
        self.next == self.count
    }
}

/// A copy that arrives. It takes only the room of the pieces that are there, whatever number of them was named.
#[derive(Debug)]
pub struct Arriving {
    copy: u32,
    of: Copied,
    tick: Tick,
    count: u32,
    pieces: BTreeMap<u32, Vec<u8>>,
}

impl Arriving {
    /// Takes a piece. The first one of a newer copy ends an older one, and pieces of an older copy are passed over. A
    /// piece that does not fit to the others gives nothing.
    pub fn take(arriving: &mut Option<Self>, piece: Piece) -> Option<()> {
        let of_copy = arriving.as_ref().map(|arriving| arriving.copy);
        if of_copy.is_some_and(|copy| piece.copy < copy) {
            return Some(());
        }
        if of_copy != Some(piece.copy) {
            *arriving = None;
        }
        let here = arriving.get_or_insert_with(|| Self {
            copy: piece.copy,
            of: piece.of,
            tick: piece.tick,
            count: piece.count,
            pieces: BTreeMap::new(),
        });
        if (here.of, here.tick, here.count) != (piece.of, piece.tick, piece.count) {
            return None;
        }
        here.pieces.insert(piece.index, piece.bytes);
        Some(())
    }

    pub const fn copy(&self) -> u32 {
        self.copy
    }

    pub const fn tick(&self) -> Tick {
        self.tick
    }

    pub fn is_whole(&self) -> bool {
        self.pieces.len() == self.count as usize
    }

    /// The bytes of a copy that is whole.
    pub fn into_bytes(self) -> Vec<u8> {
        self.pieces.into_values().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvsim_net::{Incoming, Loopback, loopback};

    /// The pieces of a copy, as they arrive.
    fn pieces(copy: u32, bytes: Vec<u8>) -> Vec<Piece> {
        let (mut here, mut there) = loopback();
        let mut sending = Sending::new(copy, Copied::Whole, Tick(5), bytes).unwrap();
        while !sending.go_on(Loopback::LINK, &mut here, 1) {}
        let read = |incoming| match incoming {
            Incoming::Message { bytes, .. } => match Message::read(&bytes) {
                Ok(Message::Piece(piece)) => piece,
                other => panic!("{other:?}"),
            },
            Incoming::Gone(_) => panic!("nobody closed the link"),
        };
        there.poll().into_iter().map(read).collect()
    }

    #[test]
    fn a_copy_arrives_whatever_the_order_of_its_pieces() {
        for len in [0, 1, limits::PIECE_BYTES, 3 * limits::PIECE_BYTES + 1] {
            let bytes: Vec<u8> = (0..=u8::MAX).cycle().take(len).collect();
            let mut pieces = pieces(1, bytes.clone());
            assert_eq!(pieces.len(), len.div_ceil(limits::PIECE_BYTES).max(1));
            pieces.reverse();
            let mut arriving = None;
            for piece in pieces {
                assert!(!arriving.as_ref().is_some_and(Arriving::is_whole));
                Arriving::take(&mut arriving, piece).unwrap();
            }
            let whole = arriving.unwrap();
            assert!(whole.is_whole());
            assert_eq!(whole.tick(), Tick(5));
            assert_eq!(whole.into_bytes(), bytes);
        }
    }

    #[test]
    fn a_newer_copy_takes_the_place_of_an_older_one() {
        let old = pieces(1, vec![1; 3 * limits::PIECE_BYTES]);
        let new = pieces(2, vec![2; 2 * limits::PIECE_BYTES]);
        let mut arriving = None;
        for piece in [&old[0], &new[1], &old[1], &old[2], &new[0]] {
            Arriving::take(&mut arriving, piece.clone()).unwrap();
        }
        let whole = arriving.unwrap();
        assert_eq!(whole.copy(), 2);
        assert_eq!(whole.into_bytes(), vec![2; 2 * limits::PIECE_BYTES]);
    }

    #[test]
    fn pieces_that_do_not_fit_together_are_refused() {
        let piece = pieces(1, vec![1; 2 * limits::PIECE_BYTES]).remove(0);
        for other in [
            Piece {
                count: 3,
                ..piece.clone()
            },
            Piece {
                tick: Tick(6),
                ..piece.clone()
            },
            Piece {
                of: Copied::Shards,
                ..piece.clone()
            },
        ] {
            let mut arriving = None;
            Arriving::take(&mut arriving, piece.clone()).unwrap();
            assert_eq!(Arriving::take(&mut arriving, other), None);
        }
    }

    #[test]
    fn a_copy_that_is_too_large_is_not_sent() {
        let most = limits::PIECES as usize * limits::PIECE_BYTES;
        let new = |len| Sending::new(1, Copied::Whole, Tick(1), vec![0; len]).is_some();
        // Pages of zeros that nobody touches take no memory.
        assert_eq!([new(most), new(most + 1)], [true, false]);
    }
}
