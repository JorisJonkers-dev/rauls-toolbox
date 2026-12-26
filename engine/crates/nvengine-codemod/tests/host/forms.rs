// SPDX-License-Identifier: GPL-3.0-only

//! Forms as values of a mod: what it gets, what it can hand in, and what it hears when there is none.

use nvengine_codemod::{Happened, HookId, News};
use nvsim_core::EventRecord;
use nvsim_script::Value;

use crate::calls::{counted, sent};
use crate::data::{Game, Start, VALUES, keeps};
use crate::made_up::{Doubles, Files, Running, SetCount, asks_for_all, form, id, notes};

const NONE: Value = Value::Form(None);

fn some(number: u64) -> Value {
    Value::Form(Some(form(number)))
}

/// A function of a mod that takes a form and gives one.
const TWIN: &str = "[[function]]\nname = \"Twin\"\nsummary = \"\"\nreturns = \"form\"\n\
                    params = [{ name = \"of\", type = \"form\" }]\n";

fn running(program: &str) -> Running {
    Running::new(&[(asks_for_all("made-up", TWIN), program.as_bytes())])
}

/// Something happened to a form.
fn event(about: u64) -> EventRecord<Happened> {
    let mut event = counted(0);
    event.event.about = Some(form(about));
    event.event.values = vec![some(about)];
    event
}

/// What a mod saw that did this when it was told something, and what it sent. Whatever it does here
/// is no failure.
fn does(program: &str) -> (Vec<String>, Vec<nvsim_core::CommandEnvelope<SetCount>>) {
    let mut running = running(program);
    // The form of the event is gone by now, and the mod hears of it as of any other.
    let turn = running.deliver(&News {
        events: &[event(0x99)],
        ..News::default()
    });
    assert_eq!(notes(&turn), [""; 0]);
    let mut saw = running.saw().into_iter();
    let told = "made-up: tick 1; event [Form(Some(FormId(153)))]";
    assert_eq!(saw.next().as_deref(), Some(told));
    let saw = saw.map(|line| line.replace("made-up: ", ""));
    (saw.collect(), turn.commands)
}

#[test]
fn a_form_comes_out_of_one_row_and_goes_into_another() {
    let (saw, sent_) = does("call FormAfter @16\ncall SetFormCount last 3\ncall FormAfter @17");
    assert_eq!(
        saw,
        [
            "FormAfter = Form(Some(FormId(17)))",
            "SetFormCount = ticket 1",
            "FormAfter = Form(None)",
        ]
    );
    assert_eq!(sent_, [sent("made-up", 1, 2, 17, 3)]);
}

/// Where a row can do without a form, `nothing` is as good as leaving it out.
#[test]
fn a_mod_says_nothing_for_no_form() {
    let (saw, _) = does("call FormAfter\ncall FormAfter nothing");
    assert_eq!(saw, ["FormAfter = Form(Some(FormId(16)))"; 2]);
}

/// The mod cannot tell whether a form is gone or never was, and nobody else has to. One rule holds for
/// both, and the mod goes on.
#[test]
fn a_form_that_is_not_there_is_refused_with_a_reason_and_the_mod_goes_on() {
    for (number, shown) in [
        ("153", "00000099"),
        // Of the place of a plugin that is not loaded.
        ("33554448", "02000010"),
        // Larger than any id.
        ("18446744073709551615", "FFFFFFFFFFFFFFFF"),
    ] {
        let (saw, sent_) = does(&format!(
            "call FormAfter @{number}\ncall SetFormCount @{number} 1\ncall SetFormCount @16 1"
        ));
        let refused = format!("refused: there is no form with the id {shown}");
        assert_eq!(saw, [&*refused, &*refused, "SetFormCount = ticket 1"]);
        assert_eq!(sent_, [sent("made-up", 1, 2, 16, 1)]);
    }
}

/// A number is no form, so a mod cannot make one up by accident. A row that needs a form gets one.
#[test]
fn a_number_a_name_and_nothing_are_refused_where_a_form_is_needed() {
    let (saw, _) =
        does("call SetFormCount 16 1\ncall SetFormCount lamp 1\ncall SetFormCount nothing 1");
    let refused = |found| format!("refused: `SetFormCount`: `which` is Form, not {found}");
    assert_eq!(saw, ["Int", "Text", "Nothing"].map(refused));
}

/// Calls the function of a mod with this program for a script, and gives what the script got and what
/// the log says.
fn twin(program: &str, of: Value) -> (Value, Vec<String>) {
    let mut running = running(&format!("[Twin]\n{program}"));
    let mut functions = running.host.functions();
    let (twin, _) = functions
        .find(|(_, row)| row.name == "made-up:Twin")
        .unwrap();
    drop(functions);
    let gave = running.host.call_function(&mut Doubles, twin, &[of]);
    let turn = running.deliver(&News::default());
    (gave.unwrap(), notes(&turn))
}

#[test]
fn a_function_takes_a_form_and_gives_one() {
    let quiet = Vec::<String>::new();
    let next = twin("call FormAfter input\ngive last", some(16));
    assert_eq!(next, (some(17), quiet.clone()));
    assert_eq!(twin("give nothing", some(16)), (NONE, quiet.clone()));
    assert_eq!(twin("give input", NONE), (NONE, quiet.clone()));
    // What it was given it can give back, also when that is gone by now.
    assert_eq!(twin("give input", some(0x99)), (some(0x99), quiet));
}

