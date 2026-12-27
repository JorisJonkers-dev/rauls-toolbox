// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::names::State;

fn count_of(mods: Vec<Calls>, known: &Known) -> Count {
    let mut tally = Tally::default();
    for calls in mods {
        tally.add_mod(calls);
    }
    tally.count(known)
}

fn called<'c>(count: &'c Count, name: &str) -> &'c Called {
    let mut functions = count.functions.iter();
    functions
        .find(|function| function.name == name)
        .unwrap_or_else(|| panic!("`{name}` is not called"))
}

/// The name, its number, and by how many mods and how often it is called.
fn rows(count: &Count) -> Vec<(&str, Option<u16>, u64, u64)> {
    let functions = count.functions.iter();
    functions
        .map(|one| (&*one.name, one.number, one.uses.mods, one.uses.calls))
        .collect()
}

#[test]
fn a_text_that_fits_its_bytes_gives_the_number_of_every_name() {
    let count = count_of(vec![calls_of(&[(PLAIN, &plain())])], &known());
    assert_eq!(
        rows(&count),
        [
            ("MadeUpAsk", Some(ASK), 1, 3),
            ("MadeUpGive", Some(GIVE), 1, 2)
        ]
    );
    assert_eq!(count.of_the_mods.fitting, 1);
    assert_eq!(called(&count, "MadeUpAsk").seen, 1);
    assert_eq!((&*count.unnamed, &*count.unpaired), (&[][..], &[][..]));
    // How far they are comes from the rows and the list.
    assert_eq!(called(&count, "MadeUpAsk").state, State::Body);
    assert_eq!(called(&count, "MadeUpGive").state, State::NoRow);
    assert_eq!(
        called(&count, "MadeUpGive").family.as_deref(),
        Some("first")
    );
}

#[test]
fn a_script_without_a_fitting_text_is_counted_by_the_pairs_of_the_others() {
    let bytes = assemble(&plain());
    let mut without = Calls::default();
    for text in [None, Some("\0"), Some("scn SomethingElse")] {
        let script = Script {
            bytes: &bytes,
            text,
            variables: &[],
        };
        without.script(&script, &known(), inside);
    }
    let count = count_of(vec![calls_of(&[(PLAIN, &plain())]), without], &known());
    assert_eq!(
        rows(&count),
        [
            ("MadeUpAsk", Some(ASK), 2, 12),
            ("MadeUpGive", Some(GIVE), 2, 8)
        ]
    );
    assert_eq!(count.of_the_mods.without_text, 2);
    assert_eq!(count.unnamed, []);
}

#[test]
fn a_hundred_calls_of_one_mod_and_one_of_another_are_two_mods() {
    let line = |times: usize| {
        let text = "MadeUpMove\n".repeat(times);
        let ins: Vec<Ins> = (0..times).map(|_| Ins::Call(None, MOVE, None)).collect();
        calls_of(&[(&text, &ins)])
    };
    let mut tally = Tally::default();
    // The parts of a mod are one mod.
    let mut first = line(60);
    first.merge(line(40));
    tally.add_mod(first);
    tally.add_mod(line(1));
    tally.add_game(line(7));
    let count = tally.count(&known());
    let uses = Uses {
        mods: 2,
        calls: 101,
        in_the_game: 7,
    };
    assert_eq!(called(&count, "MadeUpMove").uses, uses);
    assert_eq!(count.mods, 2);
}

#[test]
fn a_damaged_script_costs_its_own_count_and_nothing_else() {
    let known = known();
    let whole = assemble(&plain());
    let mut calls = calls_of(&[(PLAIN, &plain())]);
    for end in [whole.len() - 1, 9] {
        let script = Script {
            bytes: &whole[..end],
            text: Some(PLAIN),
            variables: &[],
        };
        calls.script(&script, &known, inside);
    }
    let count = count_of(vec![calls], &known);
    assert_eq!((count.of_the_mods.all, count.of_the_mods.damaged), (3, 2));
    assert_eq!(called(&count, "MadeUpAsk").uses.calls, 3);
    assert_eq!(count.unnamed, []);
}

