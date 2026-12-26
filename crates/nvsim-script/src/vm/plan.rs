// SPDX-License-Identifier: GPL-3.0-only

//! A program as a list of steps, each with its place in the script.

use nvdata_script::decode::MAX_NESTING;
use nvdata_script::ir::{Block, Call, Expr, Marker, Program, Stmt, VarRef};

/// A program that is ready to run: the statements of all blocks in one list, with jumps in the place of `if`.
///
/// It exists so that a run is one loop, whatever the program looks like: nothing in it calls itself, and every step has
/// the number of the statement that it comes from.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Plan {
    /// The steps outside every block.
    pub(super) outside: std::ops::Range<usize>,
    /// The event of every block and its steps, in the order of the script.
    pub(super) blocks: Vec<(u16, std::ops::Range<usize>)>,
    pub(super) steps: Vec<Step>,
}

/// One step.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Step {
    /// The number of its statement, from 0, as the decoder counts them: the name of the script, `Begin`, `End` and
    /// every line of an `if` count too.
    pub place: u32,
    pub does: Does,
}

/// What a step does.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Does {
    Set {
        target: VarRef,
        value: Expr,
    },
    /// Goes on behind it when the condition holds, and at the step `otherwise` when it does not.
    When {
        condition: Expr,
        otherwise: usize,
    },
    Jump(usize),
    Call(Call),
    Return,
    /// Nobody can read the statement.
    Damaged,
    /// The statements here stand in too many blocks.
    TooDeep,
}

impl Plan {
    /// The steps of a program. Statements outside every block belong to no event: only a result script has them, and that
    /// has nothing else.
    #[must_use]
    pub fn new(program: Program) -> Self {
        let mut plan = Self::default();
        let mut place = u32::from(program.script_name);
        plan.block(program.top, &mut place, 1);
        plan.outside = 0..plan.steps.len();
        for Block { event, body, .. } in program.blocks {
            let from = plan.steps.len();
            place = place.saturating_add(1);
            plan.block(body, &mut place, 1);
            place = place.saturating_add(1);
            plan.blocks.push((event, from..plan.steps.len()));
        }
        plan
    }

    /// Whether the script has a block for this event.
    #[must_use]
    pub fn has(&self, event: u16) -> bool {
        self.blocks.iter().any(|(of, _)| *of == event)
    }

    fn push(&mut self, place: u32, does: Does) -> usize {
        self.steps.push(Step { place, does });
        self.steps.len() - 1
    }

    fn block(&mut self, body: Vec<Stmt>, place: &mut u32, depth: usize) {
        if depth > MAX_NESTING {
            self.push(*place, Does::TooDeep);
            count(&body, place);
            return;
        }
        for statement in body {
            let here = *place;
            *place = place.saturating_add(1);
            match statement {
                Stmt::Set { target, expr } => {
                    let value = expr;
                    self.push(here, Does::Set { target, value });
                }
                Stmt::Call { call } => {
                    self.push(here, Does::Call(call));
                }
                Stmt::Return => {
                    self.push(here, Does::Return);
                }
                Stmt::If { arms, otherwise } => {
                    self.arms(arms, otherwise, here, place, depth);
                }
                // An `endif` with nothing open closes nothing. `[hypothesis]`: that the original goes on there is not
                // known (`observation:script-order-in-a-frame`).
                Stmt::Unmatched {
                    marker: Marker::EndIf,
                    ..
                } => {}
                Stmt::Unmatched { .. } | Stmt::Raw { .. } => {
                    self.push(here, Does::Damaged);
                }
            }
        }
    }

    /// The first arm whose condition holds runs, then the script goes on behind the `endif`: `[documented]`, claim C5
    /// of `specs/script/language-expressions-and-calls.md`. `place` is behind the `if` and ends behind the `endif`.
    fn arms(
        &mut self,
        arms: Vec<nvdata_script::ir::Arm>,
        otherwise: Option<Vec<Stmt>>,
        first: u32,
        place: &mut u32,
        depth: usize,
    ) {
        let mut ends = Vec::new();
        for (at, arm) in arms.into_iter().enumerate() {
            let here = if at == 0 { first } else { *place };
            if at > 0 {
                *place = place.saturating_add(1);
            }
            let condition = arm.cond;
            let test = self.push(
                here,
                Does::When {
                    condition,
                    otherwise: usize::MAX,
                },
            );
            self.block(arm.body, place, depth + 1);
            ends.push(self.push(here, Does::Jump(usize::MAX)));
            let behind = self.steps.len();
            if let Does::When { otherwise, .. } = &mut self.steps[test].does {
                *otherwise = behind;
            }
        }
        if let Some(body) = otherwise {
            *place = place.saturating_add(1);
            self.block(body, place, depth + 1);
        }
        *place = place.saturating_add(1);
        let behind = self.steps.len();
        for end in ends {
            self.steps[end].does = Does::Jump(behind);
        }
    }
}

/// Moves `place` behind these statements, which get no steps. It does not call itself deeper than the decoder nests.
fn count(body: &[Stmt], place: &mut u32) {
    for statement in body {
        *place = place.saturating_add(1);
        if let Stmt::If { arms, otherwise } = statement {
            for (at, arm) in arms.iter().enumerate() {
                *place = place.saturating_add(u32::from(at > 0));
                count(&arm.body, place);
            }
            if let Some(body) = otherwise {
                *place = place.saturating_add(1);
                count(body, place);
            }
            *place = place.saturating_add(1);
        }
    }
}
