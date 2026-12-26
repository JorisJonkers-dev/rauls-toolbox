// SPDX-License-Identifier: GPL-3.0-only

//! What a player can use, and why something else is refused. The table comes from several domains, and what stands in the
//! way comes from others, so no lower level can show it.

mod place;

use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_actors::commands::{change_value, leave, use_};
use nvsim_actors::stores::values::ValueChange;
use nvsim_actors::{ActorCommand, ActorValue};
use nvsim_core::{CommandSource, PeerId};
use nvsim_dialogue::commands::{choose, enough, over, start, stop};
use nvsim_dialogue::stores::talks::TALKS;
use nvsim_dialogue::{DialogueCommand, Now};
use nvsim_items::stores::held::HELD;
use nvsim_testkit::records::{
    GOODBYE, Topic, Whom, asks, healthy, holder, joins, line, players, quest, topics, world,
};
use nvsim_testkit::village::{
    COIN, ERRAND, LOST, MILL, RING, SMITH, VISITOR, functions, gate, village,
};
use nvsim_testkit::{Plugins, placed};
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;

use place::{Played, of};

/// The village with two players in it, who stand at the smith.
fn at_the_smith() -> (Played, [CommandSource; 2]) {
    let mut game = Played::start(&village(), functions());
    for player in [0, 1] {
        game.lab(joins(player, VISITOR, gate(PeerId(player))));
    }
    for player in [0, 1] {
        moves(
            &mut game,
            player,
            [1000.0, 1400.0 + 50.0 * f32::from(player), 300.0],
        );
    }
    let sources = players(2).try_into().unwrap();
    (game, sources)
}

fn moves(game: &mut Played, player: u16, to: [f32; 3]) {
    let reference = game.body(player).unwrap();
    game.lab(WorldCommand::from(move_::Command { reference, to }));
}

fn uses(game: &mut Played, source: &CommandSource, thing: FormId) -> Vec<String> {
    game.send(source.clone(), ActorCommand::from(use_::Command { thing }));
    game.tick()
}

#[test]
fn a_person_talks_to_whoever_uses_them_when_alive_and_free() {
    let (mut game, [one, two]) = at_the_smith();
    let smith = of(SMITH);
    let change = |game: &mut Played, what| {
        game.lab(ActorCommand::from(change_value::Command {
            person: smith,
            value: ActorValue::HEALTH.code(),
            what,
            by: None,
        }));
    };
    change(&mut game, ValueChange::Damage(50.0));
    assert_eq!(uses(&mut game, &one, smith), [format!("{smith} is dead")]);
    assert!(game.stores().get(TALKS).is_empty());
    change(&mut game, ValueChange::Restore(1.0));
    assert_eq!(uses(&mut game, &one, smith), Vec::<String>::new());
    let leader = game.stores().get(TALKS).get(smith).unwrap().leader;
    assert_eq!(leader, game.body(0));

    // While they talk nobody else begins, and nobody uses anything at all.
    for source in [&two, &one] {
        let busy = format!("{smith} talks already");
        assert_eq!(uses(&mut game, source, smith), [busy]);
    }
    let ann = game.body(0).unwrap();
    let still = "nobody uses anything while the world stands still";
    assert_eq!(uses(&mut game, &two, ann), [still]);
    game.lab(DialogueCommand::from(stop::Command {
        speaker: smith,
        player: None,
    }));
    // The other player is a person as well, and says nothing by himself.
    assert_eq!(uses(&mut game, &two, ann), [format!("{ann} is a player")]);
}

#[test]
fn a_player_who_names_another_does_not_act_for_them() {
    let (mut game, [one, two]) = at_the_smith();
    let speaker = of(SMITH);
    assert_eq!(uses(&mut game, &one, speaker), Vec::<String>::new());
    let ann = game.body(0).unwrap();
    let talk = game.stores().get(TALKS).get(speaker).unwrap().clone();
    let (player, turn, topic) = (Some(ann), talk.turn, speaker);
    let acts: [DialogueCommand; 3] = [
        choose::Command {
            speaker,
            player,
            turn,
            topic,
        }
        .into(),
        over::Command {
            speaker,
            player,
            turn,
        }
        .into(),
        stop::Command { speaker, player }.into(),
    ];
    for act in acts {
        game.send(two.clone(), act);
        let leads = format!("{ann} leads this conversation, and the others vote");
        assert_eq!(game.tick(), [leads]);
        assert_eq!(game.stores().get(TALKS).get(speaker), Some(&talk));
    }
    // The vote is his own, and not one of the leader, who has none.
    let vote = enough::Command {
        speaker,
        player,
        turn,
    };
    game.send(two, DialogueCommand::from(vote));
    game.ticks(1);
    assert!(game.stores().get(TALKS).is_empty());
}

