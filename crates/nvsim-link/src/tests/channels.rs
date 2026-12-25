// SPDX-License-Identifier: GPL-3.0-only

//! What each channel promises, and how a link ends.

use std::collections::BTreeSet;
use std::time::Duration;

use nvsim_net::limits::MESSAGE_BYTES;
use nvsim_net::{Channel, Incoming, LinkId, LinkStats, Transport as _};
use quinn_proto::Dir;

use super::net::{HOST, Machine, Net, Relay, Turn, Weather};
use crate::ended::Ended;
use crate::limits::{
    ALIVE_EVERY, BULK_AT_ONCE, BULK_BYTES_AT_ONCE, CLOSING_WITHIN, HALF_ARRIVED, WAITING_BYTES,
};

const FIRST: LinkId = LinkId(1);

fn ms(time: u64) -> Duration {
    Duration::from_millis(time)
}

fn linked(net: &Net) -> (Machine, Machine) {
    let (mut host, code) = net.host();
    let guest = net.joined(&mut host, &code);
    (host, guest)
}

/// A host and a guest with a bad network between them.
fn linked_through(net: &Net, seed: u64, weather: Weather) -> (Machine, Machine, Relay) {
    let (mut host, code) = net.host();
    let (mut relay, code) = Relay::new(net, seed, weather, &code);
    let mut guest = net.guest(&code);
    guest.say(HOST, Channel::Ordered, b"hello");
    let mut heard = Vec::new();
    while heard.is_empty() {
        assert!(net.time() < Duration::from_secs(9), "there is no link");
        net.pass(ms(1), &mut [&mut host, &mut guest, &mut relay]);
        heard = host.heard(Channel::Ordered);
    }
    (host, guest, relay)
}

/// A message that says which one it is and has this length.
fn numbered(number: u32, len: usize) -> Vec<u8> {
    let mut bytes = number.to_le_bytes().to_vec();
    bytes.resize(len.max(4), 7);
    bytes
}

fn number(message: &[u8]) -> u32 {
    u32::from_le_bytes(*message.first_chunk().unwrap())
}

#[test]
fn ordered_messages_of_any_size_arrive_once_and_in_order_in_a_storm() {
    let net = Net::new();
    let (mut host, mut guest, mut relay) = linked_through(&net, 1, Weather::STORM);
    let sizes = [4, 40, 1100, 1300, 20_000];
    let mut all: Vec<_> = (0..200)
        .map(|n| numbered(n, sizes[n as usize % 5]))
        .collect();
    all.insert(7, Vec::new());
    all.push(vec![1; MESSAGE_BYTES]);
    let (mut there, mut back) = (Vec::new(), Vec::new());
    for message in &all {
        guest.say(HOST, Channel::Ordered, message);
        host.say(FIRST, Channel::Ordered, message);
        net.pass(ms(5), &mut [&mut host, &mut guest, &mut relay]);
        there.extend(host.heard(Channel::Ordered));
        back.extend(guest.heard(Channel::Ordered));
    }
    while there.len() < all.len() || back.len() < all.len() {
        assert!(net.time() < Duration::from_mins(2), "{}", there.len());
        net.pass(ms(50), &mut [&mut host, &mut guest, &mut relay]);
        there.extend(host.heard(Channel::Ordered));
        back.extend(guest.heard(Channel::Ordered));
    }
    assert!(there == all, "{} arrived", there.len());
    assert!(back == all, "{} arrived", back.len());
}

