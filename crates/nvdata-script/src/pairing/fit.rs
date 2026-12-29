// SPDX-License-Identifier: GPL-3.0-only

//! Whether the text of a script says what its bytes say, statement by statement, and which name stands at each call.
//!
//! The bytes lead: they say what comes next, and the text has to have it there. An expression is compiled in the order in
//! which its values are used (claim C8 of `specs/script/bytecode.md`), and that is the order in which they stand in the
//! text, so its values are compared one by one and its operators in the order the bytes have them.

use super::words::{Bit, Kind, Line, Piece, Text};
use crate::decode::{Decoded, IssueKind};
use crate::ir::{Arg, Call, Expr, Marker, Op, Program, Stmt, Token, VarRef, VarSlot};
use crate::table::FunctionTable;
use crate::unit::VarDecl;

/// The function that makes a value of a whole expression of the extender: `xnvse-arrays-3.md`.
const TAKES_AN_EXPRESSION: &str = "eval";
/// The numbers of the game's own functions end before this one: `[documented]`, `NVSE Opcode Base` of the GECK wiki.
pub(super) const FIRST_OF_THE_EXTENDER: u16 = 0x1400;

/// Why a text does not fit its bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Misfit {
    /// It is of the second language of the extender, which is not read here.
    SecondLanguage,
    /// It has other statements, or has them in another order.
    Statements,
    /// A condition or a value that is set has other parts.
    Expression,
    /// A function is given something else.
    Arguments,
}

impl Misfit {
    /// Every reason.
    pub const ALL: [Self; 4] = [
        Self::SecondLanguage,
        Self::Statements,
        Self::Expression,
        Self::Arguments,
    ];

    /// What the report says of it.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::SecondLanguage => "the text is of the second language of the extender",
            Self::Statements => "the text has other statements",
            Self::Expression => "a condition or a value has other parts",
            Self::Arguments => "a function is given something else",
        }
    }
}

/// A statement of the bytes.
pub(super) enum Step<'p> {
    ScriptName,
    Begin(u16, &'p [Arg]),
    End,
    Set(VarRef, &'p Expr),
    If(&'p Expr),
    ElseIf(&'p Expr),
    Else,
    EndIf,
    Return,
    Call(&'p Call),
}

/// The statements of a decoded script in their order, or `None` when something of it could not be read or its order is not
/// certain.
pub(super) fn steps(decoded: &Decoded) -> Option<Vec<Step<'_>>> {
    let Program {
        script_name,
        blocks,
        top,
    } = &decoded.program;
    // The decoder goes on after these, and what it made of the rest is a guess.
    let is_damaged = |kind| {
        matches!(
            kind,
            IssueKind::RawToken
                | IssueKind::RawStatement
                | IssueKind::MisplacedScriptName
                | IssueKind::BeginInsideBlock
                | IssueKind::IfOpenAtBegin
                | IssueKind::EndWithoutBegin
                | IssueKind::IfOpenAtEnd
                | IssueKind::BlockLengthMismatch
                | IssueKind::UnterminatedBlock
                | IssueKind::UnterminatedIf
                | IssueKind::NestedTooDeep
        )
    };
    let mixed = !blocks.is_empty() && !top.is_empty();
    if mixed || decoded.report.issues.iter().any(|one| is_damaged(one.kind)) {
        return None;
    }
    let mut steps = Vec::new();
    if *script_name {
        steps.push(Step::ScriptName);
    }
    add_steps(top, &mut steps);
    for block in blocks {
        steps.push(Step::Begin(
            block.event,
            block.params.as_deref().unwrap_or_default(),
        ));
        add_steps(&block.body, &mut steps);
        steps.push(Step::End);
    }
    Some(steps)
}

/// The decoder nests no deeper than its limit, so this does not either.
fn add_steps<'p>(statements: &'p [Stmt], steps: &mut Vec<Step<'p>>) {
    for statement in statements {
        match statement {
            Stmt::Set { target, expr } => steps.push(Step::Set(*target, expr)),
            Stmt::If { arms, otherwise } => {
                for (at, arm) in arms.iter().enumerate() {
                    steps.push(if at == 0 {
                        Step::If(&arm.cond)
                    } else {
                        Step::ElseIf(&arm.cond)
                    });
                    add_steps(&arm.body, steps);
                }
                if let Some(otherwise) = otherwise {
                    steps.push(Step::Else);
                    add_steps(otherwise, steps);
                }
                steps.push(Step::EndIf);
            }
            Stmt::Return => steps.push(Step::Return),
            Stmt::Call { call } => steps.push(Step::Call(call)),
            Stmt::Unmatched { marker, cond, .. } => steps.push(match (marker, cond) {
                (Marker::ElseIf, Some(cond)) => Step::ElseIf(cond),
                (Marker::EndIf, _) => Step::EndIf,
                _ => Step::Else,
            }),
            // It has an issue of its own, so nobody comes here with one.
            Stmt::Raw { .. } => {}
        }
    }
}

/// Every call of the statements, in their order, without those inside the arguments of another.
pub(super) fn calls<'p>(steps: &[Step<'p>]) -> Vec<&'p Call> {
    let of_expr = |expr: &'p Expr| {
        expr.0.iter().filter_map(|token| match token {
            Token::Call { call } => Some(call),
            _ => None,
        })
    };
    let mut calls = Vec::new();
    for step in steps {
        match step {
            Step::Set(_, expr) | Step::If(expr) | Step::ElseIf(expr) => calls.extend(of_expr(expr)),
            Step::Call(call) => calls.push(*call),
            _ => {}
        }
    }
    calls
}

