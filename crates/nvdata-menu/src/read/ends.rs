// SPDX-License-Identifier: GPL-3.0-only

//! Which element ends where, in a file whose tags do not all have a partner.
//!
//! In a right file both tags of an element have the same name (C1). Menu files of both games and of mods have closing
//! tags with another name, and the program reads those files (C67). An object is closed by the closing tag of an
//! object, and a trait or an operator by that of a trait or an operator.

use super::{INCLUDE, Open};
use crate::doc::{Kind, Node};
use crate::names::{Object, Operator};
use crate::problem::Notes;
use crate::scan::{Piece, Scanner, blank};

/// How many pieces of a file are looked at to find the end of a trait. The longest trait of the two games has far fewer.
const AHEAD: usize = 2000;

/// How many of the elements that are open a closing tag ends, from the innermost one on. Nothing when it ends none.
pub(super) fn how_many(open: &[Open<'_>], nodes: &[Node], name: &str) -> Option<usize> {
    if open.last()?.name == name {
        return Some(1);
    }
    let is_object = |open: &Open<'_>| {
        let kind = open.node.map(|node| nodes[node].kind);
        matches!(kind, Some(Kind::Object(_)))
    };
    let steps = open.iter().rev().take_while(|open| !is_object(open));
    if Object::of(name).is_some() {
        let steps = steps.count();
        return (steps < open.len()).then_some(steps + 1);
    }
    let mut steps = steps.peekable();
    steps.peek()?;
    let named = steps.position(|open| open.name == name);
    Some(named.map_or(1, |place| place + 1))
}

/// Whether the trait that is open has no closing tag. It is asked where an element begins in the trait that is no
/// operator, `first`, which stands behind the scanner already.
pub(super) fn is_missing(scanner: &Scanner<'_>, first: Option<&str>) -> bool {
    let mut ahead = scanner.clone();
    let mut open: Vec<&str> = first.into_iter().collect();
    for _ in 0..AHEAD {
        match ahead.next(&mut Notes::default()) {
            Ok(Some(Piece::Open {
                name,
                attributes,
                empty: false,
            })) if name != INCLUDE => {
                if !closes_itself(name, attributes) || open.pop_if(|last| *last == name).is_none() {
                    open.push(name);
                }
            }
            Ok(Some(Piece::Close { name })) if name != INCLUDE => {
                let is_object = Object::of(name).is_some();
                loop {
                    match open.pop() {
                        // The next one that is left over: that of the object around, or that of the trait.
                        None => return is_object,
                        Some(last) if is_object && Object::of(last).is_none() => {}
                        Some(_) => break,
                    }
                }
            }
            Ok(Some(_)) => {}
            Ok(None) | Err(_) => return false,
        }
    }
    false
}

/// Whether a first tag can be the closing tag of a trait with its name, without the slash. A trait never stands in a trait,
/// while objects and operators stand in others of their name.
pub(super) fn closes_itself(name: &str, attributes: &str) -> bool {
    attributes.trim_matches(blank).is_empty()
        && Object::of(name).is_none()
        && Operator::of(name).is_none()
}
