// SPDX-License-Identifier: GPL-3.0-only

//! One run of one script.

use std::fmt;

use nvdata_resolve::FormId;
use nvdata_script::ir::{Arg, Call, Expr, RefIndex, Token, VarRef, VarSlot};
use nvdata_script::unit::RefSlot;
use nvdata_script::{Function, ValueType};

use super::plan::{Does, Plan};
use super::{Held, Host, Why, rules};
use crate::{CallError, Value, is_the_player};

/// How much one run may do. The limits are of this engine and no rule of the language, so they lie far above what a
/// real script needs. They count work and not time, so a run ends at the same place on every machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The most steps. Every statement is one, and so is every part of an expression and every argument.
    pub steps: u32,
    /// The most values that may wait in one expression.
    pub depth: usize,
}

impl Limits {
    /// The limits of a game.
    pub const DEFAULT: Self = Self {
        steps: 50_000,
        depth: 256,
    };
}

/// Where a script stopped, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stop {
    /// The number of the statement, from 0, as the decoder counts them.
    pub place: u32,
    /// Why it could not go on.
    pub why: Why,
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the script stopped at statement {}: {}",
            self.place, self.why
        )
    }
}

impl std::error::Error for Stop {}

/// What a run came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    /// How many steps it took.
    pub steps: u32,
    /// Where it stopped before its end, when it did.
    pub stop: Option<Stop>,
}

/// Runs every block of this event, from the top of the script to the bottom: `[documented]`, claim C5 of
/// `specs/script/language-script-types-and-blocks.md`. That two blocks of one event both run follows from that claim, and
/// it is a `[hypothesis]` all the same, because the page of claim C5 shows no such script
/// (`observation:script-order-in-a-frame`).
///
/// `references` is the list of references of the script. The run ends at the end of the last block, at a `return`, and at
/// the first statement that cannot be done. What was done before that stays done.
///
/// A `return` ends the whole run and not the block alone. `[hypothesis]`: no page of the language says what it does
/// (`observation:script-order-in-a-frame`).
pub fn run<H: Host>(
    plan: &Plan,
    references: &[RefSlot<FormId>],
    event: u16,
    limits: Limits,
    host: &mut H,
) -> Ran {
    let blocks = plan.blocks.iter().filter(|(of, _)| *of == event);
    let blocks = blocks.map(|(_, steps)| steps.clone());
    run_all(plan, references, blocks, limits, host)
}

/// Runs a result script, whose statements stand in no block: the one of a stage, or of a line of dialogue. The rest is as
/// in [`run`].
pub fn run_result<H: Host>(
    plan: &Plan,
    references: &[RefSlot<FormId>],
    limits: Limits,
    host: &mut H,
) -> Ran {
    run_all(plan, references, [plan.outside.clone()], limits, host)
}

fn run_all<H: Host>(
    plan: &Plan,
    references: &[RefSlot<FormId>],
    blocks: impl IntoIterator<Item = std::ops::Range<usize>>,
    limits: Limits,
    host: &mut H,
) -> Ran {
    let mut run = Run {
        references,
        host,
        limits,
        left: limits.steps,
        waiting: Vec::new(),
    };
    let mut stop = None;
    for steps in blocks {
        match run.block(plan, steps) {
            Ok(true) => {}
            Ok(false) => break,
            Err(at) => {
                stop = Some(at);
                break;
            }
        }
    }
    Ran {
        steps: limits.steps - run.left,
        stop,
    }
}

struct Run<'a, H> {
    references: &'a [RefSlot<FormId>],
    host: &'a mut H,
    limits: Limits,
    /// How many steps are left.
    left: u32,
    /// The values of the expression that is being worked out.
    waiting: Vec<Held>,
}

