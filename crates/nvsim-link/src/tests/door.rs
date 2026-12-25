// SPDX-License-Identifier: GPL-3.0-only

//! Who gets a link, and what the others cost.

use std::cell::Cell;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use nvdata_testkit::rng::Rng;
use nvsim_net::{Channel, Incoming, LinkId, Transport as _};
use quinn_proto::rustls::sign::CertifiedKey;

use super::net::{HOME, HOST, Machine, Net, Relay, Turn, Weather};
use crate::code::Code;
use crate::ended::Ended;
use crate::keys::{self, Word};
use crate::limits::{
    ALIVE_EVERY, FIRST_MESSAGE_WITHIN, KNOCKING, KNOCKING_WITHIN, LINES, PACKETS_PER_POLL,
    SILENT_AFTER,
};
use crate::links::Links;
use crate::wire::Wire;

const FIRST: LinkId = LinkId(1);
const SECOND: Duration = Duration::from_secs(1);
const A_WHILE: Duration = Duration::from_millis(50);

/// The two machines can still talk.
fn still_talk(net: &Net, host: &mut Machine, guest: &mut Machine) {
    guest.say(HOST, Channel::Ordered, b"still here");
    host.say(FIRST, Channel::Ordered, b"me too");
    net.settle(&mut [host, guest]);
    assert_eq!(host.heard(Channel::Ordered), [b"still here"]);
    assert_eq!(guest.heard(Channel::Ordered), [b"me too"]);
}

#[test]
fn who_has_another_word_gets_no_answer() {
    let net = Net::new();
    let (mut host, code) = net.host();
    let word = Word::random().unwrap();
    let mut guest = net.guest(&Code { word, ..code });
    guest.say(HOST, Channel::Ordered, b"let me in");
    net.settle(&mut [&mut host, &mut guest]);
    assert_eq!((host.poll(), host.links.lines.len()), (vec![], 0));
    net.pass_by(
        KNOCKING_WITHIN.saturating_sub(A_WHILE),
        A_WHILE,
        &mut [&mut host, &mut guest],
    );
    assert_eq!(guest.poll(), []);
    net.pass_by(A_WHILE, A_WHILE, &mut [&mut host, &mut guest]);
    assert_eq!((host.poll(), host.links.lines.len()), (vec![], 0));
    assert_eq!(guest.poll(), [Incoming::Gone(HOST)]);
    assert_eq!(guest.links.ended(), Some(Ended::NoAnswer));
}

#[test]
fn who_only_copied_a_knock_gets_no_link() {
    let net = Net::new();
    let (mut host, code) = net.host();
    // They knock as a guest does and find the host. The first shows a key of its own, the second the right one, which it
    // does not have.
    let theirs = keys::key(&[7; 32]);
    let copied = copied(&code.word.key_of_guests(), &theirs);
    for key in [theirs, copied] {
        let crypto = keys::guest_with(key, code.word, code.fingerprint);
        let links = Links::guest_with(crypto, net.wire(), &code, net.now()).unwrap();
        let mut stranger = net.machine(links);
        stranger.say(HOST, Channel::Ordered, b"let me in");
        net.pass(SECOND, &mut [&mut host, &mut stranger]);
        assert_eq!((host.poll(), host.links.lines.len()), (vec![], 0));
        assert_eq!(stranger.poll(), [Incoming::Gone(HOST)]);
        assert_eq!(stranger.links.ended(), Some(Ended::Closed));
    }
}

#[test]
fn a_guest_refuses_a_machine_with_another_key() {
    let net = Net::new();
    let (_, code) = net.host();
    // The other machine knows the word, as somebody does who was in the session.
    let wire = net.wire();
    let port = wire.address.port();
    let (links, _) = Links::host(wire, code.word).unwrap();
    let mut other = net.machine(links);
    let mut guest = net.guest(&Code { port, ..code });
    guest.say(HOST, Channel::Ordered, b"a secret");
    net.pass(SECOND, &mut [&mut other, &mut guest]);
    assert_eq!((other.poll(), other.links.lines.len()), (vec![], 0));
    assert_eq!(guest.poll(), [Incoming::Gone(HOST)]);
    assert_eq!(guest.links.ended(), Some(Ended::OtherMachine));
}

