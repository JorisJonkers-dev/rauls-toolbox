// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use proptest::prelude::*;

fn id(name: &str) -> ModId {
    name.parse().unwrap()
}

fn digest(byte: u8) -> Sha256 {
    [byte; 32].into()
}

fn plugin(name: &str) -> PluginKey {
    PluginKey::new(name).unwrap()
}

fn hello(plugins: Vec<PluginPin>) -> Hello {
    let game = "Made up".to_owned();
    Hello {
        played: digest(1),
        game: PlayedGame { game, plugins },
        gameplay_mods: rules().gameplay_mods,
        display_mods: vec![id("clock"), id("compass")],
    }
}

/// Some plugins whose names have this many letters.
fn plugins(count: usize, letters: usize) -> Vec<PluginPin> {
    let pin = |number| PluginPin {
        name: plugin(&format!("{number:0>letters$}")),
        file: digest(3),
    };
    (0..count).map(pin).collect()
}

fn rules() -> Rules {
    Rules {
        played: digest(1),
        gameplay_mods: vec![ModPin {
            id: id("doors"),
            program: digest(2),
        }],
        display_mods_allowed: true,
        tick_rate: NonZeroU32::new(60).unwrap(),
        max_delay: 12,
        drop_after: Duration::from_secs(10),
        max_peers: 4,
        hash_every: NonZeroU32::new(15).unwrap(),
    }
}

fn piece(index: u32, count: u32, bytes: Vec<u8>) -> Piece {
    Piece {
        copy: 3,
        of: Copied::Whole,
        tick: Tick(9),
        index,
        count,
        bytes,
    }
}

/// One of every message, with something in every list.
fn every_message() -> Vec<Message> {
    let reasons = vec![
        Refusal::Version(7),
        Refusal::Game {
            host: "One".to_owned(),
            newcomer: "Other".to_owned(),
        },
        Refusal::Plugins,
        Refusal::PluginMissing(plugin("A.esp")),
        Refusal::PluginTooMany(plugin("B.esp")),
        Refusal::PluginDiffers(plugin("C.esp")),
        Refusal::PluginOrder {
            first: plugin("D.esp"),
            then: plugin("E.esp"),
        },
        Refusal::ModMissing(id("a")),
        Refusal::ModTooMany(id("b")),
        Refusal::ModDiffers(id("c")),
        Refusal::ModOrder,
        Refusal::DisplayMod(id("d-2")),
        Refusal::Full,
        Refusal::Taken,
    ];
    let mut every = vec![
        Message::Hello(hello(plugins(3, 8))),
        Message::Offer(rules()),
        Message::Accept(0x1122_3344_5566_7788),
        Message::Refuse(reasons),
        Message::Admit(PeerId(3)),
        Message::Arrived(Arrived {
            tick: Tick(30),
            state: digest(5),
        }),
        Message::Commands(Commands {
            made: Tick(8),
            commands: vec![
                Numbered {
                    seq: 1,
                    command: vec![1, 2, 3],
                },
                Numbered {
                    seq: 2,
                    command: vec![],
                },
            ],
        }),
        Message::Batch(Batch {
            tick: Tick(9),
            delay: 3,
            commands: vec![Ordered {
                peer: PeerId(1),
                seq: 4,
                command: vec![9; 40],
            }],
            dropped: vec![(PeerId(2), 77)],
        }),
        Message::Piece(piece(1, 2, vec![7; 100])),
        Message::Piece(Piece {
            of: Copied::Shards,
            ..piece(0, 1, vec![])
        }),
    ];
    every.extend(WhyOver::ALL.map(Message::Leave));
    let names = [
        Place::Whole,
        Place::Cell { x: -3, y: i32::MAX },
        Place::Player(PeerId(2)),
    ];
    let names = names.map(|place| ShardName {
        store: "test.store".to_owned(),
        place,
    });
    every.push(Message::Hashes(Hashes {
        tick: Tick(45),
        part: 1,
        parts: 2,
        shards: names
            .iter()
            .cloned()
            .map(|name| (name, digest(6)))
            .collect(),
    }));
    let after = Tick(46);
    every.extend(
        [Wanted::Whole, Wanted::Shards(names.to_vec())]
            .map(|wanted| Message::Repair(RepairRequest { after, wanted })),
    );
    every
}

#[test]
fn every_message_is_read_as_it_was_written() {
    for message in every_message() {
        let bytes = message.to_bytes().unwrap();
        assert_eq!(Message::read(&bytes), Ok(message));
    }
}