#[test]
fn bulk_messages_arrive_once_in_a_storm_and_hold_up_nobody() {
    let net = Net::new();
    let (mut host, mut guest, mut relay) = linked_through(&net, 2, Weather::STORM);
    let mut all: BTreeSet<_> = (0..100).map(|n| numbered(n, 16 * 1024)).collect();
    all.insert(Vec::new());
    all.insert(numbered(100, MESSAGE_BYTES));
    for message in &all {
        host.say(FIRST, Channel::Bulk, message);
    }
    host.say(FIRST, Channel::Ordered, b"after them");
    let mut arrived = Vec::new();
    let mut before = None;
    while arrived.len() < all.len() {
        assert!(net.time() < Duration::from_mins(2), "{}", arrived.len());
        net.pass(ms(20), &mut [&mut host, &mut guest, &mut relay]);
        for incoming in guest.poll() {
            match incoming {
                Incoming::Message {
                    channel: Channel::Bulk,
                    bytes,
                    ..
                } => {
                    arrived.push(bytes);
                }
                _ => before = Some(arrived.len()),
            }
        }
    }
    assert!(before.unwrap() < 10, "it came after {before:?}");
    assert!(!arrived.is_sorted(), "one overtakes another");
    assert_eq!(arrived.len(), all.len());
    let arrived: BTreeSet<_> = arrived.into_iter().collect();
    assert!(arrived == all, "another message arrived");
    net.pass(ms(1000), &mut [&mut host, &mut guest, &mut relay]);
    assert_eq!(host.stats(FIRST).bulk_waiting, 0);
}

#[test]
fn a_latest_message_can_be_lost_and_is_not_sent_again() {
    let net = Net::new();
    let (mut host, mut guest, mut relay) = linked_through(&net, 3, Weather::STORM);
    let mut arrived = Vec::new();
    for n in 0..300 {
        host.say(FIRST, Channel::Latest, &numbered(n, 100));
        net.pass(ms(10), &mut [&mut host, &mut guest, &mut relay]);
        arrived.extend(guest.heard(Channel::Latest).iter().map(|m| number(m)));
    }
    net.pass(ms(2000), &mut [&mut host, &mut guest, &mut relay]);
    arrived.extend(guest.heard(Channel::Latest).iter().map(|m| number(m)));
    let different: BTreeSet<_> = arrived.iter().collect();
    assert!((200..300).contains(&different.len()), "{}", different.len());
    assert!(!arrived.is_sorted(), "one overtakes another");
}

#[test]
fn of_the_latest_messages_that_cannot_go_at_once_the_newest_stay() {
    let net = Net::new();
    let (mut host, mut guest) = linked(&net);
    // Nobody answers meanwhile, so the network takes no more after some packets.
    for n in 0..1000 {
        host.say(FIRST, Channel::Latest, &numbered(n, 1000));
    }
    net.pass(ms(500), &mut [&mut host, &mut guest]);
    let arrived = guest.heard(Channel::Latest);
    assert!(arrived.len() < 50, "{}", arrived.len());
    assert_eq!(number(arrived.last().unwrap()), 999);
}

#[test]
fn a_latest_message_that_is_too_large_for_a_packet_arrives_all_the_same() {
    let net = Net::new();
    let (mut host, mut guest, mut relay) = linked_through(&net, 4, Weather::STORM);
    let sizes = [0, 1100, 1150, 1200, 1250, 5000, 20_000];
    for size in sizes.map(|size| vec![9; size]) {
        let mut arrived = Vec::new();
        for _ in 0..100 {
            // Someone who sends the newest sends it again and again.
            host.say(FIRST, Channel::Latest, &size);
            net.pass(ms(100), &mut [&mut host, &mut guest, &mut relay]);
            arrived = guest.heard(Channel::Latest);
            if arrived.contains(&size) {
                break;
            }
        }
        assert!(arrived.contains(&size), "{} bytes", size.len());
    }
}

#[test]
fn of_the_large_latest_messages_the_newest_one_waits_for_room() {
    let net = Net::new();
    let (mut host, mut guest) = linked(&net);
    for n in 0..20 {
        host.say(FIRST, Channel::Latest, &numbered(n, 5000));
    }
    net.pass(ms(1000), &mut [&mut host, &mut guest]);
    let mut arrived: Vec<_> = guest.heard(Channel::Latest);
    arrived.sort();
    let arrived: Vec<_> = arrived.iter().map(|message| number(message)).collect();
    assert_eq!(arrived, [0, 1, 2, 3, 19]);
    host.say(FIRST, Channel::Latest, &numbered(20, 5000));
    net.settle(&mut [&mut host, &mut guest]);
    assert_eq!(guest.heard(Channel::Latest).len(), 1);
}