/// The public key of one pair with the private key of another, as somebody has it who has only seen the first one.
fn copied(seen: &CertifiedKey, own: &CertifiedKey) -> Arc<CertifiedKey> {
    Arc::new(CertifiedKey::new(seen.cert.clone(), Arc::clone(&own.key)))
}

#[test]
fn who_shows_a_key_has_to_have_it() {
    let net = Net::new();
    let word = Word::random().unwrap();
    let right = |key| keys::host_with(key, word);
    let (_, fingerprint) = right(keys::key(&[1; 32]));
    for is_copied in [false, true] {
        let mut key = keys::key(&[1; 32]);
        if is_copied {
            key = copied(&key, &keys::key(&[9; 32]));
        }
        let wire = net.wire();
        let port = wire.address.port();
        let mut host = net.machine(Links::host_with(right(key).0, wire, word));
        let mut guest = net.guest(&Code::new(port, &[HOME], word, fingerprint).unwrap());
        guest.say(HOST, Channel::Ordered, b"a secret");
        net.pass(SECOND, &mut [&mut host, &mut guest]);
        assert_eq!(host.heard(Channel::Ordered).is_empty(), is_copied);
        let ended = is_copied.then_some(Ended::OtherMachine);
        assert_eq!(guest.links.ended(), ended);
    }
}

#[test]
fn a_fingerprint_says_nothing_to_who_does_not_know_the_word() {
    let of = |word| keys::host_with(keys::key(&[1; 32]), Word(word)).1;
    assert_eq!(of([1; 8]), of([1; 8]));
    assert_ne!(of([1; 8]), of([2; 8]));
}

#[test]
fn a_guest_tries_all_addresses_and_has_one_link() {
    let net = Net::new();
    let (mut host, code) = net.host();
    // The whole block is this computer on Linux and Windows. Elsewhere nobody answers there, as at a wrong address.
    let addresses = [2, 3].map(|last| IpAddr::V4(Ipv4Addr::new(127, 0, 0, last)));
    let addresses = [addresses[0], HOME, addresses[1]].to_vec();
    let mut guest = net.guest(&Code { addresses, ..code });
    guest.say(HOST, Channel::Ordered, b"hello");
    net.pass_by(SECOND * 12, A_WHILE, &mut [&mut host, &mut guest]);
    let hello = Incoming::Message {
        from: FIRST,
        channel: Channel::Ordered,
        bytes: b"hello".to_vec(),
    };
    assert_eq!((host.poll(), guest.poll()), (vec![hello], vec![]));
    assert_eq!((host.links.lines.len(), guest.links.lines.len()), (1, 1));
    still_talk(&net, &mut host, &mut guest);
}

#[test]
fn noise_ends_no_link_and_gets_no_answer() {
    let net = Net::new();
    let (mut host, code) = net.host();
    let mut guest = net.joined(&mut host, &code);
    let stranger = net.wire();
    let mut rng = Rng::new(3);
    let ports = [code.port, guest.links.wire.address.port()];
    for round in 0..600_usize {
        let len = [0, 1, 7, 40, 600, 1200, 1400, 2000][round % 8];
        let mut noise: Vec<u8> = (0..len).map(|_| rng.next_u64().to_le_bytes()[0]).collect();
        if round % 3 == 0 && len >= 40 {
            // The start of a first packet, of the present version of QUIC or of one that nobody knows. The library would
            // answer the second one with the versions that it knows.
            let version = if round % 2 == 0 { 1 } else { 0x7777 };
            noise[0] = 0xC0;
            noise[1..5].copy_from_slice(&u32::to_be_bytes(version));
            // The lengths of the two numbers for the connection.
            (noise[5], noise[14]) = (8, 8);
        }
        let to = SocketAddr::from((HOME, ports[round / 8 % 2]));
        stranger.send(to, &noise).unwrap();
        host.turn();
        guest.turn();
    }
    net.settle(&mut [&mut host, &mut guest]);
    let answer = stranger.receive(&mut [0; 2048]).unwrap_err();
    assert_eq!(answer.kind(), io::ErrorKind::WouldBlock);
    assert_eq!((host.poll(), host.links.lines.len()), (vec![], 1));
    still_talk(&net, &mut host, &mut guest);
}

