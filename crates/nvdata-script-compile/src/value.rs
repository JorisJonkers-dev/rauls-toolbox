// SPDX-License-Identifier: GPL-3.0-only

//! Expressions: the words of a value as the postfix tokens of a program.

use std::hash::Hash;

use nvdata_script::ValueType;
use nvdata_script::decode::MAX_NESTING;
use nvdata_script::ir::{Expr, Op, Token, VarRef};

use crate::known::Named;
use crate::problem::{NotKnown, Note, Order, Problem, What};
use crate::scope::{Cursor, Meaning, Scope, wrong};
use crate::words::{Kind, Place, Sign, Word};

/// The rank of an operator of the plain language. A higher one is worked out first.
///
/// No page ranks them. Examples of plain scripts on public pages show these steps, each `[documented]`:
///
/// - a product before a sum: <https://geckwiki.com/index.php?title=Scripting_Tutorial:_Working_with_FormLists>, where a
///   place is a first place plus a distance times a count;
/// - a sum before a comparison: <https://geckwiki.com/index.php?title=Adding_an_Options_Menu>;
/// - a comparison before `&&`: <https://geckwiki.com/index.php?title=SayToDone> and
///   <https://geckwiki.com/index.php?title=GetNVSERevision>;
/// - a comparison before `||`: <https://geckwiki.com/index.php?title=Useful_Scripts>.
///
/// `||` before `&&` is [`Order::OrBeforeAnd`], `[observed]`. The extended language has more operators and a table of
/// its own (xnvse-expressions C3 to C5).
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

/// Whether `(a first b) second c` is another value than `a first (b second c)`, for two operators of one rank.
fn order_matters(first: Op, second: Op) -> bool {
    match first {
        Op::Add | Op::And | Op::Or => false,
        Op::Mul => second == Op::Mod,
        _ => true,
    }
}

/// What is begun in a value and not at its end.
#[derive(Clone, Copy)]
enum Waits {
    /// An open bracket.
    Bracket,
    /// An operator whose right side is not read to its end, and the operator that was worked out last in its left side.
    Op {
        op: Op,
        place: Place,
        left: Option<Op>,
    },
}

