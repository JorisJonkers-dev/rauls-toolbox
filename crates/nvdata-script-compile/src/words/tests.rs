// SPDX-License-Identifier: GPL-3.0-only

use super::*;

/// The words of a text as `line:column kind word`, and its problems.
fn words(text: &str) -> (Vec<String>, Vec<Problem>) {
    let (lines, problems) = read(text);
    let mut out = Vec::new();
    for line in lines {
        for word in line.words.iter().chain(&line.comment) {
            let Place { line, column } = word.place;
            let kind = match word.kind {
                Kind::Sign(Sign::Op(op)) => format!("{op:?}"),
                Kind::Sign(sign) => format!("{sign:?}"),
                kind => format!("{kind:?}"),
            };
            let joined = if word.joined { "+" } else { "" };
            out.push(format!("{line}:{column} {joined}{kind} {}", word.text));
        }
    }
    (out, problems)
}

fn sound(text: &str) -> Vec<String> {
    let (words, problems) = words(text);
    assert_eq!(problems, [], "{text}");
    words
}

/// What is wrong with a text, with the word.
fn wrong(text: &str) -> Vec<(String, What)> {
    let problems = words(text).1.into_iter();
    problems
        .map(|problem| (problem.word, problem.what))
        .collect()
}

#[test]
fn a_line_is_cut_into_words_with_their_places() {
    assert_eq!(
        sound("Set iCount to 1.5 ; why\n\n  player.Say \"a; b\", 2"),
        [
            "1:1 Name Set",
            "1:5 Name iCount",
            "1:12 Name to",
            "1:15 Number 1.5",
            "1:19 Comment  why",
            "3:3 Name player",
            "3:9 +Point .",
            "3:10 +Name Say",
            "3:14 Text a; b",
            "3:20 +Comma ,",
            "3:22 Number 2",
        ]
    );
}

#[test]
fn a_number_can_begin_with_its_point_and_a_point_behind_a_name_begins_none() {
    assert_eq!(sound("a > .5"), ["1:1 Name a", "1:3 Gt >", "1:5 Number .5"]);
    assert_eq!(sound("a-.5")[2], "1:3 +Number .5");
    assert_eq!(
        sound("a.5"),
        ["1:1 Name a", "1:2 +Point .", "1:3 +Number 5"]
    );
}

#[test]
fn a_column_counts_characters_and_not_bytes() {
    assert_eq!(sound("\"Größe €\" x"), ["1:1 Text Größe €", "1:11 Name x"]);
}

#[test]
fn lines_end_in_each_of_the_three_ways() {
    let words = ["1:1 Name a", "2:1 Name b", "3:1 Name c"];
    for text in ["a\nb\nc", "a\r\nb\r\nc\r\n", "a\rb\rc"] {
        assert_eq!(sound(text), words, "{text:?}");
    }
}

#[test]
fn every_operator_of_the_plain_language_is_read_also_without_spaces() {
    let text = "a==b!=c<d<=e>f>=g&&h||i+j-k*l/m%n";
    let signs = sound(text);
    let signs = signs.iter().skip(1).step_by(2);
    let kinds: Vec<&str> = signs
        .filter_map(|word| word.split([' ', '+']).nth(2))
        .collect();
    assert_eq!(
        kinds,
        [
            "Eq", "Ne", "Lt", "Le", "Gt", "Ge", "And", "Or", "Add", "Sub", "Mul", "Div", "Mod"
        ]
    );
    // "Less than" and a number below 0, not the arrow of a loop.
    assert_eq!(
        sound("a<-1"),
        ["1:1 Name a", "1:2 +Lt <", "1:3 +Sub -", "1:4 +Number 1"]
    );
}

#[test]
fn a_sign_of_the_extended_language_is_named_once_and_at_its_first_place() {
    for text in [
        "a := b", "a[1]", "f {b}", "$a", "#a", "!a", "a & b", "a | b", "a ^ b", "a << 1", "a >> 1",
        "a += 1", "a = 1", "a->b", "a::b", "0b101", "/* a */", "// a",
    ] {
        let (_, problems) = words(&format!("x\n{text}\n]]]"));
        assert_eq!(problems.len(), 1, "{text}");
        assert_eq!(problems[0].what, What::Extended, "{text}");
        assert_eq!(problems[0].place.line, 2, "{text}");
    }
}

#[test]
fn a_name_can_begin_with_digits() {
    assert_eq!(
        sound("2nd 1e5 0x1F"),
        ["1:1 Name 2nd", "1:5 Name 1e5", "1:9 Name 0x1F"]
    );
}

#[test]
fn what_no_page_has_is_named_with_its_word() {
    let not_known = What::NotKnown;
    for (text, word, what) in [
        ("a ? b", "?", What::UnknownSign),
        ("a ~ b", "~", What::UnknownSign),
        ("say \"a ; b", "\"a ; b", What::OpenText),
        ("x > .5a", ".5a", not_known(NotKnown::NumberShape)),
        ("x > 5.", "5.", not_known(NotKnown::NumberShape)),
        ("x > 5.5a", "5.5a", not_known(NotKnown::NumberShape)),
        ("größe", "größe", not_known(NotKnown::NameShape)),
        ("2größe", "2größe", not_known(NotKnown::NameShape)),
    ] {
        assert_eq!(wrong(text), [(word.to_owned(), what)], "{text}");
    }
}

#[test]
fn a_line_has_at_most_512_characters() {
    let longest = "ä".repeat(MAX_LINE - 1);
    assert_eq!(wrong(&format!(";{longest}")), []);
    let one_more = format!("a\n;{longest}ä");
    let (_, problems) = words(&one_more);
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].what, What::LineTooLong);
    assert_eq!(problems[0].place.line, 2);
}