#[test]
fn the_stats_say_how_far_the_other_side_is_and_what_waits() {
    let net = Net::new();
    let (mut host, mut guest, mut relay) = linked_through(&net, 5, Weather::delay(ms(40)));
    for _ in 0..50 {
        host.say(FIRST, Channel::Ordered, b"how far");
        net.pass(ms(20), &mut [&mut host, &mut guest, &mut relay]);
    }
    let stats = host.stats(FIRST);
    assert!((ms(75)..ms(120)).contains(&stats.round_trip), "{stats:?}");
    assert_eq!(stats.bulk_waiting, 0);

    // The library has taken all of this one, and most of it is not in the network yet.
    host.say(FIRST, Channel::Bulk, &numbered(1, MESSAGE_BYTES));
    let waits = host.stats(FIRST).bulk_waiting;
    assert!(
        (MESSAGE_BYTES / 2..MESSAGE_BYTES).contains(&waits),
        "{waits} wait"
    );

    let len = 4 * BULK_BYTES_AT_ONCE;
    for _ in 0..len / 0x4000 {
        host.say(FIRST, Channel::Bulk, &numbered(1, 0x4000));
    }
    let mut before = host.stats(FIRST).bulk_waiting;
    let all = len + MESSAGE_BYTES;
    assert!((all / 2..=all).contains(&before), "{before} wait");
    while before > 0 {
        assert!(net.time() < Duration::from_mins(1), "{before} wait");
        net.pass(ms(500), &mut [&mut host, &mut guest, &mut relay]);
        let now = host.stats(FIRST).bulk_waiting;
        assert!(now < before, "{now} wait");
        before = now;
    }
    assert_eq!(host.stats(LinkId(9)), LinkStats::default());
}

#[test]
fn a_closed_link_is_gone_after_what_was_sent_in_order() {
    let net = Net::new();
    let (mut host, mut guest, mut relay) = linked_through(&net, 6, Weather::STORM);
    let all: Vec<_> = (0..50).map(|n| numbered(n, 500)).collect();
    for message in &all {
        host.say(FIRST, Channel::Bulk, &numbered(1, 100_000));
        host.say(FIRST, Channel::Ordered, message);
    }
    guest.say(HOST, Channel::Ordered, b"on its way");
    host.close(FIRST);
    host.say(FIRST, Channel::Ordered, b"too late");
    assert!(host.links.is_closing());
    net.pass(CLOSING_WITHIN, &mut [&mut host, &mut guest, &mut relay]);
    assert_eq!(host.poll(), [], "this side hears nothing any more");
    assert!(!host.links.is_closing());
    // When the goodbye itself is lost, the guest hears of the end as soon as it shows that it is there.
    net.pass(ALIVE_EVERY * 2, &mut [&mut host, &mut guest, &mut relay]);

    let mut arrived = guest.poll();
    assert_eq!(arrived.pop(), Some(Incoming::Gone(HOST)));
    let ordered = arrived.into_iter().filter_map(|incoming| match incoming {
        Incoming::Message { channel, bytes, .. } => (channel == Channel::Ordered).then_some(bytes),
        Incoming::Gone(_) => panic!("it is gone twice"),
    });
    assert!(ordered.eq(all));
    assert_eq!(guest.links.ended(), Some(Ended::Closed));
    guest.say(HOST, Channel::Ordered, b"nobody hears it");
    guest.close(HOST);
    net.pass(ms(3000), &mut [&mut host, &mut guest, &mut relay]);
    assert_eq!((host.poll(), guest.poll()), (vec![], vec![]));
    assert_eq!((host.links.lines.len(), guest.links.lines.len()), (0, 0));
}

