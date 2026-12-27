// SPDX-License-Identifier: GPL-3.0-only

//! How the operators of a value are grouped, and where that is a guess.

use nvdata_script::ir::{Stmt, Token};

use super::made_up::*;
use crate::{NotKnown, Order, What};

/// The tokens of a value as text, and the orders that are noted.
fn postfix(value: &str) -> (String, Vec<Order>) {
    let compiled = sound(&format!(
        "scn Lamp\nint a\nint b\nint c\nint d\nBegin MadeUpTick\nset a to {value}\nEnd"
    ));
    let Stmt::Set { expr, .. } = &compiled.program.blocks[0].body[0] else {
        panic!("a set");
    };
    let names = ["a", "b", "c", "d"];
    let tokens = expr.0.iter().map(|token| match token {
        Token::Num { text, .. } => text.clone(),
        Token::Op { op } => op.symbol().to_owned(),
        Token::Var { var } => match var.var {
            nvdata_script::ir::VarSlot::Local { index, .. } => {
                names[usize::from(index) - 1].to_owned()
            }
            nvdata_script::ir::VarSlot::Global { .. } => "global".to_owned(),
        },
        Token::Call { call } => format!("call{}", call.args.len()),
        other => format!("{other:?}"),
    });
    let tokens: Vec<String> = tokens.collect();
    let notes = compiled.notes.iter().map(|note| note.order).collect();
    (tokens.join(" "), notes)
}

#[test]
fn a_page_shows_which_operator_comes_first() {
    for (value, tokens) in [
        ("a + b * c", "a b c * +"),
        ("a * b + c", "a b * c +"),
        ("a - 1 == b", "a 1 - b =="),
        ("a == b && c < d", "a b == c d < &&"),
        ("a >= b || c", "a b >= c ||"),
        ("a % b != c / d", "a b % c d / !="),
        ("(a + b) * c", "a b + c *"),
        ("a - (b - c)", "a b c - -"),
        ("((a))", "a"),
        ("(a || b) && c", "a b || c &&"),
        ("(a == b) == c", "a b == c =="),
        ("-1 * a", "1 ~ a *"),
        ("a - -1", "a 1 ~ -"),
        ("a-1", "a 1 -"),
    ] {
        assert_eq!(postfix(value), (tokens.to_owned(), vec![]), "{value}");
    }
}

#[test]
fn the_order_of_one_rank_is_noted_only_where_it_changes_the_value() {
    for (value, tokens, is_noted) in [
        ("a + b + c", "a b + c +", false),
        ("a + b - c", "a b + c -", false),
        ("a * b * c", "a b * c *", false),
        ("a * b / c", "a b * c /", false),
        ("a && b && c", "a b && c &&", false),
        ("a || b || c", "a b || c ||", false),
        ("a - b + c", "a b - c +", true),
        ("a - b - c", "a b - c -", true),
        ("a / b * c", "a b / c *", true),
        ("a * b % c", "a b * c %", true),
        ("a % b / c", "a b % c /", true),
        ("a - b - c - d", "a b - c - d -", true),
    ] {
        let notes = Vec::from_iter(is_noted.then_some(Order::LeftToRight));
        assert_eq!(postfix(value), (tokens.to_owned(), notes), "{value}");
    }
}

#[test]
fn or_is_worked_out_before_and_with_a_note_where_it_matters() {
    for (value, tokens, is_noted) in [
        ("a || b && c", "a b || c &&", true),
        ("a && b || c", "a b c || &&", true),
        ("a && b || c && d", "a b c || && d &&", true),
        ("a || b || c && d", "a b || c || d &&", true),
        ("a == 1 && b || c > 2", "a 1 == b c 2 > || &&", true),
        ("a || (b && c)", "a b c && ||", false),
        ("(a && b) || c", "a b && c ||", false),
        ("a && (b || c)", "a b c || &&", false),
        ("(a || b) && c", "a b || c &&", false),
        ("(a && b || c) + d", "a b c || && d +", true),
    ] {
        let notes = Vec::from_iter(is_noted.then_some(Order::OrBeforeAnd));
        assert_eq!(postfix(value), (tokens.to_owned(), notes), "{value}");
    }
}

#[test]
fn a_note_names_its_line_and_operator() {
    let compiled = sound(
        "scn Lamp\nint a\nBegin MadeUpTick\nset a to a && 1 - 2 + 3 || a\nif a - 1 - 1 - 1\nendif\nEnd",
    );
    let notes = compiled.notes.iter();
    let notes: Vec<_> = notes
        .map(|note| (note.place.line, note.place.column, note.order))
        .collect();
    assert_eq!(
        notes,
        [
            (4, 12, Order::OrBeforeAnd),
            (4, 21, Order::LeftToRight),
            (5, 10, Order::LeftToRight),
        ]
    );
    assert_eq!(
        compiled.notes[0].to_string(),
        "line 4: `||` is worked out before `&&` here, and in the language of the script extender it is the other way \
         round; brackets make it plain"
    );
    assert_eq!(
        compiled.notes[1].to_string(),
        "line 4: this is worked out from left to right; brackets make it plain"
    );
}

#[test]
fn a_call_in_a_value_takes_its_parameters_and_leaves_the_operator() {
    for (value, tokens) in [
        ("Weigh Lever * 2", "call1 2 *"),
        ("Weigh Lever 3 * 2", "call2 2 *"),
        ("Weigh Lever - 3", "call1 3 -"),
        ("Weigh Lever-3", "call1 3 -"),
        ("(Weigh Lever) -3", "call1 3 -"),
        ("Echo -3 - 3", "call1 3 -"),
        ("Weigh Lever, -3", "call2"),
        ("2 * Weigh Lever, 3", "2 call2 *"),
    ] {
        assert_eq!(postfix(value), (tokens.to_owned(), vec![]), "{value}");
    }
}

#[test]
fn what_no_page_shows_is_not_guessed() {
    for (value, what) in [
        ("a == b == c", NotKnown::ComparisonOfAComparison),
        ("a < b != c", NotKnown::ComparisonOfAComparison),
        ("-a", NotKnown::MinusInFront),
        ("- 1", NotKnown::MinusInFront),
        ("2 * -(a)", NotKnown::MinusInFront),
        ("Weigh Lever -3", NotKnown::MinusBehindACall),
        ("Shout", NotKnown::TwoMeanings),
        ("Errand.Echo", NotKnown::TwoMeanings),
    ] {
        let text =
            format!("scn Lamp\nint a\nint b\nint c\nBegin MadeUpTick\nset a to {value}\nEnd");
        let problems = compile(&text).expect_err(value);
        assert_eq!(problems.len(), 1, "{value}");
        assert_eq!(problems[0].what, What::NotKnown(what), "{value}");
        assert_eq!(problems[0].place.line, 6);
    }
}
