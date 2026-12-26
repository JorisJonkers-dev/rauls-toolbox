// SPDX-License-Identifier: GPL-3.0-only

//! Forms as values of a mod: what it gets, what it can hand in, and what it hears when there is none.

use nvengine_codemod::News;

use crate::calls::counted;
use crate::made_up::{Running, asks_for_all};

/// What a mod saw that did this when it was told something.
fn does(program: &str) -> Vec<String> {
    let mut running = Running::new(&[(asks_for_all("made-up", ""), program.as_bytes())]);
    let events = [counted(0)];
    running.deliver(&News {
        events: &events,
        ..News::default()
    });
    let saw = running.saw();
    let saw = saw[1..].iter();
    saw.map(|line| line.replace("made-up: ", "")).collect()
}

/// The name is what a mod can keep: it is the same in every load order.
#[test]
fn a_form_has_a_name_and_is_found_by_it() {
    let saw = does("named made up.ESM:10\nname last\nname @17");
    assert_eq!(
        saw,
        [
            "form-named = 00000010",
            "form-name = Made Up.esm:000010",
            "form-name = Made Up.esm:000011",
        ]
    );
}

#[test]
fn a_name_without_a_form_and_a_form_without_a_name_say_why() {
    for (step, why) in [
        (
            "named the lamp",
            "`the lamp` is no name of a form like `Plugin.esp:000801`",
        ),
        (
            "named Other.esp:000010",
            "the plugin `Other.esp` is not loaded",
        ),
        (
            "named Made Up.esm:000099",
            "`Made Up.esm` has no form 000099",
        ),
        // One that was made in play, and numbers that are of no form.
        (
            "name @4278190096",
            "the form FF000010 was made in play, so it has no name",
        ),
        ("name @153", "there is no form with the id 00000099"),
        (
            "name @18446744073709551615",
            "there is no form with the id FFFFFFFFFFFFFFFF",
        ),
    ] {
        assert_eq!(does(step), [format!("refused: {why}")], "{step}");
    }
}