#[test]
fn a_message_that_was_cut_anywhere_or_goes_on_is_refused() {
    for message in every_message() {
        let mut bytes = message.to_bytes().unwrap();
        for end in 0..bytes.len() {
            let cut = Message::read(&bytes[..end]);
            assert!(matches!(cut, Err(Unreadable::Malformed(_))), "{message:?}");
        }
        bytes.push(0);
        let error = Message::read(&bytes).unwrap_err();
        let told = "the message goes on after its end, at byte ";
        assert!(error.to_string().starts_with(told), "{error}");
    }
}

#[test]
fn another_version_is_refused_whatever_follows() {
    for version in [0, Message::CURRENT - 1, Message::CURRENT + 1, u32::MAX] {
        let mut bytes = version.to_le_bytes().to_vec();
        bytes.extend_from_slice(&[0xff; 9]);
        let error = Message::read(&bytes).unwrap_err();
        assert!(matches!(error, Unreadable::Version(refused) if refused.found == version));
        let told = "co-op protocol: version ";
        assert!(error.to_string().starts_with(told), "{error}");
    }
    // In version 3 a newcomer said the digest of its launch plan, and not what it plays.
    let error = Message::read(&[3, 0, 0, 0, HELLO]).unwrap_err();
    let told = "co-op protocol: version 3 is not supported; this program reads version 4 only";
    assert!(error.to_string().starts_with(told), "{error}");
}

/// What claims to be long and is not. Nothing is reserved for it, or this test would need gigabytes.
#[test]
fn a_length_that_was_only_claimed_is_refused() {
    let message = |kind: u8, rest: &[u8]| {
        let mut bytes = Message::CURRENT.to_le_bytes().to_vec();
        bytes.push(kind);
        bytes.extend_from_slice(rest);
        Message::read(&bytes).unwrap_err().to_string()
    };
    let longer = "a list or a text is longer than";
    let huge = message(REFUSE, &u32::MAX.to_le_bytes());
    assert_eq!(huge, format!("{longer} allowed, at byte 9"));
    let missing = message(REFUSE, &12_u32.to_le_bytes());
    assert_eq!(missing, format!("{longer} the message, at byte 9"));
    let tick_and_count = [&[0; 8][..], &100_u32.to_le_bytes(), &[1, 2, 3]].concat();
    let commands = message(COMMANDS, &tick_and_count);
    assert_eq!(commands, format!("{longer} the message, at byte 17"));
}

#[test]
fn what_is_over_a_limit_is_neither_written_nor_read() {
    let command = |bytes: usize| Numbered {
        seq: 1,
        command: vec![0; bytes],
    };
    let commands = |commands| {
        let made = Tick(1);
        Message::Commands(Commands { made, commands }).to_bytes()
    };
    commands(vec![command(limits::COMMAND_BYTES)]).unwrap();
    let error = commands(vec![command(limits::COMMAND_BYTES + 1)]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "1025 bytes in a command, and 1024 are allowed"
    );
    let most = limits::COMMANDS_PER_MESSAGE;
    commands(vec![command(0); most]).unwrap();
    assert_eq!(commands(vec![command(0); most + 1]).unwrap_err().most, most);

    // As many plugins as a list can have, with names of 25 letters. Longer names fill the message before that.
    let hello = |count, letters| Message::Hello(hello(plugins(count, letters))).to_bytes();
    let most = limits::PLUGINS;
    hello(most, 25).unwrap();
    assert_eq!(hello(most + 1, 1).unwrap_err().what, "plugins");
    assert_eq!(hello(most, 30).unwrap_err().what, "bytes in a message");
    hello(1, limits::PLUGIN_BYTES).unwrap();
    let error = hello(1, limits::PLUGIN_BYTES + 1).unwrap_err();
    assert_eq!(error.what, "bytes in the name of a plugin");

    let full = Ordered {
        peer: PeerId(1),
        seq: 1,
        command: vec![0; limits::COMMAND_BYTES],
    };
    let batch = Message::Batch(Batch {
        tick: Tick(1),
        delay: 1,
        commands: vec![full; 300],
        dropped: vec![],
    });
    assert_eq!(batch.to_bytes().unwrap_err().what, "bytes in a message");
    let long = vec![1; limits::MESSAGE_BYTES + 1];
    assert!(matches!(Message::read(&long), Err(Unreadable::TooLarge(_))));
}

