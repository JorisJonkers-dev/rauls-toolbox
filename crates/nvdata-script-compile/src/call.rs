// SPDX-License-Identifier: GPL-3.0-only

//! Calls: a function with the parameters that its row states.

use std::hash::Hash;

use nvdata_script::ir::{Arg, Call, Op, RefIndex, VarLetter, VarRef, VarSlot};
use nvdata_script::unit::ScriptKind;
use nvdata_script::{Encoding, Function, Param, Trailer, ValueType};

use crate::blocks::{BlockType, Takes};
use crate::known::Named;
use crate::outline::{Phrase, Statement, VariableKind};
use crate::problem::{NotKnown, Problem, What};
use crate::scope::{Cursor, Scope, wrong};
use crate::value::{number_below_zero, parse};
use crate::words::{Kind, Sign, Word};

const A_FORM: &str = "a form or a `ref` variable";
const A_NUMBER: &str = "a number or a variable that holds one";

impl<'a, F: Copy + Eq + Hash> Scope<'_, 'a, F> {
    /// Reads a line that is a call.
    pub fn statement(&mut self, cursor: &mut Cursor<'_, 'a>) -> Result<Call, Problem> {
        let mut name = cursor.name("a statement")?;
        let mut on = None;
        let mut missing = What::NoSuchStatement;
        if cursor.point() {
            on = Some(self.caller(&name)?);
            name = cursor.name("a function behind the point")?;
            missing = What::NoSuchFunction;
        } else if self.compiler.row(name.text).is_none() && self.variable(name.text).is_some() {
            let what = "a statement (`Set` and `To` give a variable its value)";
            return Err(wrong(&name, What::Expected(what)));
        }
        let Some(row) = self.compiler.row(name.text) else {
            return Err(self.nothing(&name, missing));
        };
        let call = self.call(on, row, &name, cursor, false)?;
        match cursor.peek() {
            None => Ok(call),
            Some(next) if next.joined && next.is_sign(Sign::Point) => {
                // Only the extended language calls on what a call returns: language-expressions-and-calls C18 and
                // xnvse-loops-and-language C18.
                Err(wrong(&next, What::Extended))
            }
            Some(_) => Err(cursor.expected("the end of the line")),
        }
    }

    /// Gives what stands before the point of each statement its entry in the list of forms. A name without a meaning has
    /// its problem when the statement is read.
    pub fn enter_callers(&mut self, statements: &[Statement<'a>]) {
        for statement in statements {
            match statement {
                Statement::Call(phrase) => {
                    let mut cursor = Cursor::new(&phrase.words, phrase.end);
                    let Ok(name) = cursor.name("a statement") else {
                        continue;
                    };
                    let form = self.compiler.forms.form(name.text);
                    let has_a_meaning =
                        self.variable(name.text).is_some() || matches!(form, Some(Named::Form(_)));
                    if cursor.point() && has_a_meaning {
                        let _ = self.caller(&name);
                    }
                }
                Statement::If { arms, otherwise } => {
                    for arm in arms {
                        self.enter_callers(&arm.body);
                    }
                    self.enter_callers(otherwise.as_deref().unwrap_or_default());
                }
                Statement::Set(_) | Statement::Return => {}
            }
        }
    }

    /// Reads the parameters of a call: `[documented]`, language-expressions-and-calls C13.
    ///
    /// `in_a_value` says that an operator can come behind the call.
    pub fn call(
        &mut self,
        on: Option<RefIndex>,
        row: &Function,
        name: &Word<'a>,
        cursor: &mut Cursor<'_, 'a>,
        in_a_value: bool,
    ) -> Result<Call, Problem> {
        // A parameter that may be left out and has another kind matters only when it stands there.
        let mut params = row.params.iter();
        if row.rest.is_some() || params.any(|param| !param.optional && !is_plain(param.ty)) {
            return Err(wrong(name, What::Extended));
        }
        let number = row.opcode.map(u16::try_from).transpose().ok().flatten();
        let number = number.or_else(|| self.compiler.numbers.function(row));
        if number.is_none() {
            let what = What::NotKnown(NotKnown::NumberOfTheFunction);
            self.found.add(wrong(name, what));
        }
        let mut args = Vec::new();
        for param in row.params_of_the_block() {
            let behind_a_comma = cursor.sign(Sign::Comma);
            // Behind a comma nothing but a parameter can stand.
            let or_an_operator = in_a_value && param.optional && !behind_a_comma;
            if begins_a_parameter(cursor, or_an_operator)? {
                if !is_plain(param.ty) {
                    // The calls of the game show that this one can be there, and not what it is.
                    let of_the_game = row.origin == "vanilla";
                    let what = What::NotKnown(NotKnown::KindOfTheParameter);
                    return Err(cursor.problem(if of_the_game { what } else { What::Extended }));
                }
                args.push(self.parameter(param, cursor)?);
            } else if behind_a_comma {
                return Err(cursor.expected("a parameter behind the comma"));
            } else if param.optional {
                break;
            } else {
                return Err(cursor.problem(What::MissingParameter(param.name.clone())));
            }
        }
        self.trailer(&row.trailer, cursor, &mut args)?;
        if let Some(next) = cursor.peek() {
            let is_one_more = matches!(next.kind, Kind::Name | Kind::Number | Kind::Text);
            if is_one_more || next.is_sign(Sign::Comma) {
                let most = row.params_of_the_block().count();
                return Err(wrong(&next, What::TooManyParameters(most)));
            }
        }
        Ok(Call {
            on,
            opcode: number.unwrap_or_default(),
            // `[observed]`: a function that can take a parameter has the block of them, also when a call gives none. No
            // call of the two games breaks this (the observation `script-empty-parameter-list`).
            has_params: !row.params.is_empty(),
            args,
        })
    }

    /// Reads what stands behind the parameters of a message: `[observed]`, the observation `script-message-values`. The
    /// values are variables. A whole number at the end is no value of the message: it stands alone in the bytes, which
    /// have 0 there when the text has none.
    fn trailer(
        &mut self,
        trailer: &[Trailer],
        cursor: &mut Cursor<'_, 'a>,
        args: &mut Vec<Arg>,
    ) -> Result<(), Problem> {
        for part in trailer {
            let part = match part {
                Trailer::FormatVars => {
                    let mut values = Vec::new();
                    while let Some(value) = self.value_of_a_message(cursor)? {
                        values.push(value);
                    }
                    Arg::FormatVars(values)
                }
                Trailer::Int32 => Arg::Int32(number_of_a_message(cursor)?),
            };
            args.push(part);
        }
        Ok(())
    }

    /// Reads the next value of a message, when one stands there.
    fn value_of_a_message(&mut self, cursor: &mut Cursor<'_, 'a>) -> Result<Option<Arg>, Problem> {
        let next = if cursor.peek().is_some_and(|word| word.is_sign(Sign::Comma)) {
            cursor.peek_second()
        } else {
            cursor.peek()
        };
        if next.is_none_or(|word| word.kind != Kind::Name) {
            return Ok(None);
        }
        cursor.sign(Sign::Comma);
        let otherwise = What::NotKnown(NotKnown::ValuesOfAMessage);
        self.number_parameter(true, cursor, &otherwise).map(Some)
    }

    /// Reads one parameter.
    fn parameter(&mut self, param: &Param, cursor: &mut Cursor<'_, 'a>) -> Result<Arg, Problem> {
        let word = cursor.peek();
        let expected = |expected| What::WrongParameter {
            name: param.name.clone(),
            expected,
        };
        match (&param.encoding, param.ty) {
            // `[documented]`: https://geckwiki.com/index.php?title=Inline_Expression writes the word without marks.
            // `[observed]`: with them it means the same (the observation `script-words-as-they-are`).
            (Encoding::Enum(kind), _) => match word {
                Some(word) if matches!(word.kind, Kind::Name | Kind::Text) => {
                    cursor.next();
                    let code = self.compiler.forms.code(kind, word.text);
                    if code.is_none() {
                        let what = What::NoSuchCode(kind.clone());
                        self.found.add(wrong(&word, what));
                    }
                    Ok(Arg::Enum(code.unwrap_or_default()))
                }
                _ => Err(cursor.problem(expected("a word"))),
            },
            (Encoding::Axis, _) => {
                let letter = word.filter(|word| ["X", "Y", "Z"].iter().any(|axis| word.is(axis)));
                let Some(letter) = letter else {
                    return Err(cursor.problem(expected("X, Y or Z")));
                };
                cursor.next();
                let letter = letter.text.to_ascii_uppercase();
                Ok(Arg::Axis(letter.chars().next().unwrap_or('X')))
            }
            // `[documented]`: https://geckwiki.com/index.php?title=IsModLoaded writes a text between marks. `[observed]`:
            // one word is a text without them too (the observation `script-words-as-they-are`).
            (Encoding::String, _) | (Encoding::Value, ValueType::Text) => match word {
                Some(word) if matches!(word.kind, Kind::Name | Kind::Text) => {
                    cursor.next();
                    Ok(Arg::String(word.text.to_owned()))
                }
                _ => Err(cursor.problem(expected("a text"))),
            },
            (Encoding::Value, ValueType::Form) => self.form_parameter(cursor, &expected(A_FORM)),
            (Encoding::Value | Encoding::InTrailer, _) => {
                let is_float = param.ty == ValueType::Float;
                self.number_parameter(is_float, cursor, &expected(A_NUMBER))
            }
        }
    }

    /// Reads a form, a `ref` variable, or a variable of another script that holds one.
    fn form_parameter(
        &mut self,
        cursor: &mut Cursor<'_, 'a>,
        otherwise: &What,
    ) -> Result<Arg, Problem> {
        let word = match cursor.peek() {
            Some(word) if word.kind == Kind::Name => word,
            _ => return Err(cursor.problem(otherwise.clone())),
        };
        cursor.next();
        if cursor.point() {
            let var = self.variable_of_another(&word, cursor)?;
            return match var.var {
                VarSlot::Local {
                    letter: VarLetter::Short,
                    ..
                } => Err(wrong(&word, otherwise.clone())),
                _ => Ok(Arg::Var(var)),
            };
        }
        if let Some(variable) = self.variable(word.text).cloned() {
            if variable.kind != VariableKind::Ref {
                return Err(wrong(&word, otherwise.clone()));
            }
            // `[hypothesis]`: as an entry of the reference list, like the reference of a call.
            return Ok(Arg::Ref(self.local(&variable, &word)?));
        }
        match self.compiler.forms.form(word.text) {
            Some(Named::Form(form) | Named::Global(form)) => Ok(Arg::Ref(self.form(form, &word)?)),
            None => Err(self.no_value(&word, true)),
        }
    }

    /// Reads a number, or a variable that holds one.
    fn number_parameter(
        &mut self,
        is_float: bool,
        cursor: &mut Cursor<'_, 'a>,
        otherwise: &What,
    ) -> Result<Arg, Problem> {
        let sign = cursor.peek().filter(|word| word.is_sign(Sign::Op(Op::Sub)));
        let number = match sign {
            Some(_) => number_below_zero(cursor),
            None => cursor.peek().filter(|word| word.kind == Kind::Number),
        };
        if let Some(number) = number {
            if sign.is_none() {
                cursor.next();
            }
            return self::number(&number, sign.is_some(), is_float);
        }
        let word = match cursor.peek() {
            Some(word) if word.kind == Kind::Name => word,
            _ => return Err(cursor.problem(otherwise.clone())),
        };
        cursor.next();
        if cursor.point() {
            return Ok(Arg::Var(self.variable_of_another(&word, cursor)?));
        }
        if let Some(variable) = self.variable(word.text) {
            return match variable.kind {
                VariableKind::Ref => Err(wrong(&word, otherwise.clone())),
                VariableKind::Int | VariableKind::Float => Ok(Arg::Var(variable.place())),
            };
        }
        match self.compiler.forms.form(word.text) {
            Some(Named::Global(form)) => Ok(Arg::Var(self.global(form, &word)?)),
            Some(Named::Form(_)) => Err(wrong(&word, otherwise.clone())),
            None => Err(self.no_value(&word, false)),
        }
    }

    /// The variable behind a point that was read, as a parameter.
    fn variable_of_another(
        &mut self,
        owner: &Word<'a>,
        cursor: &mut Cursor<'_, 'a>,
    ) -> Result<VarRef, Problem> {
        let member = cursor.name("a variable behind the point")?;
        let is_a_call = self.compiler.row(member.text).is_some();
        // `[documented]`: language-expressions-and-calls C18.
        self.remote(owner, &member).map_err(|problem| {
            if is_a_call && problem.what == What::NoSuchVariable {
                wrong(&member, What::CallAsParameter)
            } else {
                problem
            }
        })
    }

    /// The problem that a parameter has no meaning.
    fn no_value(&mut self, word: &Word<'a>, is_a_form: bool) -> Problem {
        if self.compiler.row(word.text).is_some() {
            // `[documented]`: language-expressions-and-calls C18.
            wrong(word, What::CallAsParameter)
        } else if is_a_form {
            self.no_form(word)
        } else {
            self.no_variable(word)
        }
    }

    /// Reads what stands behind `Begin`: the number of the block type and its parameters.
    pub fn head(
        &mut self,
        phrase: &Phrase<'a>,
        kind: ScriptKind,
    ) -> Result<(u16, Option<Vec<Arg>>), Problem> {
        let mut cursor = Cursor::new(&phrase.words, phrase.end);
        let word = cursor.name("a block type")?;
        // `[documented]`: xnvse-events-3 C1 and xnvse-expressions C25.
        if word.is("Function") || word.text.starts_with('_') {
            return Err(wrong(&word, What::Extended));
        }
        let documented = BlockType::find(word.text);
        let row = documented.and_then(|block| self.compiler.block(block.name));
        let row = row.or_else(|| self.compiler.block(word.text));
        if documented.is_none() && row.is_none() {
            let near = self.compiler.near_block(word.text);
            return Err(wrong(&word, What::NoSuchBlock).near(near));
        }
        if let Some(whose) = documented.and_then(|block| block.refused_by(kind)) {
            self.found.add(wrong(&word, What::NotInThisScript(whose)));
        }
        let own = documented.and_then(|block| self.compiler.numbers.block(block.name));
        let number = row.map(|row| row.code).or(own);
        if number.is_none() {
            let what = What::NotKnown(NotKnown::NumberOfTheBlock);
            self.found.add(wrong(&word, what));
        }
        let takes = match (documented, row) {
            (Some(block), _) => block.takes,
            (None, Some(row)) if row.params => Takes::MaybeAny("value"),
            (None, _) => Takes::Nothing,
        };
        let param = self.block_parameter(&word, takes, &mut cursor)?;
        if cursor.peek().is_some() {
            return Err(cursor.expected("nothing more in this line"));
        }
        // `[observed]`: a block type that can take a parameter has the list of them, also when the script gives none, and
        // no other has one (the observation `script-block-codes`).
        let has_a_list = row.map_or(param.is_some(), |row| row.params);
        let params = has_a_list.then(|| param.into_iter().collect());
        Ok((number.unwrap_or_default(), params))
    }

    /// Reads what stands behind a block type. It is a parameter as a function has them: `[observed]`, bytecode C4.
    fn block_parameter(
        &mut self,
        block: &Word<'a>,
        takes: Takes,
        cursor: &mut Cursor<'_, 'a>,
    ) -> Result<Option<Arg>, Problem> {
        let Some(word) = cursor.peek() else {
            let what = What::NotKnown(NotKnown::BlockWithoutItsParameter);
            return match takes {
                Takes::Form(_) => Err(wrong(block, what)),
                _ => Ok(None),
            };
        };
        let is_a_form = match takes {
            Takes::Nothing => return Err(wrong(&word, What::NoParameter)),
            Takes::NotKnown => {
                let what = What::NotKnown(NotKnown::ParameterOfTheBlock);
                return Err(wrong(&word, what));
            }
            Takes::Form(_) | Takes::MaybeForm(_) => true,
            Takes::MaybeNumber(_) => false,
            Takes::MaybeAny(_) => match self.variable(word.text) {
                Some(variable) => variable.kind == VariableKind::Ref,
                None => word.kind == Kind::Name,
            },
        };
        let (Takes::Form(name)
        | Takes::MaybeForm(name)
        | Takes::MaybeNumber(name)
        | Takes::MaybeAny(name)) = takes
        else {
            return Ok(None);
        };
        let otherwise = What::WrongParameter {
            name: name.to_owned(),
            expected: if is_a_form { A_FORM } else { A_NUMBER },
        };
        let param = if is_a_form {
            self.form_parameter(cursor, &otherwise)
        } else {
            self.number_parameter(false, cursor, &otherwise)
        };
        param.map(Some)
    }
}