#[test]
fn a_machine_that_goes_silent_is_gone_after_a_set_time() {
    let net = Net::new();
    let (mut host, code) = net.host();
    let mut stays = net.joined(&mut host, &code);
    drop(net.joined(&mut host, &code));
    net.pass_by(
        SILENT_AFTER.saturating_sub(SECOND),
        A_WHILE,
        &mut [&mut host, &mut stays],
    );
    assert_eq!(host.poll(), []);
    // It still counts from the first time that this side asked whether the other one is there.
    let later = ALIVE_EVERY + SECOND * 2;
    net.pass_by(later, A_WHILE, &mut [&mut host, &mut stays]);
    assert_eq!(host.poll(), [Incoming::Gone(LinkId(2))]);

    // Who has nothing to say is still there after ten minutes, and the other one is noticed on this side too.
    net.pass_by(SECOND * 600, SECOND / 2, &mut [&mut host, &mut stays]);
    assert_eq!((host.poll(), stays.poll()), (vec![], vec![]));
    still_talk(&net, &mut host, &mut stays);
    drop(host);
    net.pass_by(SILENT_AFTER + later, A_WHILE, &mut [&mut stays]);
    assert_eq!(stays.poll(), [Incoming::Gone(HOST)]);
    assert_eq!(stays.links.ended(), Some(Ended::Silent));
}

#[test]
fn a_program_that_stands_still_for_a_while_keeps_its_link() {
    let net = Net::new();
    let (mut host, code) = net.host();
    let mut guest = net.joined(&mut host, &code);
    for _ in 0..20 {
        // The clock of the host goes on, and it looks at the network all the time.
        for _ in 0..200 {
            net.advance(A_WHILE);
            host.turn();
        }
        net.settle(&mut [&mut guest, &mut host]);
    }
    still_talk(&net, &mut host, &mut guest);
}

#[test]
fn only_so_many_can_knock_at_the_same_time_and_not_for_long() {
    let net = Net::new();
    let (mut host, code) = net.host();
    // They know the word, and never answer after their first packet.
    for _ in 0..KNOCKING + 5 {
        let _ = net.guest(&code);
        host.turn();
    }
    net.settle(&mut [&mut host]);
    assert_eq!(host.links.lines.len(), KNOCKING);
    net.pass_by(SECOND * 5, A_WHILE, &mut [&mut host]);
    let mut late = net.guest(&code);
    late.say(HOST, Channel::Ordered, b"hello");
    net.settle(&mut [&mut host, &mut late]);
    assert_eq!((host.poll(), host.links.lines.len()), (vec![], KNOCKING));

    // The others have had their time before the late one gives up.
    net.pass_by(
        KNOCKING_WITHIN.saturating_sub(SECOND),
        A_WHILE,
        &mut [&mut host, &mut late],
    );
    assert_eq!(host.heard(Channel::Ordered), [b"hello"]);
    assert_eq!(host.links.lines.len(), 1);
}

fn everybody<'a>(host: &'a mut Machine, guests: &'a mut [Machine]) -> Vec<&'a mut dyn Turn> {
    let mut all: Vec<&mut dyn Turn> = vec![host];
    all.extend(guests.iter_mut().map(|guest| -> &mut dyn Turn { guest }));
    all
}

