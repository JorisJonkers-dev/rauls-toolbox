// SPDX-License-Identifier: GPL-3.0-only

//! Whether a list of conditions holds.

use std::fmt;

use nvdata_resolve::FormId;

use crate::{Condition, On, Operand, Parameter};

/// What a condition on somebody who does not exist counts as: `[hypothesis]`, claim C12, with the request
/// `dialogue-condition-groups`.
const NOBODY: f32 = 0.0;

/// Whom a list of conditions is about. In a conversation the subject speaks and the target is the player: claim C7.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Asked {
    /// The subject.
    pub subject: Option<FormId>,
    /// The target.
    pub target: Option<FormId>,
}

/// Somebody who is found from the subject.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Whom the subject fights.
    CombatTarget,
    /// What the subject is linked to.
    LinkedReference,
}

/// A call of a function by a condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Question {
    /// The number of the function.
    pub function: u16,
    /// What it is given.
    pub parameters: [Parameter; 2],
    /// On whom it runs. Many functions do not need anybody, such as one that asks for the stage of a quest.
    pub on: Option<FormId>,
    /// Whom the whole list is about.
    pub asked: Asked,
}

/// Why a question has no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unanswered {
    /// Nobody knows this function.
    UnknownFunction,
    /// The function asks about somebody, and there is nobody. It counts as an answer: claim C12.
    Nobody,
    /// The answer is compared with a global that is not there.
    NoGlobal,
}

/// The game, for whoever judges a condition.
///
/// It exists so that the rules about conditions know no function of the game. A question changes nothing: the original
/// has functions that do, and whether it still asks after the first condition that fails is an open question. Here such
/// a function cannot be answered.
pub trait Asks {
    /// The result of a function.
    ///
    /// # Errors
    ///
    /// Returns [`Unanswered::UnknownFunction`], and [`Unanswered::Nobody`] when the function needs somebody.
    fn ask(&self, question: &Question) -> Result<f32, Unanswered>;

    /// What a global variable holds.
    fn global(&self, global: FormId) -> Option<f32>;

    /// Somebody who is found from the subject, or nothing when there is nobody.
    ///
    /// # Errors
    ///
    /// Returns [`Unanswered::UnknownFunction`] when nobody knows how to look for them.
    fn reach(&self, from: FormId, to: Reach) -> Result<Option<FormId>, Unanswered>;
}

/// Why nobody can say whether a list holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Doubt {
    /// The place of the condition in its list, counted from 1.
    pub place: u32,
    /// The function that it asks.
    pub function: u16,
    /// What is missing.
    pub why: Unanswered,
}

impl fmt::Display for Doubt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            place, function, ..
        } = self;
        write!(f, "condition {place} asks function {function}, ")?;
        f.write_str(match self.why {
            Unanswered::UnknownFunction => "which nobody can answer yet",
            Unanswered::Nobody => "and there is nobody to ask",
            Unanswered::NoGlobal => "and compares it with a global that is not there",
        })
    }
}

impl std::error::Error for Doubt {}

/// Whether the list holds: every part of it has to, and neighbours that are joined with OR are one part. An empty list
/// holds. `[documented]` for a group at the start (claims C9 and C10), `[hypothesis]` for one that comes later and for
/// an empty list (claims C11 and C12), with the request `dialogue-condition-groups`.
///
/// It stops at the first part that fails.
///
/// # Errors
///
/// Returns the first [`Doubt`] when the answer hangs on a question that nobody can answer. When the rest of the list
/// settles it, there is no doubt: a list with a part that fails does not hold, whatever the unknown function says.
pub fn judge(conditions: &[Condition], asks: &impl Asks, asked: Asked) -> Result<bool, Doubt> {
    let mut doubt = None;
    let mut place = 0;
    for part in conditions.split_inclusive(|condition| !condition.or_next) {
        let first = place;
        place += part.len();
        let mut unsure = None;
        let holds = part.iter().zip(first + 1..).any(|(condition, place)| {
            let answer = holds(condition, asks, asked);
            answer.unwrap_or_else(|why| {
                unsure.get_or_insert(Doubt {
                    place: u32::try_from(place).unwrap_or(u32::MAX),
                    function: condition.function,
                    why,
                });
                false
            })
        });
        if holds {
            continue;
        }
        let Some(unsure) = unsure else {
            return Ok(false);
        };
        doubt.get_or_insert(unsure);
    }
    doubt.map_or(Ok(true), Err)
}