impl<H: Host> Run<'_, H> {
    /// Runs one block. Returns whether the run goes on behind it.
    fn block(&mut self, plan: &Plan, steps: std::ops::Range<usize>) -> Result<bool, Stop> {
        let mut at = steps.start;
        while at < steps.end {
            let step = &plan.steps[at];
            let place = step.place;
            let next = self.step(&step.does, at + 1);
            match next.map_err(|why| Stop { place, why })? {
                Some(next) => at = next,
                None => return Ok(false),
            }
        }
        Ok(true)
    }

    /// Does one step and says where the block goes on, or nothing when the run is over.
    fn step(&mut self, does: &Does, behind: usize) -> Result<Option<usize>, Why> {
        self.count()?;
        match does {
            Does::Set { target, value } => {
                let value = self.value(value)?;
                self.set(*target, value)?;
            }
            Does::When {
                condition,
                otherwise,
            } => {
                let holds = rules::is_true(self.value(condition)?);
                return Ok(Some(if holds { behind } else { *otherwise }));
            }
            Does::Jump(to) => return Ok(Some(*to)),
            // What a function gives is dropped here. A script calls it for what it does.
            Does::Call(call) => drop(self.call(call)?),
            Does::Return => return Ok(None),
            Does::Damaged => return Err(Why::Damaged),
            Does::TooDeep => return Err(Why::TooDeep(nvdata_script::decode::MAX_NESTING)),
        }
        Ok(Some(behind))
    }

    fn count(&mut self) -> Result<(), Why> {
        let left = self.left.checked_sub(1);
        self.left = left.ok_or(Why::TooManySteps(self.limits.steps))?;
        Ok(())
    }

    /// Works out an expression: a value waits until an operator takes it, and the last one is the result.
    fn value(&mut self, Expr(tokens): &Expr) -> Result<Held, Why> {
        // A call in an expression cannot stand in another one: `[documented]`, claim C18 of
        // `specs/script/language-expressions-and-calls.md`. So one list is enough.
        self.waiting.clear();
        for token in tokens {
            self.count()?;
            let held = match token {
                Token::Num { value, .. } => Held::number(*value)?,
                Token::Var { var } => self.get(*var)?,
                Token::Ref { r } => self.entry(*r)?,
                Token::Call { call } => self.call_for_a_value(call)?,
                Token::Op { op } if op.arity() == 1 => {
                    let held = self.waiting.pop().ok_or(Why::Damaged)?;
                    rules::negate(held)?
                }
                Token::Op { op } => {
                    let right = self.waiting.pop().ok_or(Why::Damaged)?;
                    let left = self.waiting.pop().ok_or(Why::Damaged)?;
                    rules::operate(*op, left, right)?
                }
                Token::Raw { .. } => return Err(Why::Damaged),
            };
            if self.waiting.len() >= self.limits.depth {
                return Err(Why::TooDeep(self.limits.depth));
            }
            self.waiting.push(held);
        }
        let result = self.waiting.pop().ok_or(Why::Damaged)?;
        self.waiting
            .is_empty()
            .then_some(result)
            .ok_or(Why::Damaged)
    }

    /// What an entry of the list of references stands for: a form, or what a variable holds.
    fn entry(&self, RefIndex(number): RefIndex) -> Result<Held, Why> {
        let at = usize::from(number).checked_sub(1);
        let slot = at.and_then(|at| self.references.get(at));
        match slot.ok_or(Why::NoEntry(number))? {
            RefSlot::Form(form) => Ok(Held::Form(*form)),
            RefSlot::Local(index) => self.host.variable(None, *index),
            RefSlot::Unmapped(_) => Err(Why::NoForm(None)),
        }
    }

    /// The form that a call or a variable names. The script stops when the variable is empty: `[documented]`, claim C12
    /// of `specs/script/language-variables-and-values.md`.
    fn form(&self, entry: RefIndex) -> Result<FormId, Why> {
        let form = self.entry(entry)?.as_form()?;
        // The player is built into the game and no plugin has him.
        let is_there = is_the_player(form) || self.host.is_there(form);
        let there = is_there.then_some(form);
        there.ok_or(Why::NoForm(Some(form)))
    }

    fn get(&self, VarRef { on, var }: VarRef) -> Result<Held, Why> {
        match (on, var) {
            (None, VarSlot::Global { global }) => {
                let number = self.host.global(self.entry(global)?.as_form()?)?;
                Held::number(number.into())
            }
            (Some(_), VarSlot::Global { .. }) => Err(Why::Damaged),
            (on, VarSlot::Local { index, .. }) => {
                let of = on.map(|on| self.form(on)).transpose()?;
                self.host.variable(of, index.into())
            }
        }
    }

    fn set(&mut self, VarRef { on, var }: VarRef, value: Held) -> Result<(), Why> {
        match (on, var) {
            (None, VarSlot::Global { global }) => {
                let global = self.entry(global)?.as_form()?;
                self.host.set_global(global, value.as_number()?)
            }
            (Some(_), VarSlot::Global { .. }) => Err(Why::Damaged),
            (on, VarSlot::Local { index, .. }) => {
                let of = on.map(|on| self.form(on)).transpose()?;
                self.host.set_variable(of, index.into(), value)
            }
        }
    }

    /// Calls a function and gives what the expression goes on with: `[documented]`, claim C12 of
    /// `specs/script/language-expressions-and-calls.md`.
    fn call_for_a_value(&mut self, call: &Call) -> Result<Held, Why> {
        match self.call(call)? {
            #[allow(clippy::cast_precision_loss)]
            Value::Int(number) => Held::number(number as f64),
            Value::Float(number) => Held::number(number),
            Value::Form(form) => Ok(form.map_or(Held::NOTHING, Held::Form)),
            Value::Text(_) | Value::Nothing => {
                let row = self.host.functions().by_opcode(call.opcode.into());
                let name = row.map(|row| row.name.clone());
                Err(Why::NoResult(name.unwrap_or_default()))
            }
        }
    }

    /// Calls a function of the table. Its arguments are worked out from the first to the last. `[hypothesis]`: no page
    /// says in which order, and it shows only when one of them cannot be had, because an argument is no call (claim C18
    /// of `specs/script/language-expressions-and-calls.md`).
    fn call(&mut self, call: &Call) -> Result<Value, Why> {
        let opcode = u32::from(call.opcode);
        let on = call.on.map(|on| self.form(on)).transpose()?;
        let mut args = Vec::new();
        for arg in &call.args {
            match arg {
                // The values of a message come behind its parameters, one by one.
                Arg::FormatVars(values) => args.extend(values),
                // The number behind them is for the one who shows the message, and no body takes it yet: `[hypothesis]`,
                // the observation `script-message-values`.
                Arg::Int32(_) => {}
                _ => args.push(arg),
            }
        }
        for _ in &args {
            self.count()?;
        }
        let row = self.host.functions().by_opcode(opcode);
        let row = row.ok_or_else(|| CallError::UnknownFunction(format!("{opcode:#06x}")))?;
        let args = args.into_iter().enumerate();
        let args: Result<Vec<Value>, Why> =
            args.map(|(at, arg)| self.argument(row, at, arg)).collect();
        let args = args?;
        Ok(self.host.call(on, opcode, &args)?)
    }

    /// An argument as the row of the function wants it. A number is rounded down where the row takes a whole one:
    /// `[documented]`, claim C6 of `specs/script/language-variables-and-values.md`.
    fn argument(&self, row: &Function, at: usize, arg: &Arg) -> Result<Value, Why> {
        let held = match arg {
            Arg::Int(number) => Held::Number((*number).into()),
            Arg::Enum(code) => Held::Number((*code).into()),
            Arg::Float(number) => Held::number(*number)?,
            Arg::Ref(entry) => self.entry(*entry)?,
            Arg::Var(var) => self.get(*var)?,
            Arg::Axis(letter) => return Ok(Value::Text(letter.to_string())),
            Arg::String(text) => return Ok(Value::Text(text.clone())),
            Arg::FormatVars(_) | Arg::Int32(_) | Arg::Raw(_) => return Err(Why::Damaged),
        };
        // The table refuses what does not fit the row, and an argument that the row does not have.
        let value = match (row.params.get(at).map(|param| param.ty), held) {
            (Some(ValueType::Int), Held::Number(number)) => Value::Int(rules::integer(number)?),
            (Some(ValueType::Form), Held::NOTHING) => Value::Form(None),
            (_, Held::Number(number)) => Value::Float(number),
            (_, Held::Form(form)) => Value::Form(Some(form)),
        };
        Ok(value)
    }
}
