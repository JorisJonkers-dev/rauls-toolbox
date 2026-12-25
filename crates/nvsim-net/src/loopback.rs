// SPDX-License-Identifier: GPL-3.0-only

//! A link without a network.

use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

use crate::{Channel, Incoming, LinkId, LinkStats, Transport};

/// One side of a [`loopback`].
#[derive(Debug)]
pub struct Loopback {
    /// Nothing is sent any more when it is not there.
    out: Option<Sender<(Channel, Vec<u8>)>>,
    /// Nothing arrives any more when it is not there.
    into: Option<Receiver<(Channel, Vec<u8>)>>,
}

impl Loopback {
    /// The only link that each side has: the way to the other one.
    pub const LINK: LinkId = LinkId(0);
}

/// Two sides in one process, which can be on two threads. Everything arrives at once and in order. The link is gone
/// when one side closes it or is dropped.
#[must_use]
pub fn loopback() -> (Loopback, Loopback) {
    let (to_one, of_one) = channel();
    let (to_other, of_other) = channel();
    let side = |out, into| Loopback {
        out: Some(out),
        into: Some(into),
    };
    (side(to_other, of_one), side(to_one, of_other))
}

impl Transport for Loopback {
    fn send(&mut self, to: LinkId, channel: Channel, bytes: Vec<u8>) {
        if to == Self::LINK
            && let Some(out) = &self.out
            && out.send((channel, bytes)).is_err()
        {
            self.out = None;
        }
    }

    fn poll(&mut self) -> Vec<Incoming> {
        let mut arrived = Vec::new();
        while let Some(into) = &self.into {
            match into.try_recv() {
                Ok((channel, bytes)) => arrived.push(Incoming::Message {
                    from: Self::LINK,
                    channel,
                    bytes,
                }),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.into = None;
                    self.out = None;
                    arrived.push(Incoming::Gone(Self::LINK));
                }
            }
        }
        arrived
    }

    fn stats(&self, _: LinkId) -> LinkStats {
        LinkStats::default()
    }

    fn close(&mut self, link: LinkId) {
        if link == Self::LINK {
            self.out = None;
            self.into = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINK: LinkId = Loopback::LINK;

    fn message(channel: Channel, byte: u8) -> Incoming {
        Incoming::Message {
            from: LINK,
            channel,
            bytes: vec![byte],
        }
    }

    #[test]
    fn what_one_side_sends_arrives_on_the_other_in_order() {
        let (mut one, mut other) = loopback();
        one.send(LINK, Channel::Ordered, vec![1]);
        one.send(LINK, Channel::Bulk, vec![2]);
        one.send(LinkId(7), Channel::Ordered, vec![9]);
        other.send(LINK, Channel::Latest, vec![3]);
        assert_eq!(
            other.poll(),
            [message(Channel::Ordered, 1), message(Channel::Bulk, 2)]
        );
        assert_eq!(other.poll(), []);
        assert_eq!(one.poll(), [message(Channel::Latest, 3)]);
        assert_eq!(one.stats(LINK), LinkStats::default());
    }

    #[test]
    fn a_closed_link_is_gone_once_and_after_what_was_sent() {
        let (mut one, mut other) = loopback();
        one.send(LINK, Channel::Ordered, vec![1]);
        one.close(LINK);
        one.send(LINK, Channel::Ordered, vec![2]);
        assert_eq!(
            other.poll(),
            [message(Channel::Ordered, 1), Incoming::Gone(LINK)]
        );
        other.send(LINK, Channel::Ordered, vec![3]);
        assert_eq!((other.poll(), one.poll()), (vec![], vec![]));
    }

    #[test]
    fn a_side_that_is_dropped_is_gone() {
        let (one, mut other) = loopback();
        let thread = std::thread::spawn(move || {
            let mut one = one;
            one.send(LINK, Channel::Bulk, vec![4]);
        });
        thread.join().unwrap();
        assert_eq!(
            other.poll(),
            [message(Channel::Bulk, 4), Incoming::Gone(LINK)]
        );
    }
}
