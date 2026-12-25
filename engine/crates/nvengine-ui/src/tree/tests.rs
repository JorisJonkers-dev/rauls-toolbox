// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::model::{Branch, Node, NodeKind};
use crate::parts::{Look, button, choice, column, list, page, row, tabs, text};

const LIMITS: &Limits = &Limits::OF_A_MOD;

fn check(all: Branch) -> Result<UiTree, UiProblem> {
    UiTree::check(&UiModel::new("menu", all), LIMITS)
}

/// Why this menu of columns is refused. `a=b c;b;c` is a column `a` with `b` and `c` in it.
fn tangled(menu: &str) -> String {
    let node = |part: &str| {
        let (id, children) = part.split_once('=').unwrap_or((part, ""));
        Node {
            id: id.into(),
            kind: NodeKind {
                name: "column".to_owned(),
                values: Values::default(),
            },
            fallback: String::new(),
            children: children.split_whitespace().map(NodeId::from).collect(),
            action: None,
        }
    };
    let id = "menu".into();
    let nodes = menu.split(';').map(node).collect();
    let refused = UiTree::check(&UiModel { id, nodes }, LIMITS);
    refused.unwrap_err().to_string()
}

#[test]
fn a_tree_that_is_none_is_refused_with_the_reason() {
    for (menu, told) in [
        ("a=a", "part `a` contains itself"),
        ("a=b;b=a", "part `a` contains itself"),
        ("a=b b;b", "part `b` is in more than one place"),
        ("a=b c;b=c;c", "part `c` is in more than one place"),
        ("a=b;b;b", "two parts are called `b`"),
        ("a=b", "part `a` holds `b`, and there is no such part"),
        // Two that hold each other and that nobody else holds.
        ("a;b=c;c=b", "part `b` is in no other part"),
        (" ", "\" \" is no name: it is empty or cannot be printed"),
        (
            "a\u{7}",
            "\"a\\u{7}\" is no name: it is empty or cannot be printed",
        ),
    ] {
        assert_eq!(tangled(menu), told, "{menu}");
    }
    let (id, nodes) = ("menu".into(), Vec::new());
    let empty = UiTree::check(&UiModel { id, nodes }, LIMITS);
    assert_eq!(empty, Err(UiProblem::Empty));
}

#[test]
fn a_menu_is_no_larger_than_the_limits() {
    let deep = |around: usize| {
        let inner = column("0", []);
        (1..around).fold(inner, |inner, at| column(&at.to_string(), [inner]))
    };
    assert!(check(deep(LIMITS.depth)).is_ok());
    let too_deep = UiProblem::TooDeep("0".into(), LIMITS.depth);
    assert_eq!(check(deep(LIMITS.depth + 1)), Err(too_deep));

    let many = |parts: usize| column("all", (1..parts).map(|at| column(&at.to_string(), [])));
    assert!(check(many(LIMITS.parts)).is_ok());
    let too_many = UiProblem::TooManyParts(LIMITS.parts);
    assert_eq!(check(many(LIMITS.parts + 1)), Err(too_many));

    let long = |letters: usize| text("words", Look::Plain, &"a".repeat(letters));
    assert!(check(long(LIMITS.text)).is_ok());
    let too_long = UiProblem::TooLong("words".into(), LIMITS.text);
    assert_eq!(check(long(LIMITS.text + 1)), Err(too_long));

    // Many texts, each of which is short enough. Those without a letter weigh something too.
    let too_much = Err(UiProblem::TooMuchText(LIMITS.all));
    let long = "a".repeat(LIMITS.text);
    let texts = (0..60).map(|at| text(&at.to_string(), Look::Plain, &long));
    assert_eq!(check(column("all", texts)), too_much);
    let empty = vec![String::new(); LIMITS.all];
    assert_eq!(check(choice("choice", "", &empty, "")), too_much);
    let long = UiAction::new("go").with("far", "a".repeat(LIMITS.text + 1));
    let too_long = UiProblem::TooLong("go".into(), LIMITS.text);
    assert_eq!(check(button("go", "Go", long)), Err(too_long));
}

#[test]
fn a_part_with_a_wrong_value_is_refused_and_says_which() {
    let part = |kind: &str| Branch::new("part", kind, "Part");
    let slider = || part("slider").with("value", 3).with("most", 9);
    for (part, told) in [
        (part("slider").with("value", 3), "`most` is missing"),
        (
            slider().with("value", "three"),
            "`value` is not a whole number",
        ),
        (slider().with("least", 9), "`least` is 9 and `most` is 9"),
        (part("choice"), "`options` is missing"),
        (part("choice").with("options", vec![]), "`options` is empty"),
        (
            part("choice").with("options", "a, b"),
            "`options` is not a list of texts",
        ),
        (part("switch").with("on", 1), "`on` is not yes or no"),
        (part("text").with("text", true), "`text` is not a text"),
        (part("bar"), "`most` is missing"),
        (part("tabs"), "it has no page"),
    ] {
        let refused = check(part).unwrap_err().to_string();
        assert_eq!(refused, format!("part `part`: {told}"));
    }
    let stray = Err(UiProblem::PageAndTabs("stray".into()));
    assert_eq!(check(column("all", [page("stray", "Stray", [])])), stray);
    assert_eq!(check(tabs("all", [text("stray", Look::Plain, "")])), stray);
}