#[test]
fn a_value_that_cannot_be_is_refused() {
    let refused = |message: Message| {
        let error = Message::read(&message.to_bytes().unwrap()).unwrap_err();
        error.to_string()
    };
    assert!(refused(Message::Piece(piece(2, 2, vec![]))).starts_with("there is no such piece"));
    let too_many = Message::Piece(piece(0, limits::PIECES + 1, vec![]));
    assert!(refused(too_many).starts_with("there is no such piece"));
    for (part, parts) in [(0, 0), (2, 2), (0, limits::HASH_PARTS + 1)] {
        let (tick, shards) = (Tick(1), vec![]);
        let hashes = Message::Hashes(Hashes {
            tick,
            part,
            parts,
            shards,
        });
        assert!(refused(hashes).starts_with("there is no such part"));
    }
    let nothing = Message::Repair(RepairRequest {
        after: Tick(1),
        wanted: Wanted::Shards(vec![]),
    });
    assert!(refused(nothing).starts_with("a repair of no shard"));
    // Text that is no name of a file, which would be written again without its folder.
    let named = Message::Refuse(vec![Refusal::PluginMissing(plugin("A.esp"))]);
    let bytes = named.to_bytes().unwrap();
    for text in [b"a/esp", br"a\esp", b"A.es/"] {
        let changed = [&bytes[..bytes.len() - 5], text].concat();
        let error = Message::read(&changed).unwrap_err().to_string();
        assert!(error.starts_with("a text is not the name of a plugin"));
    }
    let mut twice = plugins(3, 5);
    twice[2].name = twice[0].name.clone();
    assert!(refused(Message::Hello(hello(twice))).starts_with("a plugin is in the list twice"));
    for max_delay in [0, limits::DELAY + 1] {
        let rules = Rules {
            max_delay,
            ..rules()
        };
        assert!(refused(Message::Offer(rules)).starts_with("a delay cannot have"));
    }
    let too_fast = Rules {
        tick_rate: NonZeroU32::new(limits::TICK_RATE + 1).unwrap(),
        ..rules()
    };
    assert!(refused(Message::Offer(too_fast)).starts_with("a second cannot have"));
    for millis in [0, 999, 600_001] {
        let rules = Rules {
            drop_after: Duration::from_millis(millis),
            ..rules()
        };
        assert!(refused(Message::Offer(rules)).starts_with("nobody waits this long"));
    }
}

#[test]
fn a_refusal_and_an_end_say_what_is_wrong() {
    let mut said = std::collections::BTreeSet::new();
    for message in every_message() {
        match message {
            Message::Refuse(reasons) => said.extend(reasons.iter().map(ToString::to_string)),
            Message::Leave(why) => {
                said.insert(why.to_string());
            }
            _ => {}
        }
    }
    assert_eq!(said.len(), 14 + WhyOver::ALL.len());
    for told in [
        "the host plays One, and this machine Other",
        "the plugin A.esp of the host is missing",
        "the host does not have the plugin B.esp",
        "the host has another version of the plugin C.esp",
        "the host loads D.esp before E.esp",
        "the mod `a` of the host is missing",
    ] {
        assert!(said.contains(told), "{told}");
    }
}

proptest! {
    /// Whatever the bytes are, reading ends without a panic, and what is accepted has one way to be written.
    #[test]
    fn random_bytes_are_refused_or_written_again(
        kind in 0..=14_u8,
        rest in prop::collection::vec(prop_oneof![Just(0), Just(1), any::<u8>()], 0..200),
        framed in any::<bool>(),
    ) {
        let mut bytes = Vec::new();
        if framed {
            bytes.extend_from_slice(&Message::CURRENT.to_le_bytes());
            bytes.push(kind);
        }
        bytes.extend_from_slice(&rest);
        if let Ok(message) = Message::read(&bytes) {
            prop_assert_eq!(message.to_bytes().unwrap(), bytes);
        }
    }

    /// The same for a real message with some bytes changed and its end cut off.
    #[test]
    fn a_changed_message_is_refused_or_written_again(
        pick in any::<prop::sample::Index>(),
        changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 0..4),
        cut in prop::option::of(any::<prop::sample::Index>()),
    ) {
        let every = every_message();
        let mut bytes = pick.get(&every).to_bytes().unwrap();
        for (at, byte) in changes {
            let at = at.index(bytes.len());
            bytes[at] = byte;
        }
        if let Some(cut) = cut {
            bytes.truncate(cut.index(bytes.len()));
        }
        if let Ok(message) = Message::read(&bytes) {
            prop_assert_eq!(message.to_bytes().unwrap(), bytes);
        }
    }
}
