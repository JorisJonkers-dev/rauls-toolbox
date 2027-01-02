// SPDX-License-Identifier: GPL-3.0-only

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{FormKinds, FormTable};
use nvsim_testkit::{Plugins, id as form_of, schema};

use super::*;
use crate::places::Direction::{Down, Right, Up};
use crate::testing::Screen;
use crate::texts::ENGLISH;

/// The characters of the players, and two who speak.
const ANN: u32 = 0xA1;
const BOB: u32 = 0xA2;
const CAT: u32 = 0xA3;
const SMITH: u32 = 0xB1;
const COOK: u32 = 0xB2;
/// What Smith says at first.
const HELLO: u32 = 0x100;
/// The first topic. Its line has the next number after it.
const TOPIC: u32 = 0x200;

fn of(local: u32) -> FormId {
    form_of(0, local)
}

fn topic(at: u32) -> FormId {
    of(TOPIC + 2 * at)
}

/// A text as a plugin has it: a byte for each letter, and a zero at its end.
fn ended(text: &str) -> Vec<u8> {
    let letters = text.chars().chain(['\0']);
    letters
        .map(|letter| u8::try_from(letter).unwrap())
        .collect()
}

/// The texts of a made-up plugin.
struct Words(FormTable);

impl Words {
    /// These are said at first, and these can be answered.
    fn new(said: &[&str], answers: &[&str]) -> Self {
        let line = |local| {
            let line = RecordSpec::new(b"INFO", local).sub(b"DATA", &[0; 4]);
            line.sub(b"QSTI", &1_u32.to_le_bytes())
        };
        let mut hello = line(HELLO);
        for (number, text) in (1..).zip(said) {
            let mut data = [0; 20];
            data[12] = number;
            hello = hello.sub(b"TRDT", &data).sub(b"NAM1", &ended(text));
        }
        let mut records = vec![hello];
        for (at, text) in (0..).zip(answers) {
            let local = topic(at).local().get();
            records.push(RecordSpec::new(b"DIAL", local).sub(b"FULL", &ended(text)));
            records.push(line(local + 1));
        }
        let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
        let mut kinds = FormKinds::new();
        nvsim_dialogue::forms::register(&mut kinds);
        let (order, loaded) = (plugins.order(), plugins.records());
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) = FormTable::build(&kinds, order, loaded, schema(), open).unwrap();
        assert!(problems.is_empty(), "{problems:?}");
        Self(table)
    }

    fn bridge() -> Self {
        let said = ["The bridge is shut.", "Nobody gets over."];
        Self::new(&said, &["Since when?", "Who shut it?", "Good day."])
    }
}

/// A conversation with the player at this machine in front of it, and rows made by hand.
struct Played<'a> {
    words: &'a Words,
    row: TalkRow,
    votes: Votes,
    speaker: FormId,
    name: String,
    me: FormId,
    players: BTreeMap<FormId, String>,
    seen: Seen,
    now: Duration,
    screen: Screen,
}

impl<'a> Played<'a> {
    /// Smith talks, one of the players leads, and `me` sits here. He says his first line.
    fn new(words: &'a Words, players: &[(u32, &str)], leader: Option<u32>, me: u32) -> Self {
        let players = players
            .iter()
            .map(|(id, name)| (of(*id), (*name).to_owned()));
        Self {
            words,
            row: TalkRow {
                leader: leader.map(of),
                turn: 1,
                is_waiting: false,
                line: Some(of(HELLO)),
                answers: Vec::new(),
                enough: Vec::new(),
            },
            votes: Votes::default(),
            speaker: of(SMITH),
            name: "Smith".to_owned(),
            me: of(me),
            players: players.collect(),
            seen: Seen::default(),
            now: Duration::from_secs(9),
            screen: Screen::with_lists_of(99),
        }
    }

    fn three(words: &'a Words, leader: Option<u32>, me: u32) -> Self {
        let players = [(ANN, "Ann"), (BOB, "Bob"), (CAT, "Cat")];
        Self::new(words, &players, leader, me)
    }

    /// The line is over, and these can be answered.
    fn answers(&mut self, answers: impl IntoIterator<Item = u32>) {
        self.row.turn += 1;
        self.row.line = None;
        self.offers(answers);
    }