#[test]
fn values_that_are_only_odd_are_made_to_fit() {
    let kind = |part: Branch| check(part).unwrap().parts()[0].kind.clone();
    let part = |kind: &str| Branch::new("part", kind, "Rung\r\nby \u{7}hand");
    let text = "Rung \nby  hand".to_owned();
    // A look of a newer engine, and a value that is nobody's.
    let odd = part("text").with("look", "sparkling").with("glow", 7);
    let look = Look::Plain;
    let shown = text.clone();
    assert_eq!(kind(odd), Kind::Text { text: shown, look });
    let odd = part("slider")
        .with("value", 12)
        .with("most", 9)
        .with("step", 0);
    let (value, least, most, step) = (9, 0, 9, 1);
    let shown = text.clone();
    assert_eq!(
        kind(odd),
        Kind::Slider {
            text: shown,
            value,
            least,
            most,
            step
        }
    );
    let options = vec!["thin".to_owned(), "thick".to_owned()];
    let odd = part("choice")
        .with("options", options.clone())
        .with("chosen", "grey");
    let shown = text.clone();
    assert_eq!(
        kind(odd),
        Kind::Choice {
            text: shown,
            options,
            chosen: 0
        }
    );
    let odd = part("field").with("value", "one\ntwo").with("most", 5);
    let value = "one t".to_owned();
    assert_eq!(
        kind(odd),
        Kind::Field {
            text,
            value,
            most: 5
        }
    );
}

#[test]
fn a_part_that_is_not_known_is_a_part_all_the_same() {
    let dial = Branch::new("dial", "dial", "A dial at 7").with("turns", 7);
    let used = Branch::new("used", "dial", "Turn").does(UiAction::new("turn"));
    let tree = check(row("all", [dial, used])).unwrap();
    let parts = tree.parts();
    let text = "A dial at 7".to_owned();
    assert_eq!(parts[1].kind, Kind::Unknown { text });
    assert_eq!([parts[1].is_used(), parts[2].is_used()], [false, true]);
    // In tabs it is a page, so that what is in it can be reached.
    let tree = check(tabs("all", [Branch::new("map", "map", "Map")])).unwrap();
    let title = "Map".to_owned();
    assert_eq!(tree.parts()[1].kind, Kind::Page { title });
}

#[test]
fn what_is_in_a_part_that_is_off_is_off() {
    let used = || button("go", "Go", UiAction::new("go"));
    let tree = check(column(
        "all",
        [
            column("in", [used()]).off(),
            button("b", "B", UiAction::new("b")),
        ],
    ));
    let used: Vec<_> = tree.unwrap().parts().iter().map(Part::is_used).collect();
    assert_eq!(used, [false, false, false, true]);
}

#[test]
fn a_page_without_a_list_gets_one_and_a_menu_without_any_is_one() {
    let words = |id: &str| text(id, Look::Plain, id);
    let tree = |pages: Vec<Branch>, below: Branch| {
        let tree = check(column("all", [tabs("tabs", pages), below])).unwrap();
        // Each part with the one that it is in. A page and the list around all of it are told apart.
        let name = |at: usize| tree.parts()[at].id.as_str().replace('\0', "list ");
        let parts = tree.parts().iter().enumerate();
        let named = parts.map(|(at, part)| {
            assert!(
                part.children
                    .iter()
                    .all(|&child| tree.parts()[child].parent == Some(at))
            );
            let list = if matches!(part.kind, Kind::List { .. }) {
                "*"
            } else {
                ""
            };
            format!("{}{list} in {}", name(at), part.parent.map_or_default(name))
        });
        named.collect::<Vec<_>>()
    };
    let one = page("one", "One", [words("a"), words("b")]);
    let two = page("two", "Two", [list("own", [words("c")])]);
    let empty = page("empty", "Empty", []);
    assert_eq!(
        tree(vec![one.clone(), two, empty], words("below")),
        [
            "all in ",
            "tabs in all",
            "one in tabs",
            "list one* in one",
            "a in list one",
            "b in list one",
            "two in tabs",
            "own* in two",
            "c in own",
            "empty in tabs",
            "below in all",
        ]
    );
    // What scrolls as a whole needs no list in it.
    let whole = check(list("all", [tabs("tabs", [one])])).unwrap();
    assert_eq!(whole.parts().len(), 5);
    let plain = check(column("all", [words("a")])).unwrap();
    assert!(matches!(plain.parts()[0].kind, Kind::List { .. }));
}

#[test]
fn a_menu_that_names_a_part_very_often_is_refused_at_the_second_time() {
    let mut model = UiModel::new("menu", column("all", [column("a", []), column("b", [])]));
    model.nodes[0].children.extend(vec!["b".into(); 10_000_000]);
    let refused = UiTree::check(&model, LIMITS);
    assert_eq!(refused.unwrap_err(), UiProblem::InTwoPlaces("b".into()));
}
