// SPDX-License-Identifier: GPL-3.0-only

//! What a person reads about a script that is wrong.

use nvdata_script::decode::MAX_NESTING;
use nvdata_script::ir::Stmt;
use nvdata_script::unit::ScriptKind;
use nvdata_script::{Catalogue, Names};
use proptest::prelude::*;

use super::made_up::*;
use crate::{Compiler, MAX_TEXT, NoForms, NoNumbers, Shape, What};

/// The problems of one line in a script with the variables `a` (an int), `f` (a float) and `r` (a ref).
fn wrong(line: &str) -> Vec<String> {
    let text = format!("scn Lamp\nint a\nfloat f\nref r\nBegin MadeUpTick\n{line}\nEnd");
    lines(&compile(&text).expect_err(line))
}

fn one(line: &str, expected: &str) {
    assert_eq!(wrong(line), [format!("line 6{expected}")], "{line}");
}

#[test]
fn a_value_that_is_not_whole_says_what_is_missing() {
    one("set a to", ": expected a value");
    one("set a 5", ", `5`: expected `To`");
    one("set a", ": expected `To`");
    one(
        "set 5 to a",
        ", `5`: expected the variable that gets the value",
    );
    one("set a to 1 +", ": expected a value");
    one("set a to (1 + 2", ": expected an operator or `)`");
    one(
        "set a to 1 + 2)",
        ", `)`: there is no `(` that belongs to this",
    );
    one("set a to ()", ", `)`: expected a value");
    one("set a to * 2", ", `*`: expected a value");
    one(
        "set a to 1 2",
        ", `2`: expected an operator or the end of the line",
    );
    one("if\nendif", ": expected a value");
    one("if a +\nendif", ": expected a value");
}

#[test]
fn a_name_that_nothing_has_says_so_with_a_near_name() {
    one(
        "set a to Beering X",
        ", `Beering`: no variable, no form and no function of the list has this name; did you mean `Bearing`?",
    );
    one(
        "Lever.Pusch 2",
        ", `Pusch`: the list of functions has none with this name; did you mean `Push`?",
    );
    one(
        "Retrun",
        ", `Retrun`: no statement begins like this, and the list of functions has none with this name; \
         did you mean `Return`?",
    );
    one(
        "set aa to 5",
        ", `aa`: there is no variable with this name; did you mean `a`?",
    );
    one(
        "Weigh Dor",
        ", `Dor`: there is no form with this name; did you mean `Door`?",
    );
    one(
        "Dor.Push 1",
        ", `Dor`: there is no form with this name; did you mean `Door`?",
    );
    one(
        "set a to Errand.Stap",
        ", `Stap`: the list of functions has none with this name, and the script of the form has no such variable",
    );
    one(
        "set Errand.Stap to 1",
        ", `Stap`: there is no variable with this name",
    );
    one(
        "Skill dancing",
        ", `dancing`: this is no word of the list `made_up_skill`",
    );
}

#[test]
fn a_parameter_that_does_not_fit_says_which_and_what_it_has_to_be() {
    one("Lever.Push", ": the parameter `force` is missing");
    one(
        "Lever.Push Door",
        ", `Door`: the parameter `force` has to be a number or a variable that holds one",
    );
    one(
        "Lever.Push r",
        ", `r`: the parameter `force` has to be a number or a variable that holds one",
    );
    one(
        "Weigh a",
        ", `a`: the parameter `item` has to be a form or a `ref` variable",
    );
    one(
        "Weigh 5",
        ", `5`: the parameter `item` has to be a form or a `ref` variable",
    );
    one(
        "Weigh Errand.Step",
        ", `Errand`: the parameter `item` has to be a form or a `ref` variable",
    );
    one(
        "Turn w 5",
        ", `w`: the parameter `axis` has to be X, Y or Z",
    );
    one("Say 5", ", `5`: the parameter `words` has to be a text");
    one("Skill", ": the parameter `skill` is missing");
    one(
        "Weigh Lever 1 2",
        ", `2`: the function takes at most 2 parameters",
    );
    one("Echo 1, 2", ", `,`: the function takes one parameter");
    one("Ring 1", ", `1`: the function takes no parameters");
    one("Weigh Lever,", ": expected a parameter behind the comma");
    one(
        "Echo 99999999999",
        ", `99999999999`: the number is too large",
    );
    let digits = "9".repeat(400);
    let cut = format!("{}…", "9".repeat(40));
    one(
        &format!("set a to {digits}"),
        &format!(", `{cut}`: the number is too large"),
    );
    one("Ring )", ", `)`: expected the end of the line");
}