#[test]
fn a_closed_link_does_not_wait_for_bulk_messages() {
    let net = Net::new();
    let (mut host, mut guest) = linked(&net);
    let (small, large) = (numbered(1, 100), numbered(2, 100_000));
    for _ in 0..100 {
        host.say(FIRST, Channel::Bulk, &large);
        host.say(FIRST, Channel::Bulk, &small);
    }
    host.close(FIRST);
    net.pass(ms(1000), &mut [&mut host, &mut guest]);
    assert!(!host.links.is_closing());
    let arrived = guest.heard(Channel::Bulk);
    assert!(!arrived.contains(&large), "a large one arrived");
    assert!(arrived.len() <= BULK_AT_ONCE, "{} arrived", arrived.len());
}

#[test]
fn many_bulk_messages_leave_room_for_a_large_latest_one() {
    let net = Net::new();
    let (mut host, mut guest) = linked(&net);
    for number in 0..200 {
        host.say(FIRST, Channel::Bulk, &numbered(number, 1000));
    }
    let latest = numbered(1, 20_000);
    host.say(FIRST, Channel::Latest, &latest);
    net.pass(ms(1000), &mut [&mut host, &mut guest]);
    assert_eq!(guest.heard(Channel::Latest), [latest]);
}

#[test]
fn a_link_that_cannot_say_goodbye_ends_all_the_same() {
    let net = Net::new();
    let (mut host, mut guest) = linked(&net);
    host.say(FIRST, Channel::Ordered, b"the last thing");
    host.close(FIRST);
    net.advance(CLOSING_WITHIN.saturating_sub(ms(1)));
    host.turn();
    assert!(host.links.is_closing());
    net.advance(ms(1));
    host.turn();
    assert!(!host.links.is_closing());
    // The packets are still there when the other machine wakes up.
    net.settle(&mut [&mut guest, &mut host]);
    let arrived = guest.poll();
    assert_eq!(arrived.len(), 2, "{arrived:?}");
    assert_eq!(arrived[1], Incoming::Gone(HOST));
}

#[test]
fn a_program_that_ends_tells_the_others() {
    let net = Net::new();
    let (mut host, mut guest) = linked(&net);
    guest.links.drop_all(net.now());
    drop(guest);
    net.settle(&mut [&mut host]);
    assert_eq!(host.poll(), [Incoming::Gone(FIRST)]);
}

#[test]
fn a_link_that_is_closed_before_it_is_there_ends_at_once() {
    for has_knocked in [false, true] {
        let net = Net::new();
        let (mut host, code) = net.host();
        let mut guest = net.guest(&code);
        guest.say(HOST, Channel::Ordered, b"hello");
        if has_knocked {
            assert_eq!(host.poll(), []);
            assert_eq!(host.links.lines.len(), 1);
        }
        guest.close(HOST);
        net.pass(ms(5000), &mut [&mut host, &mut guest]);
        assert_eq!((host.poll(), guest.poll()), (vec![], vec![]));
        assert_eq!((host.links.lines.len(), guest.links.lines.len()), (0, 0));
        assert_eq!(guest.links.ended(), None);
    }
}

#[test]
fn a_guest_does_not_wait_with_more_than_the_memory_holds() {
    let net = Net::new();
    let (host, code) = net.host();
    drop(host);
    let mut guest = net.guest(&code);
    for _ in 0..WAITING_BYTES / MESSAGE_BYTES {
        guest.say(HOST, Channel::Bulk, &numbered(1, MESSAGE_BYTES));
    }
    assert_eq!(guest.poll(), []);
    guest.say(HOST, Channel::Bulk, &numbered(1, MESSAGE_BYTES));
    assert_eq!(guest.poll(), [Incoming::Gone(HOST)]);
    assert_eq!(guest.links.ended(), Some(Ended::NoAnswer));
}