#[test]
fn the_first_greeting_knows_what_everybody_has() {
    const GREETING: u32 = 0x100;
    let asks = |whom, count| asks(whom, 47, [COIN, 0], count);
    let greets = Topic::new(
        GREETING,
        "GREETING",
        [
            line(GREETING + 1, ERRAND, GOODBYE, &[asks(Whom::Speaker, 21.0)]),
            line(
                GREETING + 2,
                ERRAND,
                GOODBYE,
                &[asks(Whom::Speaker, 20.0), asks(Whom::Player, 1.0)],
            ),
            line(
                GREETING + 3,
                ERRAND,
                GOODBYE,
                &[asks(Whom::Speaker, 20.0), asks(Whom::Player, 0.0)],
            ),
            line(GREETING + 4, ERRAND, GOODBYE, &[]),
        ],
    );
    let records = [
        quest(ERRAND, true),
        RecordSpec::new(b"MISC", COIN),
        healthy(RecordSpec::new(b"NPC_", VISITOR), 100),
        healthy(holder(*b"NPC_", 9, COIN, 20), 50),
    ];
    let others = records
        .into_iter()
        .fold(GroupSpec::top(b"MISC"), GroupSpec::record);
    let smith = placed(SMITH, 9, [1000.0, 1500.0, 300.0]);
    let file = PluginFile::new().group(others).group(topics([greets]));
    let plugins = Plugins::from_files(&[("Base.esm", file.group(world([vec![smith]])))]);

    let speaker = of(SMITH);
    let begins: [(CommandSource, nvsim_game::Command); 2] = [
        (
            players(1).remove(0),
            ActorCommand::from(use_::Command { thing: speaker }).into(),
        ),
        // Nobody has looked at what he has then.
        (
            CommandSource::Lab,
            DialogueCommand::from(start::Command {
                speaker,
                player: None,
                topic: None,
            })
            .into(),
        ),
    ];
    for (source, command) in begins {
        let mut game = Played::start(&plugins, functions());
        game.lab(joins(0, VISITOR, [1000.0, 1400.0, 300.0]));
        game.send(source, command);
        game.ticks(1);
        let talk = game.stores().get(TALKS).get(speaker).unwrap();
        let Now::Saying { line, .. } = &talk.now else {
            panic!("{talk:?}");
        };
        assert_eq!(*line, of(GREETING + 3));
    }
}

#[test]
fn the_world_goes_on_when_the_one_who_leads_a_conversation_leaves() {
    let (mut game, [one, _]) = at_the_smith();
    assert_eq!(uses(&mut game, &one, of(SMITH)), Vec::<String>::new());
    game.ticks(3);
    let before = game.hour();
    game.ticks(3);
    assert_eq!(game.hour(), before);
    game.lab(ActorCommand::from(leave::Command { player: PeerId(0) }));
    game.ticks(2);
    assert!(game.stores().get(TALKS).is_empty());
    assert!(game.hour() > before);
}

#[test]
fn a_thing_that_lies_there_goes_to_the_first_who_takes_it() {
    let (mut game, [one, two]) = at_the_smith();
    let ring = of(LOST);
    assert_eq!(
        uses(&mut game, &one, ring),
        [format!("{ring} is out of reach")]
    );
    for player in [0, 1] {
        moves(
            &mut game,
            player,
            [1600.0, 1400.0 + 50.0 * f32::from(player), 300.0],
        );
    }
    // Both in one tick.
    for source in [&two, &one] {
        let command = use_::Command { thing: ring };
        game.send(source.clone(), ActorCommand::from(command));
    }
    assert_eq!(game.tick(), [format!("{ring} is not in the world")]);
    let has = |player| {
        let held = game.stores().get(HELD).get(game.body(player).unwrap());
        held.map_or(0, |held| held.count_of(&of(RING)))
    };
    assert_eq!([has(0), has(1)], [1, 0]);
}

#[test]
fn a_thing_that_nobody_knows_is_refused_and_a_player_does_only_what_players_do() {
    let (mut game, [one, _]) = at_the_smith();
    moves(&mut game, 0, [700.0, 760.0, 130.0]);
    let mill = of(MILL);
    let refused = uses(&mut game, &one, mill);
    assert_eq!(refused, [format!("there is nothing to do with {mill}")]);

    let place = [0.0; 3];
    let reference = game.body(0).unwrap();
    let smith = of(SMITH);
    let others: [nvsim_game::Command; 4] = [
        joins(3, VISITOR, place).into(),
        ActorCommand::from(leave::Command { player: PeerId(1) }).into(),
        WorldCommand::from(move_::Command {
            reference,
            to: place,
        })
        .into(),
        // It would get around the reach.
        DialogueCommand::from(start::Command {
            speaker: smith,
            player: None,
            topic: None,
        })
        .into(),
    ];
    for command in others {
        let name = format!("{command:?}");
        game.send(one.clone(), command);
        let refused = game.tick();
        assert!(refused[0].ends_with("is missing"), "{name}: {refused:?}");
    }
}