    fn offers(&mut self, answers: impl IntoIterator<Item = u32>) {
        let answers = answers.into_iter().map(|at| Answer {
            topic: topic(at),
            line: of(topic(at).local().get() + 1),
        });
        self.row.answers = answers.collect();
    }

    /// The next frame, as the owner of the menu makes it.
    fn frame(&mut self) -> String {
        self.votes.follow(self.speaker, &self.row);
        let talk = Talk {
            speaker: self.speaker,
            name: &self.name,
            row: &self.row,
            votes: &self.votes,
            me: self.me,
            players: &self.players,
            forms: Forms::new(&self.words.0),
        };
        self.seen.follow(&talk, self.now);
        self.screen
            .show(menu(&ENGLISH, &talk, &self.seen, self.now))
    }

    /// A frame when the player has had the time to see it.
    fn sees(&mut self) -> String {
        self.frame();
        self.now += MOMENT;
        self.frame()
    }

    /// A press on the part with the focus.
    fn press(&mut self) -> Option<Wish> {
        one(&self.screen.press())
    }

    fn wish(&self, what: What) -> Wish {
        let (speaker, turn) = (self.speaker, self.row.turn);
        Wish {
            speaker,
            turn,
            what,
        }
    }

    fn votes(&mut self, player: u32, at: u32) {
        let (on, turn) = ((self.speaker, &self.row), self.row.turn);
        assert!(self.votes.vote(on, of(player), turn, topic(at)));
    }
}

fn one(answers: &[UiAnswer]) -> Option<Wish> {
    assert!(answers.len() < 2);
    answers.first().and_then(Wish::of)
}

#[test]
fn a_player_alone_sees_who_speaks_the_line_and_the_answers() {
    let words = Words::bridge();
    let mut played = Played::new(&words, &[(ANN, "Ann")], Some(ANN), ANN);
    // While it is said there are no answers, and a press skips it.
    assert_eq!(
        played.sees(),
        "## Smith\n> [The bridge is shut.\nNobody gets over.]"
    );
    assert_eq!(played.press(), Some(played.wish(What::Skip)));
    // For a moment nothing is said and nothing can be answered. The last line stays, and nothing happens with it.
    played.row.line = None;
    assert!(played.sees().contains("> [The bridge is shut."));
    assert_eq!(played.press(), None);
    played.answers(0..3);
    assert_eq!(
        played.sees(),
        "## Smith\nThe bridge is shut.\nNobody gets over.\n> [Since when?]\n  [Who shut it?]\n  [Good day.]"
    );
    assert!(played.screen.go(&[Down]).starts_with("answer"));
    assert_eq!(played.press(), Some(played.wish(What::Choose(topic(1)))));
    // A step back ends it, and the menu goes when the simulation says so.
    assert_eq!(one(&played.screen.back()), Some(played.wish(What::Stop)));
    assert!(played.frame().contains("> [Who shut it?]"));
}

#[test]
fn who_leads_sees_the_votes_of_the_others() {
    let words = Words::bridge();
    let mut played = Played::three(&words, Some(ANN), ANN);
    assert_eq!(
        played.sees(),
        "## Smith\n> [The bridge is shut.\nNobody gets over.]\nYou lead the conversation.\nBob: listening\n\
         Cat: listening\n  [Leave conversation]    [Menu]"
    );
    assert_eq!(played.press(), Some(played.wish(What::Skip)));
    played.answers(0..3);
    played.votes(BOB, 1);
    assert_eq!(
        played.sees(),
        "## Smith\nThe bridge is shut.\nNobody gets over.\n> [1. Since when?]\n  [2. Who shut it?]\n  [3. Good day.]\n\
         You lead the conversation.\nBob: answer 2\nCat: no vote yet\n  [Leave conversation]    [Menu]\n\nNo votes yet."
    );
    played.votes(CAT, 1);
    played.row.enough = vec![of(CAT)];
    played.screen.go(&[Down]);
    let seen = played.frame();
    assert!(
        seen.contains("Bob: answer 2\nCat: wants to skip\n"),
        "{seen}"
    );
    assert!(seen.ends_with("\n\nVotes: Bob, Cat."), "{seen}");
    // The votes decide nothing.
    assert_eq!(played.press(), Some(played.wish(What::Choose(topic(1)))));
    assert_eq!(played.screen.go(&[Down, Down]), "leave");
    assert_eq!(played.press(), Some(played.wish(What::Stop)));
    assert_eq!(played.screen.go(&[Right]), "pause");
    assert_eq!(played.press(), Some(played.wish(What::Pause)));
}

