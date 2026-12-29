// SPDX-License-Identifier: GPL-3.0-only

use nvdata_script::unit::ScriptKind;

use super::*;

const SCRIPT: Shape = Shape::Script(ScriptKind::Object);

/// The parts of a script as short text: the statements of a body in brackets.
fn show(text: &str, shape: Shape) -> (String, Vec<String>) {
    fn words(phrase: &Phrase<'_>) -> String {
        let words = phrase.words.iter().map(|word| word.text);
        words.collect::<Vec<_>>().join(" ")
    }
    fn body(statements: &[Statement<'_>]) -> String {
        let statements = statements.iter().map(|statement| match statement {
            Statement::Set(phrase) => format!("set {}", words(phrase)),
            Statement::Return => "return".to_owned(),
            Statement::Call(phrase) => format!("call {}", words(phrase)),
            Statement::If { arms, otherwise } => {
                let arms = arms
                    .iter()
                    .map(|arm| format!("if {} {}", words(&arm.condition), body(&arm.body)));
                let otherwise = otherwise.iter().map(|rest| format!("else {}", body(rest)));
                arms.chain(otherwise).collect::<Vec<_>>().join(" ")
            }
        });
        format!("[{}]", statements.collect::<Vec<_>>().join(", "))
    }
    let mut found = Found::default();
    let lines = crate::words::lines(text, &mut found);
    let outline = read(lines, shape, &mut found);
    let mut parts = Vec::new();
    parts.extend(outline.name.map(|name| format!("name {}", name.text)));
    let variables = outline.variables.iter();
    parts.extend(variables.map(|(kind, name)| format!("{kind:?} {}", name.text)));
    let sections = outline.sections.iter();
    parts.extend(sections.map(|one| format!("begin {} {}", words(&one.head), body(&one.body))));
    if !outline.outside.is_empty() {
        parts.push(body(&outline.outside));
    }
    let problems = found.finish();
    let problems = problems.iter().map(ToString::to_string).collect();
    (parts.join("; "), problems)
}

fn sound(text: &str, shape: Shape) -> String {
    let (parts, problems) = show(text, shape);
    assert_eq!(problems, [""; 0], "{text}");
    parts
}

fn wrong(text: &str) -> Vec<String> {
    show(text, SCRIPT).1
}

#[test]
fn a_script_has_a_name_variables_and_blocks() {
    let text = "; what it does\nSCN Lamp\nshort a\nLONG b\nint c\nfloat d\nref e\n\nbegin GameMode\nEND\nBegin OnAdd player\nend";
    assert_eq!(
        sound(text, SCRIPT),
        "name Lamp; Int a; Int b; Int c; Float d; Ref e; begin GameMode []; begin OnAdd player []"
    );
}

#[test]
fn an_if_holds_its_parts_and_other_ifs() {
    let text = "ScriptName Lamp\nBegin GameMode\nif a\nset b to 1\nif c\nRing\nendif\nELSEIF d\nreturn\nElse\nRing 2\nEndIf\nRing 3\nEnd";
    assert_eq!(
        sound(text, SCRIPT),
        "name Lamp; begin GameMode [if a [set b to 1, if c [call Ring]] if d [return] else [call Ring 2], call Ring 3]"
    );
}

#[test]
fn a_result_script_is_statements_only() {
    assert_eq!(
        sound("int a\nif a\nRing\nendif\nReturn", Shape::Result),
        "Int a; [if a [call Ring], return]"
    );
    let text = "scn Lamp\nBegin GameMode\nRing\nEnd\nint a";
    assert_eq!(
        show(text, Shape::Result).1,
        [
            "line 1, `scn`: a result script has no name and no blocks",
            "line 2, `Begin`: a result script has no name and no blocks",
            "line 5, `int`: variables are declared at the top of the script, before every block",
        ]
    );
}

#[test]
fn every_part_that_is_missing_is_named_where_it_begins() {
    let text = "scn Lamp\nBegin GameMode\nif a\nif b\nEnd\nBegin OnAdd\nBegin OnDrop\nif c";
    assert_eq!(
        wrong(text),
        [
            "line 3, `if`: this has no `EndIf`",
            "line 4, `if`: this has no `EndIf`",
            "line 7, `Begin`: a block cannot stand in another one: is an `End` missing before it?",
            "line 7, `Begin`: this has no `End`",
            "line 8, `if`: this has no `EndIf`",
        ]
    );
}

#[test]
fn every_part_that_closes_nothing_is_named() {
    let text = "scn Lamp\nend\nBegin GameMode\nelse\nendif\nelseif a\nif a\nelse\nelse\nelseif b\nendif\nend";
    assert_eq!(
        wrong(text),
        [
            "line 2, `end`: there is no `Begin` that belongs to this",
            "line 4, `else`: there is no `If` that belongs to this",
            "line 5, `endif`: there is no `If` that belongs to this",
            "line 6, `elseif`: there is no `If` that belongs to this",
            "line 9, `else`: expected `EndIf`, because `Else` is the last part",
            "line 10, `elseif`: expected `EndIf`, because `Else` is the last part",
        ]
    );
}

#[test]
fn the_name_of_the_script_comes_first_and_once() {
    for (text, problem) in [
        (
            "",
            "line 1: expected `ScriptName` and the name of the script before anything else",
        ),
        (
            "\nBegin GameMode\nEnd",
            "line 2, `Begin`: expected `ScriptName` and the name of the script before anything else",
        ),
        (
            "ScripName Lamp",
            "line 1, `ScripName`: expected `ScriptName` and the name of the script before anything else; \
             did you mean `ScriptName`?",
        ),
        ("scn", "line 1: expected the name of the script"),
        ("scn 5", "line 1, `5`: expected the name of the script"),
        ("scn a b", "line 1, `b`: expected nothing more in this line"),
        (
            "scn a\nscn b",
            "line 2, `scn`: the name of the script stands once, before anything else",
        ),
    ] {
        assert_eq!(wrong(text), [problem], "{text}");
    }
}

#[test]
fn a_variable_is_declared_at_the_top_with_one_name() {
    let text = "scn Lamp\nint\nfloat 5\nref a b\nBegin GameMode\nint c\nEnd\nint d";
    assert_eq!(
        wrong(text),
        [
            "line 2: expected the name of the variable",
            "line 3, `5`: expected the name of the variable",
            "line 4, `b`: expected nothing more in this line",
            "line 6, `int`: variables are declared at the top of the script, before every block",
            "line 8, `int`: variables are declared at the top of the script, before every block",
        ]
    );
}

#[test]
fn statements_outside_a_block_are_one_problem_until_the_next_block() {
    let text =
        "scn Lamp\nBegn GameMode\nRing\nif a\nRing\nendif\nEnd\nBegin GameMode\nEnd\nRing\nRing";
    assert_eq!(
        wrong(text),
        [
            "line 2, `Begn`: a statement stands between `Begin` and `End`, and no block is open; \
             did you mean `Begin`?",
            "line 10, `Ring`: a statement stands between `Begin` and `End`, and no block is open",
        ]
    );
}

#[test]
fn a_word_that_stands_alone_has_nothing_behind_it() {
    let text = "scn Lamp\nBegin GameMode\nif a\nelse if b\nendif c\nreturn 1\nend 2";
    assert_eq!(
        wrong(text),
        [
            "line 4, `if`: expected nothing more in this line; did you mean `ElseIf`?",
            "line 5, `c`: expected nothing more in this line",
            "line 6, `1`: expected nothing more in this line",
            "line 7, `2`: expected nothing more in this line",
        ]
    );
}

#[test]
fn ifs_stand_in_each_other_only_so_deep() {
    let nested = |depth: usize| {
        let (open, close) = ("if a\n".repeat(depth), "endif\n".repeat(depth));
        format!("scn Lamp\nBegin GameMode\n{open}{close}End")
    };
    assert_eq!(wrong(&nested(MAX_NESTING)), [""; 0]);
    assert_eq!(
        wrong(&nested(5000)),
        ["line 131, `if`: more than 128 inside each other"]
    );
}

#[test]
fn a_statement_of_the_extended_language_is_the_only_problem() {
    for word in EXTENDED {
        let text = format!("scn Lamp\nBegin GameMode\nfoo endif\nendif\n{word} a\nEnd");
        let problems = wrong(&text);
        assert_eq!(problems.len(), 1, "{word}");
        assert!(problems[0].starts_with("line 5, "), "{word}: {problems:?}");
    }
}