#[test]
fn a_call_stands_where_the_plain_language_has_one() {
    let as_parameter = "a function cannot be a parameter: put its value in a variable first";
    one("Echo Ring", &format!(", `Ring`: {as_parameter}"));
    one("Place Ring", &format!(", `Ring`: {as_parameter}"));
    one("Echo Errand.Ring", &format!(", `Ring`: {as_parameter}"));
    one(
        "set a to Lever.Push 1",
        ", `Push`: the function returns no value",
    );
    one(
        "a",
        ", `a`: expected a statement (`Set` and `To` give a variable its value)",
    );
    one("5", ", `5`: expected a statement");
    one("Lever.", ": expected a function behind the point");
    one(
        "Shout \"hello\" Lever",
        ", `Lever`: not known: whether this can be a value of a message. Put a number into a variable and give that",
    );
    one("Shout \"hello\", 2.5", ", `2.5`: expected a whole number");
    one(
        "Shout \"hello\",",
        ": expected a variable or a whole number behind the comma",
    );
    one(
        "Shout \"hello\" 5 6",
        ", `6`: the function takes one parameter",
    );
}

#[test]
fn only_a_form_or_a_ref_variable_stands_before_a_point() {
    let expected = "only a form or a `ref` variable can stand before a point";
    for (line, word) in [
        ("a.Push 1", "a"),
        ("set f to f.Ring", "f"),
        ("Days.Push 1", "Days"),
        ("Ring.Push 1", "Ring"),
    ] {
        one(line, &format!(", `{word}`: {expected}"));
    }
    one(
        "set r.Step to 1",
        ", `Step`: not known: whether a variable of another script can be reached through a `ref` variable. \
         Write the name of the form",
    );
}

#[test]
fn a_name_means_one_thing() {
    let text = "scn Lamp\nint a\nfloat A\nint Lever\nref Lamp\nBegin MadeUpTick\nEnd";
    assert_eq!(
        lines(&compile(text).expect_err("names twice")),
        [
            "line 3, `A`: line 2 already declares a variable of this name",
            "line 4, `Lever`: a form has this name, so a variable cannot have it",
            "line 5, `Lamp`: a form has this name, so a variable cannot have it",
        ]
    );
}

#[test]
fn a_block_type_says_what_it_takes() {
    let head = |head: &str| {
        let text = format!("scn Lamp\nint a\nBegin {head}\nEnd");
        let problems = compile(&text).err().unwrap_or_default();
        lines(&problems).join("; ")
    };
    for sound in [
        "OnActivate",
        "OnActivate player",
        "OnAdd",
        "OnAdd player",
        "onpackageend Lever",
        "MenuMode",
        "MenuMode 1012",
        "MenuMode a",
        "GameMode",
        "MadeUpMeet",
        "MadeUpMeet 5",
        "MadeUpMeet -5",
        "MadeUpMeet a",
        "MadeUpMeet Door",
    ] {
        assert_eq!(head(sound), "", "{sound}");
    }
    for (wrong, problem) in [
        ("", "line 3: expected a block type"),
        ("5", "line 3, `5`: expected a block type"),
        (
            "OnAktivate",
            "line 3, `OnAktivate`: there is no such block type; did you mean `OnActivate`?",
        ),
        (
            "OnCombatEnd player",
            "line 3, `player`: not known: whether this block type takes a parameter",
        ),
        (
            "OnLoad player",
            "line 3, `player`: this block type takes no parameter",
        ),
        (
            "MadeUpTick 1",
            "line 3, `1`: this block type takes no parameter",
        ),
        (
            "OnActorEquip",
            "line 3, `OnActorEquip`: not known: whether this block type can stand without its parameter",
        ),
        (
            "GameMode 1",
            "line 3, `1`: this block type takes no parameter",
        ),
        (
            "OnAdd 5",
            "line 3, `5`: the parameter `container` has to be a form or a `ref` variable",
        ),
        (
            "MenuMode player",
            "line 3, `player`: the parameter `menu` has to be a number or a variable that holds one",
        ),
        (
            "OnAdd player Door",
            "line 3, `Door`: expected nothing more in this line",
        ),
        (
            "ScriptEffectStart",
            "line 3, `ScriptEffectStart`: an object script cannot have this block type",
        ),
    ] {
        assert_eq!(head(wrong), problem, "{wrong}");
    }
}