#[test]
fn for_the_others_a_press_is_a_vote() {
    let words = Words::bridge();
    let mut played = Played::three(&words, Some(ANN), BOB);
    assert_eq!(
        played.sees(),
        "## Smith\n> [The bridge is shut.\nNobody gets over.]\n\
         Ann leads the conversation. Your choice counts as a vote.\nYou: listening\nCat: listening\n\
         \u{20} [Vote to skip]    [Menu]"
    );
    // Only who leads skips a line.
    assert_eq!(played.press(), None);
    played.answers(0..3);
    let seen = played.sees();
    let vote = "Your choice counts as a vote. Ann decides. No votes yet.";
    assert!(seen.ends_with(vote), "{seen}");
    played.screen.go(&[Down]);
    let wish = played.press();
    assert_eq!(wish, Some(played.wish(What::Vote(topic(1)))));
    played.votes(BOB, 1);
    let seen = played.frame();
    assert!(seen.contains("You: answer 2\nCat: no vote yet"), "{seen}");
    assert!(seen.ends_with("Ann decides. Votes: You."), "{seen}");
    // He cannot close it. He can say that he has enough, also with a step back.
    assert_eq!(one(&played.screen.back()), Some(played.wish(What::Enough)));
    assert_eq!(played.screen.go(&[Down, Down]), "leave");
    assert_eq!(played.press(), Some(played.wish(What::Enough)));
    played.row.enough = vec![of(BOB)];
    let seen = played.frame();
    assert!(seen.contains("You: wants to skip"), "{seen}");
    assert!(seen.contains("> [You voted to skip]"), "{seen}");
    assert_eq!(played.press(), None);
}

#[test]
fn without_a_leader_the_first_who_answers_leads() {
    let words = Words::bridge();
    let mut played = Played::three(&words, None, BOB);
    assert!(played.sees().contains("The first player to answer leads."));
    assert_eq!(played.press(), Some(played.wish(What::Skip)));
    played.answers(0..3);
    let seen = played.sees();
    assert!(seen.contains("Ann: listening\nYou: listening"), "{seen}");
    assert_eq!(played.press(), Some(played.wish(What::Choose(topic(0)))));
    assert_eq!(one(&played.screen.back()), Some(played.wish(What::Enough)));
    // Who is alone needs nobody for it.
    let mut played = Played::new(&words, &[(BOB, "Bob")], None, BOB);
    assert!(!played.sees().contains("lead"));
    assert_eq!(one(&played.screen.back()), Some(played.wish(What::Stop)));
}

#[test]
fn a_press_in_the_moment_of_a_change_hits_nothing() {
    let words = Words::bridge();
    let mut played = Played::three(&words, Some(ANN), ANN);
    played.sees();
    // Whoever skips a line twice does not choose the first answer.
    played.answers(0..3);
    let new = played.frame();
    assert_eq!(played.press(), None);
    // Nor does he end what he has not seen yet, and the menu stays.
    assert_eq!(one(&played.screen.back()), None);
    assert_eq!(played.screen.sees(), new);
    played.now += MOMENT.saturating_sub(Duration::from_millis(1));
    // Until it counts it looks no other.
    assert_eq!(played.frame(), new);
    assert_eq!(played.press(), None);
    played.now += Duration::from_millis(1);
    assert_eq!(played.frame(), new);
    let late = played.press().unwrap();
    assert_eq!(late.what, What::Choose(topic(0)));
    // A press that the simulation hears after the change names the turn from before it.
    played.answers(1..3);
    assert!(late.turn < played.row.turn);
    let on = (played.speaker, &played.row);
    let vote = played.votes.vote(on, of(BOB), late.turn, topic(1));
    assert!(!vote, "it is for another turn");
    // Who does not follow the conversation gets a menu in which nothing happens, and never a wrong one.
    played.frame();
    played.now += MOMENT;
    played.seen = Seen::default();
    let talk = Talk {
        speaker: played.speaker,
        name: "",
        row: &played.row,
        votes: &played.votes,
        me: played.me,
        players: &played.players,
        forms: Forms::new(&words.0),
    };
    let menu = menu(&ENGLISH, &talk, &played.seen, played.now);
    assert!(played.screen.show(menu).starts_with("## Unknown"));
    assert_eq!(played.press(), None);
}