/// The extended script with one more statement.
fn another() -> (String, Vec<Ins>) {
    let mut ins = extended_calls();
    ins.insert(2, Ins::Return);
    (EXTENDED.replace("GameMode\n", "GameMode\n  return\n"), ins)
}

#[test]
fn calls_inside_arguments_are_paired_when_two_scripts_agree() {
    let script = (EXTENDED, &*extended_calls());
    let one = count_of(vec![calls_of(&[script])], &known());
    // The short form of `Let` has its number and no name in the text.
    assert_eq!(
        rows(&one),
        [
            ("Let", Some(LET), 1, 2),
            ("MadeUpFirst", None, 1, 2),
            ("MadeUpSize", None, 1, 2),
            ("Eval", Some(EVAL), 1, 1),
        ]
    );
    let doubts = one.unpaired.iter().map(|one| (&*one.name, one.doubt));
    assert_eq!(
        doubts.collect::<Vec<_>>(),
        [
            ("MadeUpFirst", Doubt::SeenOnce),
            ("MadeUpSize", Doubt::SeenOnce)
        ]
    );
    assert_eq!(
        (one.of_the_mods.extended, one.of_the_mods.extended_fitting),
        (1, 1)
    );

    // A copy of the script says nothing new.
    let copies = count_of(vec![calls_of(&[script]), calls_of(&[script])], &known());
    assert_eq!(copies.unpaired, one.unpaired);

    let (text, ins) = another();
    let two = count_of(vec![calls_of(&[script, (&text, &ins)])], &known());
    assert_eq!(called(&two, "MadeUpFirst").number, Some(FIRST));
    assert_eq!(called(&two, "MadeUpSize").number, Some(SIZE));
    assert_eq!(two.unpaired, []);
}

#[test]
fn a_copy_of_a_script_is_no_second_one_that_has_the_pair() {
    let plain = plain();
    let give = ("MadeUpGive", &[Ins::Call(None, GIVE, None)][..]);
    let of = |mods| {
        let count = count_of(mods, &known());
        let give = called(&count, "MadeUpGive");
        (give.uses.mods, give.uses.calls, give.seen)
    };
    let one = calls_of(&[(PLAIN, &plain)]);
    assert_eq!(of(vec![one.clone(), one.clone()]), (2, 4, 1));
    assert_eq!(
        of(vec![calls_of(&[(PLAIN, &plain), (PLAIN, &plain)])]),
        (1, 4, 1)
    );
    assert_eq!(of(vec![one, calls_of(&[give])]), (2, 3, 2));
}

#[test]
fn a_call_with_more_words_than_the_bytes_have_is_paired_when_two_scripts_agree() {
    let give = |text| (text, &[Ins::Call(None, GIVE, None), Ins::Return][..]);
    let more = give("MadeUpGive CoinOfTheOwner 5\nreturn");
    let one = count_of(vec![calls_of(&[more])], &known());
    assert_eq!(one.unpaired[0].doubt, Doubt::SeenOnce);
    assert_eq!((one.functions.len(), one.unnamed[0].number), (0, GIVE));
    assert_eq!(
        (one.of_the_mods.fitting, one.of_the_mods.fitting_with_more),
        (1, 1)
    );

    let other = ("MadeUpGive == 1", &[Ins::Call(None, GIVE, None)][..]);
    let two = count_of(vec![calls_of(&[more, other])], &known());
    assert_eq!(rows(&two), [("MadeUpGive", Some(GIVE), 1, 2)]);
    assert_eq!(called(&two, "MadeUpGive").seen, 2);
    assert_eq!((&*two.unpaired, two.contradicting), (&[][..], 0));

    // A text that fits whole says that the function has another name.
    let whole = give("MadeUpAsk\nreturn");
    let three = count_of(vec![calls_of(&[more, other, whole])], &known());
    assert_eq!(rows(&three), [("MadeUpAsk", Some(GIVE), 1, 3)]);
    assert_eq!(three.contradicting, 2);
}