impl<'a, F: Copy + Eq + Hash> Scope<'_, 'a, F> {
    /// Reads the rest of a line as one value.
    pub fn value(&mut self, cursor: &mut Cursor<'_, 'a>) -> Result<Expr, Problem> {
        let mut tokens = Vec::new();
        self.operation(cursor, &mut tokens)?;
        match cursor.peek() {
            None => Ok(Expr(tokens)),
            Some(word) if word.is_sign(Sign::Close) => Err(wrong(&word, What::NothingOpen("("))),
            Some(_) => Err(cursor.expected("an operator or the end of the line")),
        }
    }

    /// Reads values with operators and brackets between them. What is not worked out yet waits in a list and not in calls
    /// of this function, so the depth of a line needs no stack.
    fn operation(
        &mut self,
        cursor: &mut Cursor<'_, 'a>,
        out: &mut Vec<Token>,
    ) -> Result<(), Problem> {
        let mut waiting: Vec<Waits> = Vec::new();
        let mut open = 0;
        loop {
            while let Some(word) = cursor.peek().filter(|word| word.is_sign(Sign::Open)) {
                if open >= MAX_NESTING {
                    return Err(wrong(&word, What::TooDeep));
                }
                open += 1;
                waiting.push(Waits::Bracket);
                cursor.next();
            }
            self.operand(cursor, out)?;
            // The operator that is worked out last in the value so far, unless brackets are around it.
            let mut last: Option<Op> = None;
            loop {
                let next = operator(cursor);
                let lowest = next.map_or(0, |(_, op)| rank(op));
                while let Some(&Waits::Op { op, place, left }) = waiting.last()
                    && rank(op) >= lowest
                {
                    if op == Op::And && (left == Some(Op::Or) || last == Some(Op::Or)) {
                        self.note(place, Order::OrBeforeAnd);
                    }
                    waiting.pop();
                    out.push(Token::Op { op });
                    last = Some(op);
                }
                if let Some((word, op)) = next {
                    if let Some(before) = last.filter(|&before| rank(before) == rank(op)) {
                        if rank(op) == rank(Op::Eq) {
                            let what = What::NotKnown(NotKnown::ComparisonOfAComparison);
                            return Err(wrong(&word, what));
                        }
                        if order_matters(before, op) {
                            self.note(word.place, Order::LeftToRight);
                        }
                    }
                    cursor.next();
                    let place = word.place;
                    waiting.push(Waits::Op {
                        op,
                        place,
                        left: last,
                    });
                    break;
                }
                // Only a bracket can wait here, because without a next operator all others are worked out.
                if waiting.pop().is_none() {
                    return Ok(());
                }
                if !cursor.sign(Sign::Close) {
                    return Err(cursor.expected("an operator or `)`"));
                }
                open -= 1;
                last = None;
            }
        }
    }

    /// Notes an order, once for each line.
    fn note(&mut self, place: Place, order: Order) {
        let last = self.notes.iter().rev();
        let mut same_line = last.take_while(|note| note.place.line == place.line);
        if !same_line.any(|note| note.order == order) {
            self.notes.push(Note { place, order });
        }
    }

    /// Reads a number, a variable or a call.
    fn operand(
        &mut self,
        cursor: &mut Cursor<'_, 'a>,
        out: &mut Vec<Token>,
    ) -> Result<(), Problem> {
        let Some(word) = cursor.peek() else {
            return Err(cursor.expected("a value"));
        };
        match word.kind {
            Kind::Number => {
                cursor.next();
                out.push(number(&word)?);
            }
            // `[documented]`: a number below 0 stands behind an operator and at the start of a value on
            // https://geckwiki.com/index.php?title=Useful_Scripts. That a program holds it as a number and a
            // negation is `[hypothesis]`, bytecode C8.
            Kind::Sign(Sign::Op(Op::Sub)) => {
                let below_zero = number_below_zero(cursor)
                    .ok_or_else(|| wrong(&word, What::NotKnown(NotKnown::MinusInFront)))?;
                out.push(number(&below_zero)?);
                out.push(Token::Op { op: Op::Neg });
            }
            Kind::Name => {
                cursor.next();
                let token = self.named(&word, cursor)?;
                out.push(token);
            }
            // Only the extended language calculates with texts: xnvse-expressions C15.
            Kind::Text => return Err(wrong(&word, What::Extended)),
            Kind::Sign(_) | Kind::Comment => return Err(cursor.expected("a value")),
        }
        Ok(())
    }

    /// The value that begins with a name.
    fn named(&mut self, word: &Word<'a>, cursor: &mut Cursor<'_, 'a>) -> Result<Token, Problem> {
        if cursor.point() {
            let member = cursor.name("a function or a variable behind the point")?;
            let token = self.member(word, &member, cursor)?;
            if cursor.peek().is_some_and(|next| next.joined) && cursor.sign(Sign::Point) {
                // Only the extended language has a second point: xnvse-loops-and-language C18.
                return Err(wrong(&member, What::Extended));
            }
            return Ok(token);
        }
        match self.meaning(word)? {
            Meaning::Variable(variable) => Ok(Token::Var {
                var: variable.place(),
            }),
            Meaning::Form(form) => Ok(Token::Ref {
                r: self.form(form, word)?,
            }),
            Meaning::Global(form) => Ok(Token::Var {
                var: self.global(form, word)?,
            }),
            Meaning::Function(row) => {
                if row.returns == ValueType::Nothing {
                    return Err(wrong(word, What::GivesNothing));
                }
                let call = self.call(None, row, word, cursor, true)?;
                Ok(Token::Call { call })
            }
        }
    }

    /// `owner.member`: a call on a reference, or a variable of another script.
    fn member(
        &mut self,
        owner: &Word<'a>,
        member: &Word<'a>,
        cursor: &mut Cursor<'_, 'a>,
    ) -> Result<Token, Problem> {
        let row = self.compiler.row(member.text);
        let is_a_variable = self.variable(owner.text).is_none()
            && match self.compiler.forms.form(owner.text) {
                Some(Named::Form(form)) => {
                    let variable = self.compiler.forms.variable(form, member.text);
                    variable.is_some()
                }
                _ => false,
            };
        match row {
            Some(_) if is_a_variable => Err(wrong(member, What::NotKnown(NotKnown::TwoMeanings))),
            Some(row) => {
                let on = self.caller(owner)?;
                if row.returns == ValueType::Nothing {
                    return Err(wrong(member, What::GivesNothing));
                }
                let call = self.call(Some(on), row, member, cursor, true)?;
                Ok(Token::Call { call })
            }
            None if is_a_variable => Ok(Token::Var {
                var: self.remote(owner, member)?,
            }),
            // What is wrong is said of the owner first.
            None => {
                self.caller(owner)?;
                let what = match self.variable(owner.text) {
                    Some(_) => What::NoSuchFunction,
                    None => What::NoSuchMember,
                };
                Err(self.nothing(member, what))
            }
        }
    }

    /// The variable that a `Set` writes, up to the word `to`: `[documented]`, language-variables-and-values C5.
    pub fn target(&mut self, cursor: &mut Cursor<'_, 'a>) -> Result<VarRef, Problem> {
        let word = cursor.name("the variable that gets the value")?;
        if cursor.point() {
            let member = cursor.name("a variable behind the point")?;
            return self.remote(&word, &member);
        }
        if let Some(variable) = self.variable(word.text) {
            return Ok(variable.place());
        }
        match self.compiler.forms.form(word.text) {
            Some(Named::Global(form)) => self.global(form, &word),
            Some(Named::Form(_)) => Err(wrong(&word, What::Expected("a variable"))),
            None => Err(self.no_variable(&word)),
        }
    }
}

/// The operator that comes next.
fn operator<'a>(cursor: &Cursor<'_, 'a>) -> Option<(Word<'a>, Op)> {
    let word = cursor.peek()?;
    match word.kind {
        Kind::Sign(Sign::Op(op)) => Some((word, op)),
        _ => None,
    }
}

/// Takes a minus sign and the number that it touches, and returns the number.
pub(crate) fn number_below_zero<'a>(cursor: &mut Cursor<'_, 'a>) -> Option<Word<'a>> {
    let number = cursor.peek_second()?;
    if number.kind != Kind::Number || !number.joined {
        return None;
    }
    cursor.next();
    cursor.next()
}

/// The token of a number. A program holds its text.
fn number(word: &Word<'_>) -> Result<Token, Problem> {
    Ok(Token::Num {
        value: parse(word)?,
        text: word.text.to_owned(),
    })
}

/// The value of a number.
pub(crate) fn parse(word: &Word<'_>) -> Result<f64, Problem> {
    let value = word
        .text
        .parse()
        .ok()
        .filter(|value: &f64| value.is_finite());
    value.ok_or_else(|| wrong(word, What::NumberTooLarge))
}
