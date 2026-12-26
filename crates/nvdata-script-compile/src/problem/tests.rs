// SPDX-License-Identifier: GPL-3.0-only

use super::*;

const fn at(line: u32, column: u32) -> Place {
    Place { line, column }
}

#[test]
fn a_problem_says_its_line_its_word_and_the_near_name() {
    let problem = Problem::new(at(4, 9), "GetDistence", What::NoSuchFunction);
    assert_eq!(
        problem.to_string(),
        "line 4, `GetDistence`: the list of functions has none with this name"
    );
    assert_eq!(
        problem.near(Some("GetDistance".into())).to_string(),
        "line 4, `GetDistence`: the list of functions has none with this name; did you mean `GetDistance`?"
    );
    let at_the_end = Problem::new(at(2, 30), "", What::Expected("a value"));
    assert_eq!(at_the_end.to_string(), "line 2: expected a value");
}

#[test]
fn a_long_word_is_cut() {
    let problem = Problem::new(at(1, 1), &"ä".repeat(500), What::UnknownSign);
    assert_eq!(problem.word, format!("{}…", "ä".repeat(SHOWN)));
}

#[test]
fn what_no_page_says_has_the_words_not_known() {
    for what in NotKnown::ALL {
        let text = What::NotKnown(what).to_string();
        assert!(text.starts_with("not known: "), "{text}");
    }
}

#[test]
fn a_script_in_the_extended_language_has_one_problem_and_every_other_has_all() {
    let mut found = Found::default();
    assert!(found.is_empty());
    found.add(Problem::new(at(7, 1), "b", What::UnknownSign));
    found.add(Problem::new(at(3, 1), "a", What::UnknownSign));
    let words = |problems: Vec<Problem>| -> Vec<String> {
        problems.into_iter().map(|problem| problem.word).collect()
    };
    let plain = Found {
        problems: found.problems.clone(),
        extended: None,
    };
    assert_eq!(words(plain.finish()), ["a", "b"]);
    found.add(Problem::new(at(6, 1), "while", What::Extended));
    found.add(Problem::new(at(5, 1), "let", What::Extended));
    assert!(!found.is_empty());
    assert_eq!(words(found.finish()), ["let"]);
}