#[test]
fn calls_inside_arguments_do_not_speak_against_a_whole_statement() {
    let inner = (EXTENDED, &*extended_calls());
    // Here the function has another number, and the whole statement was compared.
    let plain = ("MadeUpSize", &[Ins::Call(None, 0x1444, None)][..]);
    let (text, ins) = another();
    let scripts = [inner, (&text, &ins), plain];
    let count = count_of(vec![calls_of(&scripts)], &known());
    assert_eq!(called(&count, "MadeUpSize").number, Some(0x1444));
    // Of the statement with both calls neither is believed. The other one is not touched.
    assert_eq!(called(&count, "MadeUpFirst").number, Some(FIRST));
    assert_eq!(count.contradicting, 4);
    assert_eq!(count.unpaired, []);
}

#[test]
fn a_nameless_function_belongs_to_the_statement_that_it_stands_in() {
    let text = "MadeUpHandler \"on\" (Begin Function { int much }
        if much
          who.MadeUpGive CoinOfTheOwner much
        endif
      end) 4
      MadeUpMove";
    let ins = [
        Ins::Call(None, HANDLER, Some(extended(&[], "on"))),
        Ins::Call(None, MOVE, None),
    ];
    let count = count_of(vec![calls_of(&[(text, &ins)])], &known());
    assert_eq!(
        rows(&count),
        [
            ("MadeUpGive", None, 1, 1),
            ("MadeUpHandler", Some(HANDLER), 1, 1),
            ("MadeUpMove", Some(MOVE), 1, 1),
        ]
    );
}

/// The names with their numbers, what is known, and what is doubted of which name.
type Case<'c> = (&'c [(&'static str, u16)], &'c Known, &'c [(&'c str, Doubt)]);

#[test]
fn a_pair_that_anything_speaks_against_is_told_and_not_made() {
    fn one(name: &'static str, number: u16) -> Calls {
        calls_of(&[(name, &[Ins::Call(None, number, None)])])
    }
    let twice = "opcode = 0x1003\nopcode_source = \"observation:made-up\"";
    let of_a_row = known_with(&format!("{ROWS}{twice}\n"), Game::NewVegas);
    let cases: [Case<'_>; 5] = [
        (
            &[("MadeUpGive", GIVE), ("MadeUpGive", 0x1009)],
            &known(),
            &[("MadeUpGive", Doubt::TwoNumbers)],
        ),
        (
            &[("MadeUpGive", GIVE), ("ShortGive", GIVE)],
            &known(),
            &[
                ("MadeUpGive", Doubt::TwoNames),
                ("ShortGive", Doubt::TwoNames),
            ],
        ),
        // The number is one of the extender, and the function one of the game.
        (
            &[("MadeUpGive", LET)],
            &known(),
            &[("MadeUpGive", Doubt::AnotherOrigin)],
        ),
        // The row says another number.
        (
            &[("MadeUpMove", GIVE)],
            &of_a_row,
            &[("MadeUpMove", Doubt::TwoNumbers)],
        ),
        // Two names of one row are one function.
        (&[("MadeUpAsk", ASK), ("mua", ASK)], &known(), &[]),
    ];
    for (pairs, known, doubts) in cases {
        let mods = pairs.iter().map(|(name, number)| one(name, *number));
        let count = count_of(mods.collect(), known);
        let told = count.unpaired.iter().map(|one| (&*one.name, one.doubt));
        assert_eq!(told.collect::<Vec<_>>(), doubts);
        for function in &count.functions {
            assert_eq!(
                function.number.is_none(),
                !doubts.is_empty(),
                "{function:?}"
            );
        }
    }
}

