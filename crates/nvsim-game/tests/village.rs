// SPDX-License-Identifier: GPL-3.0-only

//! The village of `nvsim-testkit` is played from the start to the end, by one player and by several.
//!
//! It is the proof that the parts make a game together: somebody joins, walks over the land, talks to a person, takes a
//! thing, moves a quest on and gets the reward. Nothing lower than a whole simulation can show that. The files in
//! `tests/golden/` keep the hashes, so every system in the merge queue plays the same game.

mod place;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use nvbase_digest::Sha256;
use nvdata_testkit::golden::assert_golden;
use nvsim_core::{CommandSource, PeerId, Tick};
use nvsim_dialogue::stores::talks::TALKS;
use nvsim_game::Command;
use nvsim_items::stores::held::HELD;
use nvsim_quests::stores::progress::QUESTS;
use nvsim_script::stores::globals::GLOBALS;
use nvsim_testkit::records::{joins, players};
use nvsim_testkit::village::{
    COIN, DONE, ERRAND, LOST, REWARD, RING, TURNS, VISITOR, Visitor, functions, gate, village,
};
use nvsim_world::stores::positions::POSITIONS;

use place::{Played, of};

/// Everything that the players send, by the tick in which it applies.
type Sent = BTreeMap<Tick, Vec<(CommandSource, Command)>>;
type Digests = BTreeMap<&'static str, Sha256>;

fn start() -> Played {
    Played::start(&village(), functions())
}

/// Lets the players come and do what they have to do, and gives what they sent and the digests after every tick.
fn play(count: u16) -> (Played, Sent, Vec<Digests>) {
    play_in(start(), count)
}

/// The same in this game, which has not begun yet.
fn play_in(mut game: Played, count: u16) -> (Played, Sent, Vec<Digests>) {
    let (mut sent, mut digests) = (Sent::new(), Vec::new());
    let sources = players(count);
    let mut visitors: Vec<_> = (0..count).map(|it| Visitor::new(PeerId(it))).collect();
    let arrive = (0..count).map(|player| {
        let command = joins(player, VISITOR, gate(PeerId(player)));
        (CommandSource::Lab, command.into())
    });
    let mut next: Vec<(CommandSource, Command)> = arrive.collect();
    while !visitors.iter().all(Visitor::is_done) {
        assert!(digests.len() < 3000, "{visitors:?}");
        let tick = game.game.sim().next_tick();
        tick_of(&mut game, &next);
        digests.push(game.digests());
        if !next.is_empty() {
            sent.insert(tick, next);
        }
        let wants = visitors.iter_mut().zip(&sources);
        let wants = wants
            .filter_map(|(visitor, source)| Some((source.clone(), visitor.looks(game.stores())?)));
        next = wants.collect();
    }
    (game, sent, digests)
}

fn tick_of(game: &mut Played, commands: &[(CommandSource, Command)]) {
    for (source, command) in commands {
        game.send(source.clone(), command.clone());
    }
    assert_eq!(game.tick(), Vec::<String>::new());
}

/// How many of a thing the body of each player has.
fn have(game: &Played, count: u16, thing: u32) -> Vec<u32> {
    let held = game.stores().get(HELD);
    let bodies = (0..count).map(|player| game.body(player).unwrap());
    let counts = bodies.map(|body| held.get(body).unwrap().count_of(&of(thing)));
    counts.collect()
}

/// The scripts, the land, the people and the quest are those of the plugins again, and nothing is there of the game before.
#[test]
fn a_new_game_from_what_another_one_read_is_played_like_the_first() {
    let (played, sent, digests) = play(2);
    let bytes = |game: &Played| game.game.save().unwrap().to_bytes().unwrap();
    let new = played.again();
    assert_eq!(new.digests(), start().digests());
    assert_eq!(bytes(&new), bytes(&start()));
    assert_ne!(new.digests(), played.digests());

    // It goes on while the one before is still there, and that one stays as it is.
    let before = played.digests();
    let (new, sent_again, digests_again) = play_in(new, 2);
    assert_eq!(sent_again, sent);
    assert!(digests_again == digests, "a tick is another one");
    assert_eq!(bytes(&new), bytes(&played));
    assert_eq!(played.digests(), before);
}

#[test]
fn players_come_do_the_errand_and_all_of_them_get_the_reward() {
    for count in [1, 2, 4] {
        let (game, sent, digests) = play(count);
        let quest = game.stores().get(QUESTS).get(of(ERRAND)).unwrap();
        assert_eq!(quest.stage(), Some(DONE));
        assert!(quest.objectives[&1].is_shown && quest.objectives[&1].is_completed);
        assert_eq!(game.stores().get(POSITIONS).get(of(LOST)), None);
        let nothing = vec![0; count.into()];
        assert_eq!(have(&game, count, RING), nothing);
        assert_eq!(have(&game, count, COIN), vec![REWARD; count.into()]);

        // While somebody talked, the clock stood and the mill did not turn. Everybody else had something to say meanwhile.
        let rested = digests.windows(2);
        let rested = rested.filter(|two| two[0]["time.clock"] == two[1]["time.clock"]);
        let still: Vec<_> = rested.collect();
        assert!(still.len() > 20, "{}", still.len());
        for store in ["script.globals", "world.positions", "physics.motion"] {
            assert!(
                still.iter().all(|two| two[0][store] == two[1][store]),
                "{store}"
            );
        }
        let turned = *game.stores().get(GLOBALS).get(of(TURNS)).unwrap();
        #[allow(clippy::cast_precision_loss, reason = "some thousand ticks")]
        let ticks = (digests.len() - still.len()) as f64;
        // The first tick has none before it, and the last rest began in a tick in which the mill had turned.
        assert!((f64::from(turned) - ticks).abs() < 3.0, "{turned} {ticks}");
        assert!(game.stores().get(TALKS).is_empty());

        // The same commands in another order, as they come from other machines.
        let mut other = start();
        let mut saved = Vec::new();
        for (tick, expected) in (1..).map(Tick).zip(&digests) {
            let mut commands = sent.get(&tick).cloned().unwrap_or_default();
            commands.reverse();
            // Those of the host stay as they are, because they come from one place.
            if tick == Tick(1) {
                commands.reverse();
            }
            tick_of(&mut other, &commands);
            assert_eq!(&other.digests(), expected, "{count} players, {tick:?}");
            if tick.0 % (digests.len() as u64 / 6) == 0 {
                saved.push((tick, other.loaded(start())));
            }
        }
        // A game that goes on from a save in the middle plays the rest the same way.
        assert!(saved.len() >= 5);
        for (saved, mut other) in saved {
            let after = (saved.0 + 1..)
                .map(Tick)
                .zip(&digests[usize::try_from(saved.0).unwrap()..]);
            for (tick, expected) in after {
                tick_of(&mut other, sent.get(&tick).map_or(&[], Vec::as_slice));
                assert_eq!(
                    &other.digests(),
                    expected,
                    "saved after {saved:?}, {tick:?}"
                );
            }
        }
    }
}

#[test]
fn the_village_gives_the_committed_hashes() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    for count in [1, 4] {
        let (_, _, digests) = play(count);
        let every = digests.iter().step_by(50);
        let mut text = format!("after tick 1 and every 50 after it, of {}\n", digests.len());
        for store in digests[0].keys() {
            write!(text, "{store}:").unwrap();
            for digests in every.clone() {
                write!(text, " {}", &digests[store].to_string()[..16]).unwrap();
            }
            text.push('\n');
        }
        assert_golden(&folder.join(format!("village-{count}.txt")), &text);
    }
}