#[test]
fn a_mistake_in_a_declaration_is_told_once_and_not_at_every_use() {
    let text = "scn Lamp more\nint a b\nBegin MadeUpTick\nset a to a + 1\nEnd";
    assert_eq!(
        lines(&compile(text).expect_err("words behind a name")),
        [
            "line 1, `more`: expected nothing more in this line",
            "line 2, `b`: expected nothing more in this line",
        ]
    );
}

#[test]
fn a_quest_script_has_no_blocks_of_a_reference() {
    let text = "scn Lamp\nBegin OnActivate\nEnd\nBegin GameMode\nEnd";
    let problems = compile_as(text, Shape::Script(ScriptKind::Quest)).expect_err("a quest");
    assert_eq!(
        lines(&problems),
        ["line 2, `OnActivate`: a quest script cannot have this block type"]
    );
}

#[test]
fn every_mistake_of_a_script_is_told_in_the_order_of_the_text() {
    let text = "scn Lamp\nint a\nBegin MadeUpTick\nset a to b\nif c\nRing 1\nWegh Lever\nelseif Lever.Push 1\n\
        set d to 5 ?\nendif\nEnd\nBegin OnNothing\nSay";
    let problems = compile(text).expect_err("mistakes");
    let places: Vec<_> = problems
        .iter()
        .map(|problem| (problem.place.line, &problem.word[..]))
        .collect();
    assert_eq!(
        places,
        [
            (4, "b"),
            (5, "c"),
            (6, "1"),
            (7, "Wegh"),
            (8, "Push"),
            (9, "?"),
            (12, "Begin"),
            (12, "OnNothing"),
            (13, ""),
        ]
    );
}

#[test]
fn a_script_of_the_extended_language_has_one_problem() {
    for line in [
        "let a := 5",
        "a = 5",
        "a += 5",
        "set a to eval 5",
        "if eval a == 5\nendif",
        "while a\nloop",
        "foreach r <- Lever\nloop",
        "Echo (Ring)",
        "Echo {Ring}",
        "set a to Echo(1)",
        "Lever.Push(1)",
        "set a to \"text\"",
        "set a to !a",
        "set a to Lever.Ring.Ring",
        "Lever.Ring.Ring",
        "Gather Lever",
        "Each 1 2",
        "call Lever",
        "set a to 0b11",
        "End\nBegin Function { a }",
        "End\nBegin _GameMode",
        "/* a comment */",
    ] {
        // The mistake in the line before is not told: it may come from the same misreading.
        let text =
            format!("scn Lamp\nint a\nref r\nBegin MadeUpTick\nNothing\n{line}\nNothing\nEnd");
        let problems = compile(&text).expect_err(line);
        assert_eq!(problems.len(), 1, "{line}: {:?}", lines(&problems));
        assert_eq!(problems[0].what, What::Extended, "{line}");
        assert!(problems[0].place.line >= 6, "{line}");
    }
}