#[test]
fn a_function_that_gives_a_form_that_is_not_there_has_failed() {
    for (gives, why) in [
        ("@153", "there is no form with the id 00000099"),
        (
            "@18446744073709551615",
            "there is no form with the id FFFFFFFFFFFFFFFF",
        ),
        ("16", "a value is Int and should be Form"),
    ] {
        let (gave, notes) = twin(&format!("give {gives}"), some(16));
        assert_eq!(gave, NONE);
        let [note] = &notes[..] else {
            panic!("{notes:?}");
        };
        assert!(note.contains(why), "{note}");
    }
}

/// Between two mods the rules are those between a mod and the engine.
#[test]
fn a_form_goes_from_one_mod_to_another() {
    let library = b"[Twin]\ncall FormAfter input\ngive last";
    let user = b"call library:Twin @16\ncall library:Twin @153";
    let depends = format!("{TWIN}[depends]\nlibrary = \"1.0\"\n");
    let mut running = Running::new(&[
        (asks_for_all("library", TWIN), library),
        (asks_for_all("user", &depends), user),
    ]);
    running.deliver(&News {
        events: &[event(16)],
        ..News::default()
    });
    let saw = running.saw().into_iter();
    let saw: Vec<_> = saw.filter(|line| !line.contains(": tick")).collect();
    assert_eq!(
        saw,
        [
            "library: FormAfter = Form(Some(FormId(17)))",
            "user: library:Twin = Form(Some(FormId(17)))",
            "user: refused: there is no form with the id 00000099",
        ]
    );
}

#[test]
fn a_hook_can_change_a_form_into_another_or_into_none() {
    let hook = |program: &str| {
        let mut running = running(&format!("[hook]\n{program}"));
        let result = running.host.run_hook(&mut Doubles, HookId(0), some(0x99));
        (result.value, result.failed)
    };
    assert_eq!(hook("give @16"), (some(16), vec![]));
    assert_eq!(hook("give nothing"), (NONE, vec![]));
    assert_eq!(hook("give input"), (some(0x99), vec![]));
    // The rule goes on with its own value.
    assert_eq!(hook("give @152"), (some(0x99), vec![id("made-up")]));
}

/// The name is what a mod can keep: it is the same in every load order.
#[test]
fn a_form_has_a_name_and_is_found_by_it() {
    let (saw, _) = does("named made up.ESM:10\nname last\nname @17\nnamed last");
    assert_eq!(
        saw,
        [
            "form-named = 00000010",
            "form-name = Made Up.esm:000010",
            "form-name = Made Up.esm:000011",
            "form-named = 00000011",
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
        assert_eq!(does(step).0, [format!("refused: {why}")], "{step}");
    }
}

/// A mod asks for a name as often as it may call the engine, which is four times here.
#[test]
fn asking_for_a_name_counts_as_a_call() {
    for step in ["named Made Up.esm:000010", "name @16"] {
        let mut running = running(&[step; 5].join("\n"));
        let turn = running.deliver(&News {
            events: &[event(16)],
            ..News::default()
        });
        let over = "[made-up] the events: the mod went over its budget: it called the host more \
                    than 4 times";
        assert_eq!(notes(&turn), [over], "{step}");
    }
}

/// The number of a form changes with the load order. Neither the name that a mod keeps nor what it
/// keeps for the form does, and both wait for a plugin that is not loaded.
#[test]
fn what_a_mod_keeps_of_a_form_survives_another_load_order() {
    let program = "[Keep]\nnamed Lamps.esp:000010\ncall SetModDataText mood calm last\n\
                   name last\ncall SetModDataText words last\n\
                   [Read]\ncall ModDataText words\nnamed last\ncall ModDataText mood last";
    let profile: [Files<'_>; 1] = [(keeps("made-up", 1, VALUES, ""), program.as_bytes())];
    let on = |plugins, save: Option<&[u8]>, call: &str| {
        let mut game = Game::start(&Start {
            plugins,
            ..Start::of(&profile)
        });
        if let Some(save) = save {
            game.load(save);
        }
        assert_eq!(game.open(&[]), []);
        game.tick(&[]);
        game.saw();
        game.tick(&[(call, Value::Int(0))]);
        let saw = game.saw();
        game.tick(&[]);
        (saw, game.save())
    };
    let words = "made-up: ModDataText = Text(\"Lamps.esp:000010\")";
    let (_, first) = on(&["Base.esm", "Lamps.esp"], None, "made-up:Keep");
    let (saw, _) = on(
        &["Base.esm", "Other.esp", "Lamps.esp"],
        Some(&first),
        "made-up:Read",
    );
    let found = [
        words,
        "made-up: form-named = 02000010",
        "made-up: ModDataText = Text(\"calm\")",
    ];
    assert_eq!(saw, found);

    let (saw, without) = on(&["Base.esm"], Some(&first), "made-up:Read");
    let gone = "made-up: refused: the plugin `Lamps.esp` is not loaded";
    assert_eq!(saw[..2], [words, gone]);
    let (saw, _) = on(&["Lamps.esp", "Base.esm"], Some(&without), "made-up:Read");
    assert_eq!(
        (&*saw[1], &*saw[2]),
        ("made-up: form-named = 00000010", found[2])
    );
}