#[test]
fn the_ranges_of_new_vegas_say_nothing_about_fallout_3() {
    let known = known_with(ROWS, Game::Fallout3);
    let calls = calls_of(&[("MadeUpGive", &[Ins::Call(None, LET, None)])]);
    let count = count_of(vec![calls], &known);
    assert_eq!(called(&count, "MadeUpGive").number, Some(LET));
    assert_eq!(known.owner(LET), None);
}

#[test]
fn a_function_of_a_row_with_a_number_is_named_without_any_text() {
    let twice = "opcode = 0x1003\nopcode_source = \"observation:made-up\"";
    let known = known_with(&format!("{ROWS}{twice}\n"), Game::NewVegas);
    let mut calls = Calls::default();
    let script = Script {
        bytes: &assemble(&[Ins::Call(None, MOVE, None)]),
        text: None,
        variables: &[],
    };
    calls.script(&script, &known, inside);
    let count = count_of(vec![calls], &known);
    assert_eq!(rows(&count), [("MadeUpMove", Some(MOVE), 1, 1)]);
    assert_eq!(called(&count, "MadeUpMove").seen, 0);
}

#[test]
fn conditions_count_by_their_documented_numbers() {
    let mut calls = calls_of(&[(
        "GetDistance who",
        &[Ins::Call(
            None,
            0x1001,
            Some(arg::block(&[arg::reference(1)])),
        )],
    )]);
    for number in [1, 1, 9999] {
        calls.condition(number);
    }
    let count = count_of(vec![calls], &known());
    assert_eq!(rows(&count), [("GetDistance", Some(0x1001), 1, 3)]);
    assert_eq!(count.unnamed.len(), 1);
    assert!(count.unnamed[0].of_a_condition);
    assert_eq!(
        (count.unnamed[0].number, count.unnamed[0].owner),
        (9999, None)
    );
    assert_eq!(count.others, [3, 0]);
    // The compiled number is that of the condition and 0x1000 more.
    assert_eq!(count.like_in_conditions, [1, 0]);
}

#[test]
fn nothing_that_is_written_has_a_word_of_a_script() {
    let known = known();
    let mut calls = calls_of(&[
        (PLAIN, &plain()),
        (EXTENDED, &extended_calls()),
        (&PLAIN.replace("return", "PlayTheTuneOfTheOwner"), &plain()),
    ]);
    calls.text("call FunctionOfTheOwner \"line of the owner\"", &known);
    let mut tally = Tally::default();
    tally.add_mod(calls.clone());
    tally.add_game(calls.clone());
    let count = tally.count(&known);
    let written = [
        count.page(&known),
        count.lines(),
        format!("{count:?} {calls:?} {tally:?}"),
    ];
    for text in written {
        let text = text.to_lowercase();
        assert!(
            text.contains("madeupgive") || text.starts_with("calls"),
            "{text}"
        );
        for word in ["oftheowner", "owner\"", "a;b", "player", "gamemode"] {
            assert!(!text.contains(word), "`{word}` is in\n{text}");
        }
    }
}

#[test]
fn the_page_puts_the_family_first_whose_missing_functions_most_mods_call() {
    let give = || {
        calls_of(&[(
            "MadeUpGive\nMadeUpAsk",
            &[Ins::Call(None, GIVE, None), Ins::Call(None, ASK, None)],
        )])
    };
    let known = known();
    let page = count_of(vec![give(), give()], &known).page(&known);
    let families = page.find("What comes first | 2 | 1 | 1").expect(&page);
    // The other family is called too, and its function has a body.
    let second = page.find("What comes second | 0 | 1 | 0").expect(&page);
    assert!(families < second);
    // Both mods have the same script, so one script has the pair.
    assert!(page.contains("| `MadeUpGive` | 2 | 2 | 0 | 0x1002 | 1 | no row | What comes first |"));
}
