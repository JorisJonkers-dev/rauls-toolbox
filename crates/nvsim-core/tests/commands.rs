// SPDX-License-Identifier: GPL-3.0-only

//! Commands wait for their tick, are taken once, and come out in one order.

use nvsim_core::{CommandEnvelope, CommandSource, Inbox, ModId, NotTaken, PeerId, Tick};
use proptest::prelude::*;

fn from(source: CommandSource, seq: u64, tick: u64) -> CommandEnvelope<u64> {
    CommandEnvelope {
        source,
        seq,
        tick: Tick(tick),
        command: seq,
    }
}

fn a_mod(id: &str) -> CommandSource {
    CommandSource::CodeMod(id.parse().unwrap())
}

fn order() -> Vec<ModId> {
    ["zebra", "apple"].map(|id| id.parse().unwrap()).into()
}

#[test]
fn players_come_first_then_mods_in_their_order_then_the_rest() {
    let mut inbox = Inbox::new(Tick(1));
    let peer = |id| CommandSource::Peer(PeerId(id));
    for source in [
        CommandSource::Editor,
        CommandSource::Console,
        a_mod("apple"),
        a_mod("unknown"),
        CommandSource::DllHost("zebra".parse().unwrap()),
        a_mod("zebra"),
        peer(2),
        CommandSource::Lab,
        peer(1),
        CommandSource::Input,
    ] {
        inbox.take_in(from(source, 1, 1)).unwrap();
    }
    let batch = inbox.next_batch(&order());
    let sources: Vec<_> = batch.commands().iter().map(|c| c.source.clone()).collect();
    assert_eq!(
        sources,
        [
            CommandSource::Input,
            peer(1),
            peer(2),
            a_mod("zebra"),
            CommandSource::DllHost("zebra".parse().unwrap()),
            a_mod("apple"),
            a_mod("unknown"),
            CommandSource::Console,
            CommandSource::Lab,
            CommandSource::Editor,
        ]
    );
}

#[test]
fn a_command_is_taken_once_and_only_before_its_tick() {
    let mut inbox = Inbox::new(Tick(5));
    assert_eq!(inbox.take_in(from(CommandSource::Input, 1, 5)), Ok(()));
    assert_eq!(
        inbox.take_in(from(CommandSource::Input, 1, 5)),
        Err(NotTaken::Repeated)
    );
    assert_eq!(
        inbox.take_in(from(CommandSource::Input, 2, 4)),
        Err(NotTaken::Late)
    );
    // The number of a late command is free: it can be sent again for a later tick.
    assert_eq!(inbox.take_in(from(CommandSource::Input, 2, 7)), Ok(()));
    assert_eq!(inbox.next_batch(&[]).commands().len(), 1);
    assert_eq!(
        inbox.take_in(from(CommandSource::Console, 1, 5)),
        Err(NotTaken::Late)
    );
    assert_eq!(
        inbox.take_in(from(CommandSource::Input, 1, 9)),
        Err(NotTaken::Repeated)
    );
    assert_eq!(inbox.next_batch(&[]).commands(), []);
    assert_eq!(inbox.next_tick(), Tick(7));
    assert_eq!(inbox.waiting().count(), 1);
}

#[test]
fn an_inbox_that_is_restored_goes_on_like_the_first() {
    let mut inbox = Inbox::new(Tick(1));
    inbox.take_in(from(CommandSource::Input, 1, 1)).unwrap();
    inbox.take_in(from(CommandSource::Input, 2, 3)).unwrap();
    inbox.next_batch(&[]);

    let mut restored = Inbox::restore(
        inbox.next_tick(),
        inbox.highest().map(|(source, seq)| (source.clone(), seq)),
        inbox.waiting().cloned(),
    );
    for inbox in [&mut inbox, &mut restored] {
        for seq in [1, 2] {
            assert_eq!(
                inbox.take_in(from(CommandSource::Input, seq, 3)),
                Err(NotTaken::Repeated)
            );
        }
    }
    assert_eq!(restored.next_batch(&[]), inbox.next_batch(&[]));
    assert_eq!(restored.next_batch(&[]), inbox.next_batch(&[]));
}

fn sources() -> impl Strategy<Value = CommandSource> {
    prop_oneof![
        Just(CommandSource::Input),
        (0_u16..3).prop_map(|id| CommandSource::Peer(PeerId(id))),
        prop::sample::select(vec!["zebra", "apple", "mango", "pear"]).prop_map(a_mod),
        Just(CommandSource::Console),
    ]
}

proptest! {
    /// Each source sends in its own order, and how the sources mix is chance. The batch is the same.
    #[test]
    fn the_batch_does_not_depend_on_who_arrived_first(
        sent in prop::collection::vec(sources(), 0..40),
        seed in prop::collection::vec(any::<prop::sample::Index>(), 40),
    ) {
        let mut lanes: Vec<Vec<CommandEnvelope<u64>>> = Vec::new();
        let mut first = Inbox::new(Tick(1));
        for (seq, source) in (0_u64..).zip(sent) {
            let envelope = from(source, seq, 1);
            first.take_in(envelope.clone()).unwrap();
            match lanes.iter_mut().find(|lane| lane[0].source == envelope.source) {
                Some(lane) => lane.push(envelope),
                None => lanes.push(vec![envelope]),
            }
        }
        let mut second = Inbox::new(Tick(1));
        for index in seed.iter().cycle() {
            if lanes.is_empty() {
                break;
            }
            let lane = index.index(lanes.len());
            second.take_in(lanes[lane].remove(0)).unwrap();
            lanes.retain(|lane| !lane.is_empty());
        }
        prop_assert_eq!(first.next_batch(&order()), second.next_batch(&order()));
    }
}
