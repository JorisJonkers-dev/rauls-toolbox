// SPDX-License-Identifier: GPL-3.0-only

//! The examples of the page for authors are pieces of the tests here, and what it says about failures is what comes out.

use nvengine_playground::Playground;

use crate::fails::failure;
use crate::lamp::{Lamp, MANIFEST};

const PAGE: &str = include_str!("../../../../../docs/features/playing-a-mod-in-a-test.md");
const TESTS: [&str; 2] = [include_str!("lamp.rs"), include_str!("compared.rs")];

/// The blocks of the page in this language.
fn blocks(language: &str) -> Vec<&'static str> {
    let mut parts = PAGE.split("\n```");
    let mut found = Vec::new();
    // Every second part stands in a block.
    while let (Some(_), Some(block)) = (parts.next(), parts.next()) {
        let (named, text) = block.split_once('\n').unwrap();
        if named == language {
            found.push(text);
        }
    }
    found
}

#[test]
fn every_example_of_the_page_runs_in_these_tests() {
    let examples = blocks("rust");
    assert_eq!(examples.len(), 4);
    for example in examples {
        let runs = TESTS.iter().any(|test| test.contains(example));
        assert!(runs, "the page has something else:\n{example}");
    }
}

#[test]
fn a_failure_reads_as_on_the_page() {
    let [value, runs] = blocks("text")[..] else {
        panic!("two failures")
    };
    let mut w = Playground::with_mod::<Lamp>(MANIFEST);
    let lamp = w.place("lamp", &[("radius", 100.0)]);
    for _ in 0..5 {
        w.activate(lamp);
        w.tick();
    }
    let (said, _) = failure(|| w.call("GetRadius", &[lamp.into()]).equals(506.25));
    assert_eq!(value, said);
    // The test of that mod has these lines.
    let known = runs.lines().filter(|line| TESTS[1].contains(line));
    assert_eq!(known.count(), 2);
}