/// The bytes of the arguments that the decoder could not read, of any call, and the place of that argument: from it to
/// the end of the parameter block, nothing is read.
pub(super) fn unread_at(call: &Call) -> Option<(usize, &[u8])> {
    call.args
        .iter()
        .enumerate()
        .find_map(|(at, arg)| match arg {
            Arg::Raw(bytes) => Some((at, bytes.as_slice())),
            _ => None,
        })
}

/// The bytes of the arguments that the decoder could not read, of any call.
pub(super) fn unread(call: &Call) -> Option<&[u8]> {
    unread_at(call).map(|(_, bytes)| bytes)
}

/// A call that is in the bytes and in the text.
#[cfg_attr(test, derive(Debug))]
pub(super) struct Fitted<'t, 'p> {
    /// The name, unless the statement is the short form of one that has a name.
    pub name: Option<&'t str>,
    pub number: u16,
    /// More stands behind the arguments than the bytes have. The compiler of the game leaves it out: `[observed]`, 205
    /// scripts in the files of the two games compared with their bytes. A text that was changed later looks the same, so
    /// one such call proves nothing.
    pub has_more: bool,
    /// What the text gives to the function and the bytes of it, when nobody but the extender can read them.
    pub inside: Option<(Vec<Bit<'t>>, &'p [u8])>,
}

type Fits<T> = Result<T, Misfit>;

/// Every call of a script whose text fits its bytes.
pub(super) fn fit<'t, 'p>(
    text: &Text<'t>,
    steps: &[Step<'p>],
    variables: &[VarDecl],
    table: &FunctionTable,
) -> Fits<Vec<Fitted<'t, 'p>>> {
    if text.second_language {
        return Err(Misfit::SecondLanguage);
    }
    let mut both = Both {
        text,
        variables,
        table,
        calls: Vec::new(),
    };
    let mut steps = steps.iter();
    // No statement begins like an unknown line, and the compiler of the game leaves it out: `[observed]`, 21 scripts of the
    // two games, most of them with a row of `=` or `-`.
    let has_a_statement = |line: &&Line<'_>| !matches!(line.kind, Kind::Variable | Kind::Unknown);
    for line in text.lines.iter().filter(has_a_statement) {
        both.statement(line, steps.next().ok_or(Misfit::Statements)?)?;
    }
    match steps.next() {
        None => Ok(both.calls),
        Some(_) => Err(Misfit::Statements),
    }
}

/// One word, or two with a dot between them.
struct Named<'t> {
    owner: Option<&'t str>,
    name: &'t str,
    /// The place after it.
    ends: usize,
}