#[test]
fn a_host_has_only_so_many_connections() {
    let net = Net::new();
    let (mut host, code) = net.host();
    let mut guests: Vec<Machine> = Vec::new();
    for _ in 0..LINES {
        let mut guest = net.guest(&code);
        guest.say(HOST, Channel::Ordered, b"hello");
        guests.push(guest);
        net.settle(&mut everybody(&mut host, &mut guests));
    }
    assert_eq!(host.heard(Channel::Ordered).len(), LINES);

    let mut late = net.guest(&code);
    late.say(HOST, Channel::Ordered, b"late");
    guests.push(late);
    net.settle(&mut everybody(&mut host, &mut guests));
    assert_eq!((host.poll(), host.links.lines.len()), (vec![], LINES));
    guests[3].close(HOST);
    // It ends when the guest has heard that its last message arrived, which takes the host a moment to say.
    net.pass(A_WHILE, &mut everybody(&mut host, &mut guests));
    assert_eq!(host.poll(), [Incoming::Gone(LinkId(4))]);
    net.pass_by(SECOND * 5, A_WHILE, &mut everybody(&mut host, &mut guests));
    // It does not get the number of the one that has left.
    let late = Incoming::Message {
        from: LinkId(u32::try_from(LINES).unwrap() + 1),
        channel: Channel::Ordered,
        bytes: b"late".to_vec(),
    };
    assert_eq!(host.poll(), [late]);
}

#[test]
fn a_guest_that_never_says_anything_is_not_mentioned_and_goes() {
    let net = Net::new();
    let (mut host, code) = net.host();
    let mut guest = net.guest(&code);
    net.settle(&mut [&mut host, &mut guest]);
    net.pass_by(
        FIRST_MESSAGE_WITHIN.saturating_sub(A_WHILE),
        A_WHILE,
        &mut [&mut host, &mut guest],
    );
    assert_eq!(host.links.lines.len(), 1);
    assert_eq!(guest.poll(), []);
    net.pass_by(SECOND * 2, A_WHILE, &mut [&mut host, &mut guest]);
    assert_eq!((host.poll(), host.links.lines.len()), (vec![], 0));
    assert_eq!(guest.poll(), [Incoming::Gone(HOST)]);
}

#[test]
fn whoever_was_forgotten_is_told_so() {
    let net = Net::new();
    let (mut host, code) = net.host();
    let mut guest = net.joined(&mut host, &code);
    // The goodbye of the host gets lost, and it has forgotten the link when the guest speaks again.
    guest.links.wire.be_deaf(true);
    host.close(FIRST);
    net.pass_by(SECOND * 6, A_WHILE, &mut [&mut host, &mut guest]);
    assert_eq!(host.links.lines.len(), 0);
    guest.links.wire.be_deaf(false);
    net.pass_by(SECOND * 6, A_WHILE, &mut [&mut host, &mut guest]);
    assert_eq!(guest.poll(), [Incoming::Gone(HOST)]);
    assert_eq!(guest.links.ended(), Some(Ended::Closed));
}

#[test]
fn a_router_that_forgets_a_guest_ends_no_link() {
    let net = Net::new();
    let (mut host, code) = net.host();
    let weather = Weather::delay(Duration::from_millis(10));
    let (mut relay, code) = Relay::new(&net, 1, weather, &code);
    let mut guest = net.guest(&code);
    guest.say(HOST, Channel::Ordered, b"hello");
    net.pass(SECOND, &mut [&mut host, &mut guest, &mut relay]);
    for text in [b"one", b"two"] {
        relay.forget();
        guest.say(HOST, Channel::Ordered, text);
        host.say(FIRST, Channel::Ordered, text);
        net.pass(SECOND, &mut [&mut host, &mut guest, &mut relay]);
    }
    let texts = [&b"hello"[..], b"one", b"two"];
    assert_eq!(host.heard(Channel::Ordered), texts);
    assert_eq!(guest.heard(Channel::Ordered), texts[1..]);
}

/// A network from which noise comes without an end.
struct Flood(Cell<usize>);

impl Wire for Flood {
    fn send(&self, _: SocketAddr, _: &[u8]) -> io::Result<()> {
        panic!("nobody gets an answer");
    }

    fn receive(&self, into: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        self.0.set(self.0.get() + 1);
        into[..1200].fill(0xC3);
        Ok((1200, (HOME, 9).into()))
    }
}

#[test]
fn a_flood_does_not_hold_up_a_frame() {
    let word = Word::random().unwrap();
    let (mut links, _) = Links::host(Flood(Cell::new(0)), word).unwrap();
    assert_eq!(links.poll(Instant::now()), []);
    assert_eq!(links.wire.0.get(), PACKETS_PER_POLL);
}
