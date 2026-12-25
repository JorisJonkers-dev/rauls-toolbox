// SPDX-License-Identifier: GPL-3.0-only

//! Two programs that have nothing but the text of a code, with the clock of this computer.

use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::{Duration, Instant};

use nvsim_link::{Code, Ended, UdpTransport};
use nvsim_net::{Channel, Incoming, LinkId, Transport as _};

const HOST: LinkId = UdpTransport::HOST;
const HOME: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

/// Polls both sides until this side has so many things to say.
fn wait_for(side: &mut UdpTransport, other: &mut UdpTransport, many: usize) -> Vec<Incoming> {
    let end = Instant::now() + Duration::from_secs(20);
    let mut arrived = Vec::new();
    while arrived.len() < many {
        assert!(Instant::now() < end, "only {arrived:?} arrived");
        arrived.extend(side.poll());
        assert_eq!(other.poll(), []);
        std::thread::yield_now();
    }
    arrived
}

fn message(from: LinkId, channel: Channel, bytes: &[u8]) -> Incoming {
    Incoming::Message {
        from,
        channel,
        bytes: bytes.to_vec(),
    }
}

/// Lets a guest in, sends something on every channel both ways, and closes the link.
fn talk(mut host: UdpTransport, text: &str) {
    let mut guest = UdpTransport::join(&Code::read(text).unwrap()).unwrap();
    guest.send(HOST, Channel::Ordered, b"hello".to_vec());
    let arrived = wait_for(&mut host, &mut guest, 1);
    let link = LinkId(1);
    assert_eq!(arrived, [message(link, Channel::Ordered, b"hello")]);
    for channel in [Channel::Ordered, Channel::Latest, Channel::Bulk] {
        host.send(link, channel, b"there".to_vec());
        let arrived = wait_for(&mut guest, &mut host, 1);
        assert_eq!(arrived, [message(HOST, channel, b"there")]);
        guest.send(HOST, channel, b"back".to_vec());
        let arrived = wait_for(&mut host, &mut guest, 1);
        assert_eq!(arrived, [message(link, channel, b"back")]);
    }
    assert!(host.stats(link).round_trip < Duration::from_secs(1));

    guest.send(HOST, Channel::Ordered, b"goodbye".to_vec());
    guest.close(HOST);
    let arrived = wait_for(&mut host, &mut guest, 2);
    let goodbye = message(link, Channel::Ordered, b"goodbye");
    assert_eq!(arrived, [goodbye, Incoming::Gone(link)]);
    assert!(!guest.is_closing());
    assert_eq!(guest.ended(), None);
}

#[test]
fn two_machines_need_only_the_text_of_a_code() {
    let (host, invite) = UdpTransport::host_at((HOME, 0).into()).unwrap();
    let text = invite.code(&[HOME]).unwrap().to_text();
    talk(host, &text);
}

#[test]
fn a_host_is_reached_over_both_versions_of_the_internet_protocol() {
    let v6 = IpAddr::V6(Ipv6Addr::LOCALHOST);
    for address in [HOME, v6] {
        let has_none = UdpTransport::host_at((address, 0).into()).is_err();
        if has_none && address == v6 {
            // This computer has no IPv6.
            continue;
        }
        let (host, invite) = UdpTransport::host(0).unwrap();
        talk(host, &invite.code(&[address]).unwrap().to_text());
    }
    // A guest that can use both has one link all the same.
    let (host, invite) = UdpTransport::host(0).unwrap();
    talk(host, &invite.code(&[v6, HOME]).unwrap().to_text());
}

#[test]
fn a_host_that_is_dropped_is_gone_for_the_others() {
    let (mut host, invite) = UdpTransport::host_at((HOME, 0).into()).unwrap();
    let mut guest = UdpTransport::join(&invite.code(&[HOME]).unwrap()).unwrap();
    guest.send(HOST, Channel::Bulk, vec![1]);
    wait_for(&mut host, &mut guest, 1);
    drop(host);
    let (mut other, _) = UdpTransport::host_at((HOME, 0).into()).unwrap();
    assert_eq!(wait_for(&mut guest, &mut other, 1), [Incoming::Gone(HOST)]);
    assert_eq!(guest.ended(), Some(Ended::Closed));
}

#[test]
fn a_port_can_be_used_only_once() {
    let (_host, invite) = UdpTransport::host(0).unwrap();
    let error = UdpTransport::host(invite.port()).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::AddrInUse);
}

#[test]
fn no_secret_is_in_what_a_program_writes_by_itself() {
    let address = SocketAddr::from((HOME, 0));
    let (host, invite) = UdpTransport::host_at(address).unwrap();
    let code = invite.code(&[HOME]).unwrap();
    let guest = UdpTransport::join(&code).unwrap();
    let written = format!("{host:?} {guest:?} {invite:?} {code:?}");
    let expected = format!(
        "UdpTransport {{ connections: 0, .. }} UdpTransport {{ connections: 1, .. }} \
         Invite {{ port: {}, word: Word(..), fingerprint: Fingerprint(..) }} Code(..)",
        invite.port()
    );
    assert_eq!(written, expected);
}
