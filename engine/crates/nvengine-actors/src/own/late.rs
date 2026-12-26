// SPDX-License-Identifier: GPL-3.0-only

//! The own body of a guest whose host is far away.

use nvsim_core::CommandSource;

use super::*;

#[test]
fn every_tick_gets_the_answers_of_this_player_up_to_it() {
    let me = PeerId(3);
    let applied = |tick| Answer::Applied {
        tick: Tick(tick),
        created: None,
    };
    let answers = [
        (CommandSource::Peer(me), 7, applied(20)),
        (CommandSource::Peer(FIRST), 90, applied(20)),
        (CommandSource::Peer(me), 8, applied(20)),
        // It names no tick, and counts with those before it.
        (CommandSource::Peer(me), 9, Answer::Dropped),
        (CommandSource::Peer(me), 10, applied(22)),
        (CommandSource::Console, 91, applied(22)),
    ];
    let answers = answers.map(|(source, seq, answer)| Answered {
        source,
        seq,
        answer,
    });
    let mine = answers
        .iter()
        .filter(|answered| player_of(&answered.source) == Some(me));
    let mut mine = mine.peekable();
    let of_ticks = [19, 20, 21, 22, 23].map(|tick| answered_by(Tick(tick), &mut mine));
    assert_eq!(of_ticks, [None, Some(9), None, Some(10), None]);
}