fn named<'t>(bits: &[Bit<'t>], at: usize) -> Option<Named<'t>> {
    let word = |at: usize| bits.get(at).and_then(Bit::word);
    let has_dot = |at: usize| bits.get(at).is_some_and(|bit| bit.is_sign("."));
    let first = word(at)?;
    if !has_dot(at + 1) {
        return Some(Named {
            owner: None,
            name: first,
            ends: at + 1,
        });
    }
    let name = word(at + 2).filter(|_| !has_dot(at + 3))?;
    Some(Named {
        owner: Some(first),
        name,
        ends: at + 3,
    })
}

struct Both<'a, 't, 'p> {
    text: &'a Text<'t>,
    variables: &'a [VarDecl],
    table: &'a FunctionTable,
    calls: Vec<Fitted<'t, 'p>>,
}

impl<'t, 'p> Both<'_, 't, 'p> {
    fn statement(&mut self, line: &Line<'t>, step: &Step<'p>) -> Fits<()> {
        let bits = &line.bits;
        match (line.kind, step) {
            (Kind::ScriptName, Step::ScriptName)
            | (Kind::End, Step::End)
            | (Kind::Else, Step::Else)
            | (Kind::EndIf, Step::EndIf)
            | (Kind::Return, Step::Return) => Ok(()),
            (Kind::Begin, Step::Begin(event, args)) => self.block(bits, *event, args),
            (Kind::If, Step::If(expr)) | (Kind::ElseIf, Step::ElseIf(expr)) => {
                self.expression(bits, expr)
            }
            (Kind::Set, Step::Set(target, expr)) => {
                let to = named(bits, 0).filter(|name| self.is_variable(name, *target));
                let to = to.ok_or(Misfit::Expression)?.ends;
                match bits.get(to).and_then(Bit::word) {
                    Some(word) if word.eq_ignore_ascii_case("to") => {
                        self.expression(&bits[to + 1..], expr)
                    }
                    _ => Err(Misfit::Expression),
                }
            }
            (Kind::Call, Step::Call(call)) => {
                let ends = self.call(bits, 0, call, false)?;
                if let Some(call) = self.calls.last_mut() {
                    call.has_more = ends < bits.len();
                }
                Ok(())
            }
            (Kind::Store, Step::Call(call)) if call.opcode >= FIRST_OF_THE_EXTENDER => {
                let bytes = unread(call).ok_or(Misfit::Statements)?;
                self.calls.push(Fitted {
                    name: None,
                    number: call.opcode,
                    has_more: false,
                    inside: Some((bits.clone(), bytes)),
                });
                Ok(())
            }
            _ => Err(Misfit::Statements),
        }
    }

    /// The line of a `Begin`. What stands in curly brackets are the variables of a function.
    fn block(&self, bits: &[Bit<'t>], event: u16, args: &[Arg]) -> Fits<()> {
        // The name of the event comes first, any name of its row. A code that no row names says nothing
        // against the text.
        if let Some(row) = self.table.block_event(event) {
            let is_it = bits
                .first()
                .and_then(Bit::word)
                .is_some_and(|word| row.names().any(|name| word.eq_ignore_ascii_case(name)));
            if !is_it {
                return Err(Misfit::Statements);
            }
        }
        let is_read = !args.iter().any(|arg| matches!(arg, Arg::Raw(_)));
        if !is_read || bits.iter().any(|bit| bit.is_sign("{")) {
            return Ok(());
        }
        // The arguments stand behind the name.
        if self.arguments(bits, 1, args)? == bits.len() {
            Ok(())
        } else {
            Err(Misfit::Arguments)
        }
    }

    fn is_variable(&self, name: &Named<'_>, variable: VarRef) -> bool {
        let is_of_another = name.owner.is_some();
        match variable.var {
            VarSlot::Global { .. } => !is_of_another,
            VarSlot::Local { .. } if variable.on.is_some() => is_of_another,
            VarSlot::Local { index, .. } => {
                let mut its = self.variables.iter();
                let its = its.find(|one| one.index == u32::from(index));
                // Bytes without names of variables say nothing against the text.
                let is_it = its.is_none_or(|one| {
                    one.name.is_empty() || one.name.eq_ignore_ascii_case(name.name)
                });
                !is_of_another && is_it
            }
        }
    }

    fn expression(&mut self, bits: &[Bit<'t>], expr: &'p Expr) -> Fits<()> {
        let mut values = Vec::new();
        for token in &expr.0 {
            if !matches!(token, Token::Op { .. }) {
                values.push(token);
            }
        }
        let mut values = values.into_iter();
        // The text as the bytes have it: a value where it stands, and an operator behind the values it takes, so a
        // tighter operator or a bracket in front of it moves the operator back. The ranks are those of the plain
        // language, as `nvdata-script-compile` ranks them, and the operators group from the left.
        let mut its = Vec::new();
        // An operator waits here for the values behind it; `None` is an open bracket under it.
        let mut stack: Vec<Option<Op>> = Vec::new();
        // A value comes next, and not an operator.
        let mut a_value = true;
        let mut at = 0;
        while let Some(bit) = bits.get(at) {
            match bit.piece {
                Piece::Sign("(") if a_value => stack.push(None),
                Piece::Sign(")") if !a_value => {
                    // Everything since the bracket stands behind its values.
                    loop {
                        match stack.pop() {
                            Some(Some(op)) => its.push(Part::Op(op)),
                            Some(None) => break,
                            None => return Err(Misfit::Expression),
                        }
                    }
                }
                Piece::Sign("-") if a_value => stack.push(Some(Op::Neg)),
                Piece::Sign(sign) if !a_value => {
                    let Some(op) = Op::parse(sign) else {
                        return Err(Misfit::Expression);
                    };
                    while matches!(stack.last(), Some(Some(top)) if rank(*top) >= rank(op)) {
                        if let Some(Some(top)) = stack.pop() {
                            its.push(Part::Op(top));
                        }
                    }
                    stack.push(Some(op));
                    a_value = true;
                }
                _ if a_value => {
                    let value = values.next().ok_or(Misfit::Expression)?;
                    at = self.value(bits, at, value)?;
                    its.push(Part::Value);
                    a_value = false;
                    continue;
                }
                _ => return Err(Misfit::Expression),
            }
            at += 1;
        }
        while let Some(top) = stack.pop() {
            match top {
                Some(op) => its.push(Part::Op(op)),
                // A bracket that was never closed.
                None => return Err(Misfit::Expression),
            }
        }
        let theirs = expr.0.iter().map(|token| match token {
            Token::Op { op } => Part::Op(*op),
            _ => Part::Value,
        });
        if a_value || values.next().is_some() || !its.iter().copied().eq(theirs) {
            return Err(Misfit::Expression);
        }
        Ok(())
    }

    /// A value of an expression. Gives the place after it.
    fn value(&mut self, bits: &[Bit<'t>], at: usize, value: &'p Token) -> Fits<usize> {
        let name = named(bits, at);
        let ends = match value {
            Token::Call { call } => return self.call(bits, at, call, true),
            Token::Num { value, .. } => {
                matches!(bits[at].piece, Piece::Number(number) if is_near(number, *value))
                    .then_some(at + 1)
            }
            Token::Var { var } => name
                .filter(|name| self.is_variable(name, *var))
                .map(|name| name.ends),
            Token::Ref { .. } => name
                .filter(|name| name.owner.is_none())
                .map(|name| name.ends),
            Token::Op { .. } | Token::Raw { .. } => None,
        };
        ends.ok_or(Misfit::Expression)
    }

    /// A call with what it is given. Gives the place after it.
    fn call(
        &mut self,
        bits: &[Bit<'t>],
        at: usize,
        call: &'p Call,
        in_expression: bool,
    ) -> Fits<usize> {
        let other = if in_expression {
            Misfit::Expression
        } else {
            Misfit::Statements
        };
        let name = named(bits, at).ok_or(other)?;
        let is_variable = |word: &str| self.text.variables.contains(&word.to_ascii_lowercase());
        let on_variable = name.owner.is_none() && is_variable(name.name);
        if name.owner.is_some() != call.on.is_some() || on_variable {
            return Err(other);
        }
        let mut fitted = Fitted {
            name: Some(name.name),
            number: call.opcode,
            has_more: false,
            inside: None,
        };
        let ends = if let Some((raw_at, bytes)) = unread_at(call) {
            // What the decoder read stands before the unread bytes, and the text has to have it there.
            let at = self.arguments(bits, name.ends, &call.args[..raw_at])?;
            let all = !in_expression || name.name.eq_ignore_ascii_case(TAKES_AN_EXPRESSION);
            let ends = if all {
                bits.len()
            } else {
                arguments_end(bits, at)
            };
            let given = &bits[at..ends];
            // Behind the read arguments, only a quote or a list says what the bytes have.
            let is_said = has_every_quote(given, bytes) || is_a_word_of_a_list(given, bytes);
            if !is_said {
                return Err(Misfit::Arguments);
            }
            fitted.inside = Some((given.to_vec(), bytes));
            ends
        } else {
            self.arguments(bits, name.ends, &call.args)?
        };
        self.calls.push(fitted);
        Ok(ends)
    }

    /// Arguments that the decoder could read, one after the other. Gives the place after them.
    fn arguments(&self, bits: &[Bit<'t>], mut at: usize, args: &[Arg]) -> Fits<usize> {
        for arg in args {
            at = match arg {
                Arg::FormatVars(args) => self.arguments(bits, at, args)?,
                // The compiler adds it, and the text can have it behind the values of a message: `[observed]`, the
                // observation `script-message-values`.
                Arg::Int32(number) => {
                    let behind = at + usize::from(bits.get(at).is_some_and(|bit| bit.is_sign(",")));
                    let own = self.argument(bits, behind, &Arg::Int(*number));
                    own.unwrap_or(at)
                }
                arg => {
                    let at = at + usize::from(bits.get(at).is_some_and(|bit| bit.is_sign(",")));
                    self.argument(bits, at, arg).ok_or(Misfit::Arguments)?
                }
            };
        }
        Ok(at)
    }

    fn argument(&self, bits: &[Bit<'t>], at: usize, arg: &Arg) -> Option<usize> {
        let first = bits.get(at)?;
        let is_negative = first.is_sign("-");
        let number = match bits.get(at + usize::from(is_negative))?.piece {
            Piece::Number(number) if is_negative => Some((-number, at + 2)),
            Piece::Number(number) => Some((number, at + 1)),
            _ => None,
        };
        let name = named(bits, at);
        let single = || first.word().map(|_| at + 1);
        match arg {
            // A whole number is asked for: the fraction is cut off.
            Arg::Int(value) => number
                .filter(|(number, _)| is_near(number.trunc(), f64::from(*value)))
                .map(|(_, ends)| ends),
            Arg::Float(value) => number
                .filter(|(number, _)| is_near(*number, *value))
                .map(|(_, ends)| ends),
            // The name of a form can stand in quotes too, and a word of a list: `[observed]`, two scripts of the two games
            // and the observation `script-words-as-they-are`.
            Arg::Ref(_) | Arg::Enum(_) if matches!(first.piece, Piece::Quoted(_)) => Some(at + 1),
            Arg::Ref(_) => name
                .filter(|name| name.owner.is_none())
                .map(|name| name.ends),
            Arg::Var(variable) => name
                .filter(|name| self.is_variable(name, *variable))
                .map(|name| name.ends),
            Arg::Enum(_) => number.map(|(_, ends)| ends).or_else(single),
            Arg::Axis(axis) => first
                .word()
                .filter(|word| word.eq_ignore_ascii_case(&axis.to_string()))
                .map(|_| at + 1),
            Arg::String(text) => match first.piece {
                Piece::Quoted(own) => (own == text).then_some(at + 1),
                _ => single(),
            },
            Arg::FormatVars(_) | Arg::Int32(_) | Arg::Raw(_) => None,
        }
    }
}

/// A part of the text of an expression, in the order of the bytes: a value, or an operator behind its values.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Value,
    Op(Op),
}

/// The rank of an operator of the plain language: a higher one is worked out first. As `nvdata-script-compile`
/// ranks them in `value.rs`: a product before a sum, a sum before a comparison, a comparison before `&&` and
/// before `||` (each `[documented]`, the pages named there), `||` before `&&` (`[observed]`, the observation
/// `script-operator-order`), and the operators of one rank from left to right.
fn rank(op: Op) -> u8 {
    match op {
        Op::And => 1,
        Op::Or => 2,
        Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge => 3,
        Op::Add | Op::Sub => 4,
        Op::Mul | Op::Div | Op::Mod => 5,
        Op::Neg => 6,
    }
}

/// Nearly the same number: a text can have more digits than are kept.
fn is_near(one: f64, other: f64) -> bool {
    (one - other).abs() <= 1e-6 * one.abs().max(1.0)
}

/// The place after the arguments of a call inside an expression: before the operator or the closing bracket that comes
/// next.
fn arguments_end(bits: &[Bit<'_>], from: usize) -> usize {
    let mut open = 0_usize;
    for (at, bit) in bits.iter().enumerate().skip(from) {
        let Piece::Sign(sign) = bit.piece else {
            continue;
        };
        // `Foo -1` gives the function a number, and `Foo - 1` does not.
        let is_of_a_number =
            sign == "-" && !bit.touches && bits.get(at + 1).is_some_and(|next| next.touches);
        match sign {
            "(" | "[" | "{" => open += 1,
            ")" | "]" | "}" if open > 0 => open -= 1,
            ")" => return at,
            _ if open == 0 && !is_of_a_number && Op::parse(sign).is_some() => return at,
            _ => {}
        }
    }
    bits.len()
}

/// Whether the bytes have every text in quotes. Only those of plain letters are looked for, because the others are stored
/// in the code page of the file.
fn has_every_quote(bits: &[Bit<'_>], bytes: &[u8]) -> bool {
    bits.iter().all(|bit| match bit.piece {
        Piece::Quoted(text) if text.is_ascii() && !text.is_empty() => bytes
            .windows(text.len())
            .any(|some| some == text.as_bytes()),
        _ => true,
    })
}

/// Whether a text in quotes is a word of a list, and the bytes have its number in that list: two bytes, and then the whole
/// numbers that follow it in the text: `[observed]` for two functions, in 40 scripts of the two games.
fn is_a_word_of_a_list(bits: &[Bit<'_>], bytes: &[u8]) -> bool {
    let (Some((first, others)), Some(mut bytes)) = (bits.split_first(), bytes.get(2..)) else {
        return false;
    };
    for bit in others.iter().filter(|bit| !bit.is_sign(",")) {
        let Some(([b'n', value @ ..], rest)) = bytes.split_first_chunk::<5>() else {
            return false;
        };
        let value = f64::from(i32::from_le_bytes(*value));
        if !matches!(bit.piece, Piece::Number(number) if is_near(number, value)) {
            return false;
        }
        bytes = rest;
    }
    matches!(first.piece, Piece::Quoted(_)) && bytes.is_empty()
}