/// Whether the next word begins a parameter. `or_an_operator` says that an operator can stand there too.
fn begins_a_parameter(cursor: &Cursor<'_, '_>, or_an_operator: bool) -> Result<bool, Problem> {
    let Some(word) = cursor.peek() else {
        return Ok(false);
    };
    match word.kind {
        Kind::Name | Kind::Number | Kind::Text => Ok(true),
        // Only the extended language takes an expression as a parameter: xnvse-loops-and-language C13.
        Kind::Sign(Sign::Open) => Err(wrong(&word, What::Extended)),
        Kind::Sign(Sign::Op(Op::Sub)) => {
            let below_zero = cursor
                .peek_second()
                .is_some_and(|next| next.kind == Kind::Number && next.joined);
            if or_an_operator && below_zero && !word.joined {
                let what = What::NotKnown(NotKnown::MinusBehindACall);
                return Err(wrong(&word, what));
            }
            Ok(below_zero && !or_an_operator)
        }
        _ => Ok(false),
    }
}

/// Reads the whole number that can stand at the end of a message.
fn number_of_a_message(cursor: &mut Cursor<'_, '_>) -> Result<i32, Problem> {
    let behind_a_comma = cursor.sign(Sign::Comma);
    match cursor.peek().filter(|word| word.kind == Kind::Number) {
        Some(number) => {
            cursor.next();
            let value = number.text.parse();
            value.map_err(|_| wrong(&number, What::Expected("a whole number")))
        }
        None if behind_a_comma => {
            Err(cursor.expected("a variable or a whole number behind the comma"))
        }
        None => Ok(0),
    }
}

/// Whether the plain language can write a parameter of this kind. The others came with the script extender.
fn is_plain(kind: ValueType) -> bool {
    matches!(
        kind,
        ValueType::Int | ValueType::Float | ValueType::Text | ValueType::Form | ValueType::ModIndex
    )
}

/// A number as a parameter. The parameter says which of the two forms the bytes have and not the number: `[observed]`, no
/// parameter of the two games has both (the observation `game-function-numbers`). A number with a fraction keeps it
/// where a whole number is wanted, and whoever runs the program rounds it (language-variables-and-values C6).
fn number(word: &Word<'_>, below_zero: bool, is_float: bool) -> Result<Arg, Problem> {
    let sign = if below_zero { "-" } else { "" };
    if is_float || word.text.contains('.') {
        let value = parse(word)?;
        return Ok(Arg::Float(if below_zero { -value } else { value }));
    }
    let value = format!("{sign}{}", word.text).parse();
    value
        .map(Arg::Int)
        .map_err(|_| wrong(word, What::NumberTooLarge))
}
