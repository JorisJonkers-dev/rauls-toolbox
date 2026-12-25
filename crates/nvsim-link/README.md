# nvsim-link

A link between the machines of a co-op session over the internet: encrypted, and only for who has the code of the host.

Role: `adapter`. It implements `Transport` of [nvsim-net](../nvsim-net/README.md) with a UDP socket and is the only crate of a session that reads a clock. The session itself is [nvsim-coop](../nvsim-coop/README.md). The design is in [co-op.md](../../docs/design/co-op.md).

| Item | Is |
| --- | --- |
| `UdpTransport` | The links of one machine. `host` opens a port, `join` goes to the host of a code. `send` and `poll` return at once, so a program calls `poll` in every frame |
| `Invite` | What a host tells the others: `code` makes the code for the addresses that the program names |
| `Code`, `BadCode`, `NoCode` | The code, why a text is none, and why there is none for these addresses |
| `Ended` | Why the link of a guest is over, or why there never was one, in words for the player |

```sh
cargo run -p nvsim-link --example session -- host 192.0.2.7
cargo run -p nvsim-link --example session -- join
```

The first line, with an address of this machine, plays a made-up world and writes a code. The second one asks for it, in another terminal or on another machine. Both write the hash of the world every two seconds, and the same tick has the same hash.

## The code

```text
2G7T1-JR0E4-3Z20G-30G2G-C1R8N-6MTKA-D9N6M-TKA8P
```

It has the version, the port, the addresses, the fingerprint of the key of the host, the secret word, and a check. The letters are Crockford's base32: no `I`, `L`, `O` or `U`. Small letters, spaces and dashes make no difference, and `o` is read as `0`, `i` and `l` as `1`. The check has 16 bits and finds every single wrong letter and two neighbours that changed places.

| Addresses | Letters |
| --- | --- |
| One IPv4 | 40 |
| Two IPv4 | 47 |
| One IPv4 and one IPv6 | 66 |
| Two IPv4 and one IPv6 | 72 |
| Three of each, the most | 130 |

The host names the addresses, such as the one in its own network and the one that its router has on the internet. All of them have the same port. A guest tries them all at once and keeps the first that answers.

The key and the word are new in every session and are stored nowhere. The code is in no log line, no error and no `Debug` text, and neither is the word.

**What the length buys.** The fingerprint and the word have 64 bits each, 13 letters each.

- *The fingerprint* stops somebody who has the code from playing the host for the others. It is made with the word, so nobody else can even start. They need a key with the same fingerprint, in about 2^64 tries: 585 years for a graphics card that makes 10^9 keys in a second, and the session is over by then. Every letter less makes it 32 times cheaper. With 40 bits the code has 35 letters, and one card is done in 18 minutes.
- *The word* lets a guest in. Somebody who sees the first packet of a guest can try words against it on their own machine: 2^64 tries again. With 80 bits for both the code has 47 letters.

## Who gets in

1. The first packet of a guest carries a proof that they know the word, in the number that QUIC lets them choose for the connection. The host looks at that first. A packet without it gets no answer and leaves nothing behind.
2. In the handshake the host shows its key, and the guest compares the fingerprint.
3. The guest shows a key that is made from the word, and proves that they have it. Without that the handshake fails, so the host never reads a message of theirs.
4. The host gives the guest a `LinkId` with their first message. Until then `poll` says nothing about them.

The keys are bare public keys (RFC 7250), not certificates: nobody has signed them, and there is no name or date to look at.

| What a stranger does | What it costs the host |
| --- | --- |
| Sends noise, or knocks without the word | 1 to 4 microseconds for a packet, no memory, no answer. One `poll` reads 1024 packets at most |
| Sees the first packet of a guest and sends it again | One of 16 places to knock, for 10 seconds, and an answer to the address it seems to come from. No link |
| Has the code | Up to 40 connections. A link that says nothing is gone after 30 seconds, and the session decides about the rest |

Whoever can see the packets of a guest can so keep others from joining for as long as they go on. They cannot read anything, get in, or end a link that is there.

All limits are in [`src/limits.rs`](src/limits.rs), each with its reason.

## The channels

| Channel | Goes as |
| --- | --- |
| `Ordered` | One stream for the whole session, before everything else |
| `Latest` | A datagram, which is not sent again (RFC 9221). When the network does not keep up, the oldest one makes room. One that is too large for a packet has a stream of its own. Four of those are on their way at once, and the newest one waits for room |
| `Bulk` | A stream for each message, after everything else, 32 or 1 MiB at once at most. A lost packet holds up only its own message |

- `close` lets everything on `Ordered` arrive first, for 5 seconds at most. A program that ends goes on with `poll` while `is_closing` says so.
- A machine that says nothing is gone after 30 to 35 seconds. The session sends its player away before that.
- A link goes on when the address of a guest changes, as when their router forgets them.
- An error of the socket never ends a link. Windows reports a closed port on the other side as an error of the next read, and that says nothing about the other links.

## What the player's router has to let through

- **The host:** UDP on the port of the session, forwarded to the same port of this machine. `host(0)` takes a free port, which is another one every time, so a player who forwards one names it. With IPv6 nothing is forwarded, but the firewall of the router has to let that port in.
- **The others:** nothing. Their packets go out first.
- **In one house:** nothing, but the firewall of the host's computer may ask.

A host behind a router that the provider shares among customers cannot be reached over IPv4 at all.

## The library behind it

[`quinn-proto`](https://docs.rs/quinn-proto) is QUIC (RFC 9000) without a socket and without a clock: packets and the time go in, packets come out. Encryption, loss, order, flow control and the size of the window are its work. `quinn`, the crate around it, needs an async runtime and tasks that run beside the program, and then answers would come from another thread than the one that polls. Here `poll` and `send` drive it directly.

It brings ten crates that the project did not link before: `quinn-proto`, `rustls`, `rustls-webpki`, `rustls-pki-types`, `ring`, `untrusted`, `subtle`, `lru-slab`, `rand_pcg` and an older `getrandom`. `ring` compiles C and assembler, so a C compiler has to be there. All licences were allowed already.

- **`ring` and not `aws-lc-rs`.** `ring` has no key exchange that withstands a quantum computer, and `rustls` marks it as deprecated for that. Somebody could record a session today and read it in some decades. `aws-lc-rs` has one, for a larger build.
- **Packets have 1200 bytes**, the size that QUIC guarantees. Finding out whether larger ones get through needs a flag of the socket that differs in every system.

On one computer, with a release build:

| | Takes |
| --- | --- |
| `poll` without a link | 0.5 µs |
| `poll` with five links and no traffic | 1.1 µs |
| Letting one guest in, for the host | 0.25 ms |
| Five links, both sides together | 0.6 MiB |
| 16 MiB of `Bulk` with a `poll` every 16 ms | 1.4 s |

## What is not here

No way through a router that lets nothing in, no relay, no lobby, no list of sessions, and no question to the outside for the address of the router. The engine does not use this crate yet.

## Tests

```sh
mise exec -- cargo nextest run -p nvsim-link
```

Most run over a network in memory, so they do the same on every system. Time is handed in, so nobody waits for it, and a relay loses, repeats, delays and reorders by a seed. The tests of `src/wire.rs` and `tests/link.rs` use real sockets on this computer with a port that the system picks.