#[test]
fn a_system_that_says_no_to_every_other_call_ends_no_link() {
    let net = Net::new();
    let (mut host, code) = net.host();
    host.links.wire.be_moody(1);
    let mut guest = net.guest(&code);
    guest.links.wire.be_moody(2);
    let all: Vec<_> = (0..100).map(|n| numbered(n, 3000)).collect();
    for message in &all {
        guest.say(HOST, Channel::Ordered, message);
    }
    net.pass(ms(2000), &mut [&mut host, &mut guest]);
    let heard = host.heard(Channel::Ordered);
    assert!(heard == all, "{} arrived", heard.len());
    assert_eq!(guest.poll(), []);
}

#[test]
fn an_error_of_the_system_does_not_hold_up_the_packets_after_it() {
    let net = Net::new();
    let (mut host, mut guest) = linked(&net);
    host.links.wire.be_moody(3);
    for number in 0..20 {
        guest.say(HOST, Channel::Latest, &[number]);
        assert_eq!(host.heard(Channel::Latest), [[number]]);
    }
}

/// Sends these bytes as a stream, as the program at the other end never does.
fn scribble(machine: &mut Machine, bytes: &[u8]) {
    let line = machine.links.lines.values_mut().next().unwrap();
    let stream = line.connection.streams().open(Dir::Uni).unwrap();
    line.connection.send_stream(stream).write(bytes).unwrap();
    line.connection.send_stream(stream).finish().unwrap();
}

#[test]
fn a_stream_that_no_program_sends_ends_the_link() {
    let too_long = u32::try_from(MESSAGE_BYTES + 1).unwrap().to_le_bytes();
    let too_long = [&[0], &too_long[..]].concat();
    let endless = vec![2; MESSAGE_BYTES + 2];
    let wrong = [&[][..], &[3], &[0], &too_long, &endless];
    for (number, bytes) in wrong.into_iter().enumerate() {
        let net = Net::new();
        let (mut host, mut guest) = linked(&net);
        // The first stream of the guest is its ordered channel already.
        scribble(&mut guest, bytes);
        net.pass(ms(1000), &mut [&mut host, &mut guest]);
        assert_eq!(host.poll(), [Incoming::Gone(FIRST)], "{number}");
        assert_eq!(guest.poll(), [Incoming::Gone(HOST)], "{number}");
        assert_eq!(guest.links.ended(), Some(Ended::Closed));
    }
}

#[test]
fn an_ordered_message_that_is_too_long_ends_the_link() {
    for (len, is_gone) in [(MESSAGE_BYTES, false), (MESSAGE_BYTES + 1, true)] {
        let net = Net::new();
        let (mut host, mut guest) = linked(&net);
        guest.say(HOST, Channel::Ordered, &vec![0; len]);
        net.pass(ms(1000), &mut [&mut host, &mut guest]);
        let arrived = host.poll();
        assert_eq!(arrived.len(), 1);
        assert_eq!(arrived == [Incoming::Gone(FIRST)], is_gone);
    }
}

#[test]
fn a_machine_that_begins_more_than_it_ends_loses_its_link() {
    let net = Net::new();
    let (mut host, mut guest) = linked(&net);
    let bytes = vec![2; 100_000];
    let line = guest.links.lines.values_mut().next().unwrap();
    for _ in 0..=HALF_ARRIVED / 100_000 {
        let stream = line.connection.streams().open(Dir::Uni).unwrap();
        let mut stream = line.connection.send_stream(stream);
        stream.write(&bytes).unwrap();
    }
    net.pass(ms(2000), &mut [&mut host, &mut guest]);
    assert_eq!(host.poll(), [Incoming::Gone(FIRST)]);
}

#[test]
fn a_machine_that_takes_nothing_loses_its_link_before_the_memory_is_full() {
    let net = Net::new();
    let (mut host, _guest) = linked(&net);
    let message = vec![0; MESSAGE_BYTES];
    for _ in 0..WAITING_BYTES / MESSAGE_BYTES {
        host.say(FIRST, Channel::Bulk, &message);
    }
    host.turn();
    assert!(!host.poll().contains(&Incoming::Gone(FIRST)));
    for _ in 0..8 {
        host.say(FIRST, Channel::Bulk, &message);
    }
    assert_eq!(host.poll(), [Incoming::Gone(FIRST)]);
}