#[test]
fn the_mouse_hits_nothing_in_the_moment_of_a_change_either() {
    let words = Words::bridge();
    let mut played = Played::three(&words, Some(ANN), ANN);
    played.answers(0..3);
    played.sees();
    let places = played.screen.places();
    let [first, second] = [0, 1].map(|at| format!("answer {} 2", topic(at)));
    let hit = one(&played.screen.press_at(&second, &places));
    assert_eq!(hit, Some(played.wish(What::Choose(topic(1)))));
    // The first one goes away, and the third one stands where the second one was.
    played.offers(1..3);
    played.frame();
    assert_eq!(played.screen.press_at(&second, &places), []);
    assert_eq!(played.screen.press_at(&first, &places), []);
    // A vote moves nothing, and a press counts at once.
    played.sees();
    let places = played.screen.places();
    played.votes(BOB, 1);
    played.votes(CAT, 2);
    played.frame();
    for (part, before) in &places.parts {
        let after = played.screen.places().parts[part];
        assert_eq!((after.top, after.height), (before.top, before.height));
    }
    let hit = one(&played.screen.press_at(&second, &places));
    assert_eq!(hit, Some(played.wish(What::Choose(topic(1)))));
}

#[test]
fn the_focus_stays_when_a_vote_comes_and_when_an_answer_goes() {
    let words = Words::bridge();
    let mut played = Played::three(&words, Some(ANN), ANN);
    played.answers(0..3);
    played.sees();
    let second = played.screen.go(&[Down]).to_owned();
    for at in [0, 1, 2] {
        played.votes(BOB, at);
        played.frame();
        assert_eq!(played.screen.focus(), second);
        // The others cannot hold up the leader.
        assert_eq!(played.press(), Some(played.wish(What::Choose(topic(1)))));
    }
    // Another answer goes away.
    played.offers([1, 2]);
    assert!(played.frame().contains("> [1. Who shut it?]"));
    assert_eq!(played.screen.focus(), second);
    // The one with the focus does. The one in its place has it now, and a press on what is gone does nothing.
    played.offers([2]);
    assert!(played.frame().contains("> [1. Good day.]"));
    assert_eq!(played.press(), None);
    played.sees();
    assert_eq!(played.press(), Some(played.wish(What::Choose(topic(2)))));
}

#[test]
fn twenty_answers_and_long_texts_are_reached_and_read_on_a_very_small_screen() {
    let long = "It is a very long word. ".repeat(3);
    let lines: Vec<_> = (1..=30).map(|at| format!("Line {at} of it.")).collect();
    let lines = lines.join("\n");
    let mut answers: Vec<_> = (1..=20).map(|at| format!("Answer {at}. {long}")).collect();
    // One is higher than the screen.
    answers[6] = lines.replace("Line", "Part");
    let answers: Vec<_> = answers.iter().map(String::as_str).collect();
    let words = Words::new(&[&lines, "The end."], &answers);
    let name = "Smith of the long and winding river ".repeat(20);
    let long_names = [(ANN, name.as_str()), (BOB, &name), (CAT, &name)];
    let alone = &long_names[..1];
    let everyone = [
        (&long_names[..], Some(ANN), ANN),
        (&long_names[..], Some(ANN), BOB),
        (&long_names[..], None, CAT),
        (alone, Some(ANN), ANN),
    ];
    for (players, leader, me) in everyone {
        for height in [2, 5, 40] {
            let mut played = Played::new(&words, players, leader, me);
            played.name.clone_from(&name);
            played.screen = Screen::with_lists_of(height);
            // A new line is seen from its start.
            let seen = played.sees();
            assert!(height == 2 || seen.contains("Line 1 of it."), "{seen}");
            played.screen.clone().reaches_everything();
            played.screen.clone().reads_everything();
            played.answers(0..20);
            assert!(played.sees().contains("Answer 1."));
            let usable = played.screen.usable().len();
            assert_eq!(usable, if players.len() == 1 { 20 } else { 22 });
            played.screen.clone().reaches_everything();
            played.screen.clone().reads_everything();
            // No name fills the screen.
            let mut lines = played.screen.lines().into_iter();
            let names = lines.find(|line| line.contains("Smith of")).unwrap();
            assert!(names.chars().count() < 50, "{names}");
        }
    }
}