#[test]
fn a_sign_behind_a_call_is_extended_only_as_a_point_that_touches_it() {
    // Only a point that touches the call makes the line one of the extended language. Any other word behind a finished
    // call is simply one word too many, whether it touches the call or stands apart from it.
    one("Ring .", ", `.`: expected the end of the line");
    one("Ring)", ", `)`: expected the end of the line");
}

#[test]
fn a_documented_function_without_a_row_is_no_misspelling() {
    let names = Names::from_files(
        "family = [{ id = \"made_up\", title = \"Made up\", wiki = [] }]",
        &[(
            "made_up",
            "origin = \"example\"\ntitle = \"Made up\"\n\
             pages = \"https://example.org/\"\n\
             functions = [{ name = \"Juggle\", family = \"made_up\" }]",
        )],
    )
    .expect("names");
    let catalogue = Catalogue::default();
    let compiler: Compiler<'_, u32> = Compiler::new(&catalogue, &NoForms, &NoNumbers);
    let problems = compiler
        .with_names(&names)
        .compile("juggle 5\nJugle 5", Shape::Result)
        .expect_err("no rows");
    assert_eq!(
        lines(&problems),
        [
            "line 1, `juggle`: the function exists, and what it takes is not written in the catalogue yet",
            "line 2, `Jugle`: no statement begins like this, and the list of functions has none with this name; \
             did you mean `Juggle`?",
        ]
    );
}

#[test]
fn a_text_that_is_too_long_is_not_read() {
    let text = "\n".repeat(MAX_TEXT + 1);
    let problems = compile(&text).expect_err("too long");
    assert_eq!(problems[0].what, What::TextTooLong);
    assert_eq!(problems.len(), 1);
}

/// Compiles on a stack of 256 KiB, a quarter of what the first thread of a program has on Windows.
fn on_a_small_stack(text: String) -> Result<Vec<Stmt>, Vec<String>> {
    let compile = move || match compile(&text) {
        Ok(mut compiled) => Ok(compiled.program.blocks.remove(0).body),
        Err(problems) => Err(lines(&problems)),
    };
    let thread = std::thread::Builder::new().stack_size(256 * 1024);
    let thread = thread.spawn(compile).expect("a thread");
    thread.join().expect("a stack that is large enough")
}

/// Operators, brackets and `If`s without end are a problem. What is just allowed fits on a small stack.
#[test]
fn a_chain_or_a_nest_without_end_is_a_problem_and_no_stack_runs_over() {
    let script = |body: &str| format!("scn Lamp\nint a\nBegin MadeUpTick\n{body}\nEnd");
    let chain = |sign: &str, times| format!("set a to a{}", format!("{sign}a").repeat(times));
    let nest = |times| format!("{}{}", "if a\n".repeat(times), "endif\n".repeat(times));
    let brackets = |inner: &str, times| {
        let (open, close) = (inner.repeat(times), ")".repeat(times));
        format!("set a to {open}a{close}")
    };

    // Every operator, alone and with one of each rank in turn.
    let mixed = ["||a&&a==a+a*"];
    let signs = [
        "||", "&&", "+", "-", "*", "/", "%", "==", "!=", "<", "<=", ">", ">=",
    ];
    for sign in signs.iter().chain(&mixed) {
        assert_eq!(
            on_a_small_stack(script(&chain(sign, 50_000))),
            Err(vec![
                "line 4: the line is longer than 512 characters".to_owned()
            ]),
            "{sign}"
        );
    }
    let Ok(body) = on_a_small_stack(script(&chain("-", 250))) else {
        panic!("a chain that fits into its line");
    };
    assert!(matches!(&body[..], [Stmt::Set { expr, .. }] if expr.0.len() == 501));
    assert!(on_a_small_stack(script(&chain(mixed[0], 38))).is_ok());

    assert_eq!(
        on_a_small_stack(script(&nest(50_000))),
        Err(vec![
            "line 132, `if`: more than 128 inside each other".to_owned()
        ])
    );
    assert!(on_a_small_stack(script(&nest(MAX_NESTING))).is_ok());

    // More than 128 brackets fit into one line.
    assert_eq!(
        on_a_small_stack(script(&brackets("(", 200))),
        Err(vec![
            "line 4, `(`: more than 128 inside each other".to_owned()
        ])
    );
    assert!(on_a_small_stack(script(&brackets("(", MAX_NESTING))).is_ok());
    // The deepest that a line holds with every rank open at each bracket.
    assert!(on_a_small_stack(script(&brackets("a||a&&a==a+a*(", 32))).is_ok());
}

