// SPDX-License-Identifier: GPL-3.0-only

//! The conditions of quests, lines of dialogue and everything else that has a list of them.
//!
//! A [`Condition`] is read from its record once, when the game starts. [`judge`] says whether a list of them holds. It
//! knows no function of the game: whoever joins the domains answers through [`Asks`], and a test answers by hand.
//!
//! The rules are those of `specs/dialogue/conditions-and-topics.md`, and the code names the claim that it follows.

#![forbid(unsafe_code)]

mod condition;
mod judge;

pub use condition::{Comparison, Condition, On, Operand, Parameter};
pub use judge::{Asked, Asks, Doubt, Question, Reach, Unanswered, judge};