#[test]
fn whoever_looks_elsewhere_finds_the_way_back_to_the_answers() {
    let lines = ["Another line."; 9].join("\n");
    let words = Words::new(&[&lines], &["Yes.", "No."]);
    let mut played = Played::three(&words, Some(ANN), BOB);
    played.screen = Screen::with_lists_of(4);
    played.sees();
    assert_eq!(played.screen.go(&[Down; 9]), "leave");
    played.answers(0..2);
    // The focus stays, and the new list begins at its start, where none of the answers is seen.
    assert!(!played.sees().contains("Yes."));
    assert_eq!(played.screen.focus(), "leave");
    assert!(played.screen.go(&[Up]).starts_with("answer"));
    assert!(played.sees().contains("> [1. Yes.]"));
}

#[test]
fn a_text_that_is_missing_or_far_too_long_does_not_take_the_menu_away() {
    let endless = "\u{e4}b ".repeat(4_000);
    let words = Words::new(&[&endless, " "], &[&endless, "", "Yes."]);
    let mut played = Played::new(&words, &[(ANN, "Ann")], Some(ANN), ANN);
    played.name = " \n".to_owned();
    let seen = played.sees();
    let start = seen.chars().take(30).collect::<String>();
    assert!(
        start.starts_with("## Unknown\n> [\u{e4}b \u{e4}b"),
        "{start}"
    );
    // The same topic twice is one answer, and one without a text can be chosen like the others.
    played.answers([0, 1, 0, 1, 2]);
    let seen = played.sees();
    assert!(
        seen.ends_with("\u{2026}]\n  [\u{2026}]\n  [Yes.]"),
        "{seen}"
    );
    // An answer whose forms are gone.
    played.answers([7]);
    assert!(played.sees().ends_with("> [\u{2026}]"));
    assert_eq!(played.press(), Some(played.wish(What::Choose(topic(7)))));
}

#[test]
fn the_next_conversation_begins_without_the_last_one() {
    let words = Words::bridge();
    let mut played = Played::three(&words, Some(ANN), ANN);
    played.answers(0..3);
    played.sees();
    let old = played.press().unwrap();
    // With the same person it begins at the first turn again, and with another one in a turn that was there too.
    played.row.turn = 1;
    assert!(!played.sees().contains("The bridge"));
    played.answers(0..3);
    played.speaker = of(COOK);
    let seen = played.sees();
    assert!(!seen.contains("The bridge"), "{seen}");
    let new = played.press().unwrap();
    assert_eq!((old.turn, old.what), (new.turn, new.what));
    assert_ne!(old.speaker, new.speaker);
}

#[test]
fn a_leader_whom_nobody_knows_leads_all_the_same() {
    let words = Words::bridge();
    // His connection is gone, and this player is the only one who is here.
    let mut played = Played::new(&words, &[(BOB, "Bob")], Some(ANN), BOB);
    let seen = played.sees();
    assert!(seen.contains("Unknown leads the conversation."), "{seen}");
    assert_eq!(one(&played.screen.back()), Some(played.wish(What::Enough)));
}

#[test]
fn only_what_was_done_with_a_conversation_is_a_wish() {
    let wish = Wish {
        speaker: of(SMITH),
        turn: u32::MAX,
        what: What::Vote(FormId::MAX),
    };
    let answer = UiAnswer {
        owner: Owner::Engine,
        player: crate::PlayerId(1),
        menu: id(),
        did: Did::Used {
            node: "answer".into(),
            action: wish.action(),
            value: None,
        },
    };
    assert_eq!(Wish::of(&answer), Some(wish));
    // A menu of a mod can have the same name and the same actions.
    let owner = Owner::Mod("bells".parse().unwrap());
    let of_mod = UiAnswer {
        owner,
        ..answer.clone()
    };
    assert_eq!(Wish::of(&of_mod), None);
    let elsewhere = UiAnswer {
        menu: "settings".into(),
        ..answer.clone()
    };
    assert_eq!(Wish::of(&elsewhere), None);
    let closed = UiAnswer {
        did: Did::Closed,
        ..answer
    };
    assert_eq!(Wish::of(&closed), None);
}