/// The longest texts of the kinds that take the most work: nothing here grows faster than its text.
#[test]
fn the_longest_texts_end() {
    let filled = |line: &str| {
        let head = "scn Lamp\nint a\nBegin MadeUpTick\n";
        let lines = line.repeat((MAX_TEXT - head.len()) / line.len());
        format!("{head}{lines}")
    };
    let brackets = format!("set a to {}\n", "(".repeat(500));
    let deep = format!("set a to {}1{}\n", "(".repeat(120), ")".repeat(120));
    let names = format!("{}\n", "ab.".repeat(150));
    for line in [
        "Beering\n",
        "if a\n",
        "if a\nendif\n",
        "set a to a-a-a||a&&a\n",
        &brackets,
        &deep,
        &names,
        "\"",
        "?",
        ";\r",
    ] {
        // Whether it is right does not matter here.
        let _ = compile(&filled(line));
    }
    let many: Vec<String> = (0..80_000).map(|at| format!("int v{at}\n")).collect();
    let problems = compile(&format!("scn Lamp\n{}", many.concat())).expect_err("too many");
    assert_eq!(problems.len(), 80_000 - usize::from(u16::MAX));
}

/// Words that mean something, so that a random text goes deep.
const WORDS: &[&str] = &[
    "scn",
    "Lamp",
    "int",
    "ref",
    "a",
    "r",
    "Begin",
    "MadeUpTick",
    "OnAdd",
    "End",
    "if",
    "elseif",
    "else",
    "endif",
    "set",
    "to",
    "return",
    "Ring",
    "Weigh",
    "Turn",
    "X",
    "Skill",
    "juggling",
    "Lever",
    ".",
    ".Push",
    "Errand",
    ".Step",
    "Days",
    "player",
    "1",
    "2.5",
    "-",
    "-1",
    "+",
    "*",
    "==",
    "&&",
    "||",
    "(",
    ")",
    ",",
    "\"text\"",
    "\"",
    ";",
    "\n",
    "\n",
    "\n",
    "\r\n",
    " ",
    "?",
    "ä",
    ".5",
    "let",
    "[",
];

proptest! {
    #[test]
    fn no_text_is_too_much(text in any::<String>()) {
        for shape in [Shape::Script(ScriptKind::Object), Shape::Result] {
            let _ = compile_as(&text, shape);
        }
    }

    #[test]
    fn every_problem_is_in_the_text_and_in_its_order(
        words in prop::collection::vec((prop::sample::select(WORDS), any::<bool>()), 0..80),
        in_a_block in any::<bool>(),
    ) {
        let mut text = String::new();
        if in_a_block {
            text.push_str("scn Lamp\nint a\nref r\nBegin MadeUpTick\n");
        }
        for (word, space) in words {
            text.push_str(word);
            text.push_str(if space { " " } else { "" });
        }
        for shape in [Shape::Script(ScriptKind::Object), Shape::Result] {
            let Err(problems) = compile_as(&text, shape) else {
                continue;
            };
            prop_assert!(!problems.is_empty());
            prop_assert!(problems.is_sorted_by_key(|problem| problem.place));
            let last = text.split(['\n', '\r']).count();
            prop_assert!(problems.iter().all(|problem| problem.place.line as usize <= last));
        }
    }
}
