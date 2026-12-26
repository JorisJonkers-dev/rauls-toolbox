// SPDX-License-Identifier: GPL-3.0-only

//! A mod that was built for version 0.4 of the interface, which had no value for a form, runs as it did.

use nvengine_codemod::{HookId, News};
use nvsim_script::Value;

use crate::calls::{counted, sent};
use crate::data::{Game, Start, VALUES, keeps};
use crate::made_up::{Doubles, Running, asks_for_all, for_0_4, form, id, notes};

#[test]
fn an_older_mod_calls_answers_and_is_told_as_before() {
    let program = "call CountOf 21\ncall SetCount 21 last\nlog hello\n\
                   [Half]\ngive 2.5\n[hook]\ngive 0.5";
    let manifest = for_0_4(&asks_for_all("older", ""));
    let mut running = Running::new(&[(manifest, program.as_bytes())]);
    assert_eq!(running.function("older:Half", 5.0), Ok(Value::Float(2.5)));
    assert_eq!(running.hook(1.0).value, Value::Float(0.5));
    let turn = running.deliver(&News {
        events: &[counted(4)],
        ..News::default()
    });
    assert_eq!(
        running.saw(),
        [
            "older: tick 1; event [Int(4)]",
            "older: CountOf = Int(42)",
            "older: SetCount = ticket 1",
        ]
    );
    assert_eq!(turn.commands, [sent("older", 1, 2, 21, 42)]);
    assert_eq!(notes(&turn), ["[older] hello"]);
}

/// It gets nothing in the place of a form, and has no way to hand one in.
#[test]
fn an_older_mod_has_no_forms() {
    let program = "call FormAfter\ncall FormAfter last\ncall SetFormCount 16 1\n\
                   [hook]\ngive input";
    let manifest = for_0_4(&asks_for_all("older", ""));
    let mut running = Running::new(&[(manifest, program.as_bytes())]);
    let lamp = Value::Form(Some(form(16)));
    let hook = running.host.run_hook(&mut Doubles, HookId(0), lamp.clone());
    assert_eq!((hook.value, hook.failed), (lamp, vec![id("older")]));
    running.deliver(&News {
        events: &[counted(0)],
        ..News::default()
    });
    assert_eq!(
        running.saw()[1..],
        [
            "older: FormAfter = Form(Some(FormId(16)))",
            "older: refused: `FormAfter`: `which` is Form, not Nothing",
            "older: refused: `SetFormCount`: `which` is Form, not Int",
        ]
    );
}

/// Only for its data it names a form, by the number.
#[test]
fn an_older_mod_keeps_data_about_the_number_of_a_form() {
    let program = "[Keep]\ncall SetModDataText mood calm 16\ncall SetModDataText mood calm 153\n\
                   [Read]\ncall ModDataText mood 16\ncall ModDataText mood -1\ncall HasModData mood 153\n\
                   call HasModData mood 9007199254740992";
    let manifest = for_0_4(&keeps("older", 1, VALUES, ""));
    let mut game = Game::new(&[(manifest, program.as_bytes())]);
    game.tick(&[("older:Keep", Value::Int(0))]);
    game.tick(&[]);
    // Only the simulation looks whether there is such a form.
    assert_eq!(
        game.saw(),
        [
            "older: SetModDataText = ticket 2",
            "older: SetModDataText = ticket 3",
            "older: tick 3; ticket 2 applied in 3; ticket 3 refused, there is no form with the id \
             00000099",
        ]
    );
    game.tick(&[("older:Read", Value::Int(0))]);
    let read = [
        "older: ModDataText = Text(\"calm\")",
        "older: refused: this number is of no form",
        "older: HasModData = Int(0)",
        "older: refused: this number is of no form",
    ];
    assert_eq!(game.saw(), read);

    // Its next version, which is built with forms, goes on with the same data.
    let newer = "[Read]\ncall ModDataText mood @16";
    let mut next = Game::start(&Start::of(&[(
        keeps("older", 1, VALUES, ""),
        newer.as_bytes(),
    )]));
    next.load(&game.save());
    assert_eq!(next.open(&[]), []);
    next.tick(&[("older:Read", Value::Int(0))]);
    assert_eq!(next.saw()[0], read[0]);
}