fn holds(condition: &Condition, asks: &impl Asks, asked: Asked) -> Result<bool, Unanswered> {
    let reach = |to| asked.subject.map_or(Ok(None), |from| asks.reach(from, to));
    let on = match condition.on {
        On::Subject => asked.subject,
        On::Target => asked.target,
        On::Reference(reference) => reference,
        On::CombatTarget => reach(Reach::CombatTarget)?,
        On::LinkedReference => reach(Reach::LinkedReference)?,
    };
    let answer = asks.ask(&Question {
        function: condition.function,
        parameters: condition.parameters,
        on,
        asked,
    });
    let result = match answer {
        Err(Unanswered::Nobody) => NOBODY,
        answer => answer?,
    };
    let value = match condition.value {
        Operand::Number(number) => number,
        Operand::Global(global) => asks.global(global).ok_or(Unanswered::NoGlobal)?,
    };
    Ok(condition.comparison.holds(result, value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Comparison;
    use nvsim_testkit::id;
    use proptest::prelude::*;

    /// Function 0 says no and function 1 yes. Function 2 gives the local id of whom it runs on, and nobody knows the
    /// others.
    struct ByHand;

    impl Asks for ByHand {
        fn ask(&self, question: &Question) -> Result<f32, Unanswered> {
            match question.function {
                0 => Ok(0.0),
                1 => Ok(1.0),
                2 => {
                    let on = question.on.ok_or(Unanswered::Nobody)?;
                    let local = u16::try_from(on.local().get()).unwrap();
                    Ok(f32::from(local))
                }
                _ => Err(Unanswered::UnknownFunction),
            }
        }

        fn global(&self, global: FormId) -> Option<f32> {
            (global == id(0, 9)).then_some(4.0)
        }

        fn reach(&self, from: FormId, to: Reach) -> Result<Option<FormId>, Unanswered> {
            assert_eq!(from, id(0, 3));
            Ok((to == Reach::LinkedReference).then(|| id(0, 5)))
        }
    }

    /// Function `function` gives this number. A letter that is joined with OR to the next one is `true`.
    fn condition(function: u16, value: Operand, or_next: bool) -> Condition {
        Condition {
            function,
            parameters: [Parameter::default(); 2],
            on: On::Subject,
            comparison: Comparison::Equal,
            value,
            or_next,
        }
    }

    /// Conditions on functions that say yes, say no, or that nobody knows.
    fn list(answers: &[(u16, bool)]) -> Vec<Condition> {
        let conditions = answers.iter();
        conditions
            .map(|(function, or_next)| condition(*function, Operand::Number(1.0), *or_next))
            .collect()
    }

    fn holds(conditions: &[Condition]) -> Result<bool, Doubt> {
        let asked = Asked {
            subject: Some(id(0, 3)),
            target: Some(id(0, 4)),
        };
        judge(conditions, &ByHand, asked)
    }

    #[test]
    fn neighbours_joined_with_or_are_one_part_wherever_they_stand() {
        let of = |answers: &[(u16, bool)]| holds(&list(answers)).unwrap();
        assert!(of(&[]));
        assert!(of(&[(1, false), (1, false)]));
        assert!(!of(&[(1, false), (0, false)]));
        // A OR B, C.
        assert!(of(&[(0, true), (1, false), (1, false)]));
        assert!(!of(&[(1, true), (0, false), (0, false)]));
        // A, B OR C.
        assert!(!of(&[(0, false), (0, true), (1, false)]));
        assert!(of(&[(1, false), (0, true), (1, false)]));
        // A mark on the last one joins it to nothing.
        assert!(of(&[(1, false), (1, true)]));
        assert!(!of(&[(1, false), (0, true)]));
    }

    #[test]
    fn a_function_runs_on_whom_the_condition_names() {
        let number = |number| Operand::Number(number);
        let on = |on, value| {
            let mut condition = condition(2, value, false);
            condition.on = on;
            holds(&[condition])
        };
        for (whom, local) in [
            (On::Subject, 3.0),
            (On::Target, 4.0),
            (On::Reference(Some(id(0, 7))), 7.0),
            (On::LinkedReference, 5.0),
            // Nobody counts as 0.
            (On::Reference(None), 0.0),
            (On::CombatTarget, 0.0),
        ] {
            assert_eq!(on(whom, number(local)), Ok(true), "{whom:?}");
            assert_eq!(on(whom, number(99.0)), Ok(false), "{whom:?}");
        }
        assert_eq!(on(On::Target, Operand::Global(id(0, 9))), Ok(true));
        assert_eq!(on(On::Subject, Operand::Global(id(0, 9))), Ok(false));
        let doubt = on(On::Subject, Operand::Global(id(0, 8))).unwrap_err();
        assert_eq!(doubt.why, Unanswered::NoGlobal);
    }

    #[test]
    fn a_question_that_nobody_can_answer_is_named_when_the_answer_hangs_on_it() {
        let doubt = holds(&list(&[(1, false), (7, false), (8, false)])).unwrap_err();
        let told = "condition 2 asks function 7, which nobody can answer yet";
        assert_eq!(doubt.to_string(), told);
        assert_eq!(holds(&list(&[(7, false), (0, false)])), Ok(false));
        assert_eq!(holds(&list(&[(7, true), (1, false)])), Ok(true));
        assert_eq!(holds(&list(&[(7, true), (0, false)])).unwrap_err().place, 1);
    }

    proptest! {
        /// Whatever the unknown functions would say, the judge is right, and he has doubts only where they decide it.
        #[test]
        fn a_doubt_is_there_exactly_when_the_unknown_answers_decide(
            answers in proptest::collection::vec((0_u16..4, any::<bool>()), 0..8)
        ) {
            let settled = |unknown: u16| {
                let known = answers.iter();
                let known: Vec<_> = known.map(|(it, or)| (if *it > 1 { unknown } else { *it }, *or)).collect();
                holds(&list(&known)).unwrap()
            };
            let mixed: Vec<_> = answers.iter().map(|(it, or)| (if *it > 1 { 7 } else { *it }, *or)).collect();
            let (at_worst, at_best) = (settled(0), settled(1));
            let judged = holds(&list(&mixed));
            prop_assert_eq!(judged.ok(), (at_worst == at_best).then_some(at_worst));
        }
    }
}
