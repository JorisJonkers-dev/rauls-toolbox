// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! A decoded program to canonical text: one line per compiled statement, in compiled order, in a normalised form.
//!
//! The form in short: lower-case words; functions by their name in the table; references as ids in upper-case
//! hexadecimal with `0x` and at least eight digits; local variables by their declared name; another script's
//! variable as `<id>.<name>`; numbers normalised; expressions in postfix order, with calls inside them as
//! `name(args)`; comments and blank lines gone. The text is meant for comparing and for tests, not for a person to
//! edit; the spellings of enumerated codes are game text and are not in the table, so a code prints as `#<code>`.

use std::fmt;

use crate::ir::{
    Arg, Call, Expr, Marker, Program, RefIndex, Stmt, Token, VarLetter, VarRef, VarSlot,
};
use crate::table::FunctionTable;
use crate::unit::{RefSlot, ScriptUnit};

/// Name lookups that need the rest of the load order.
pub trait Names<F> {
    /// The name of variable `index` of the script attached to `form`, as `unit` sees it. `None` when it cannot be
    /// resolved.
    fn remote_var(&self, unit: &ScriptUnit<F>, form: F, index: u16) -> Option<String>;
}

/// No lookups: another script's variables print as `<id>.<letter><index>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoNames;

impl<F> Names<F> for NoNames {
    fn remote_var(&self, _unit: &ScriptUnit<F>, _form: F, _index: u16) -> Option<String> {
        None
    }
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/decompile.rs: number
/// A number as the canonical form prints it: an integral value without a fraction, anything else as the shortest
/// decimal that reads back to the same float, never with an exponent.
#[must_use]
pub fn number(value: f64) -> String {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 1e15 {
        // The value is integral and below 1e15, so it fits an i64 exactly.
        #[allow(clippy::cast_possible_truncation)]
        let whole = value as i64;
        format!("{whole}")
    } else {
        format!("{value}")
    }
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/decompile.rs: word
/// A word (a string parameter): lower-case, and quoted when it is not made only of ASCII letters, digits and
/// underscores.
#[must_use]
pub fn word(text: &str) -> String {
    let lower = text.to_lowercase();
    if !lower.is_empty()
        && lower
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        lower
    } else {
        format!("\"{lower}\"")
    }
}

fn hex(bytes: &[u8]) -> String {
    use fmt::Write;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// The canonical text of one unit's program.
pub struct Decompiler<'a, F> {
    /// The unit: its variables and reference list name what the bytes index.
    pub unit: &'a ScriptUnit<F>,
    /// The function table.
    pub table: &'a FunctionTable,
    /// Name lookups across scripts.
    pub names: &'a dyn Names<F>,
}

impl<F: Copy + fmt::UpperHex> Decompiler<'_, F> {
    fn local_name(&self, index: u32, letter: Option<VarLetter>) -> String {
        match self.unit.var(index) {
            Some(var) if !var.name.is_empty() => var.name.to_lowercase(),
            _ => {
                let letter = letter.map_or('v', |l| char::from(l.byte()));
                format!("{letter}{index}")
            }
        }
    }

    fn form(form: F) -> String {
        format!("0x{form:08X}")
    }

    /// A reference list entry.
    fn slot(&self, index: RefIndex) -> String {
        match self.unit.slot(index) {
            Some(RefSlot::Form(form)) => Self::form(form),
            Some(RefSlot::Local(local)) => self.local_name(local, None),
            Some(RefSlot::Unmapped(bits)) => format!("?0x{bits:08X}"),
            None => format!("#r{}", index.0),
        }
    }

    fn var(&self, var: VarRef) -> String {
        match (var.on, var.var) {
            (None, VarSlot::Local { index, letter }) => {
                self.local_name(u32::from(index), Some(letter))
            }
            (_, VarSlot::Global { global }) => self.slot(global),
            (Some(on), VarSlot::Local { index, letter }) => {
                let name = match self.unit.slot(on) {
                    Some(RefSlot::Form(form)) => self
                        .names
                        .remote_var(self.unit, form, index)
                        .map(|name| name.to_lowercase()),
                    _ => None,
                };
                let name = name.unwrap_or_else(|| format!("{}{index}", char::from(letter.byte())));
                format!("{}.{name}", self.slot(on))
            }
        }
    }

    fn arg(&self, arg: &Arg, out: &mut Vec<String>) {
        match arg {
            Arg::Int(value) => out.push(value.to_string()),
            Arg::Float(value) => out.push(number(*value)),
            Arg::Ref(index) => out.push(self.slot(*index)),
            Arg::Var(var) => out.push(self.var(*var)),
            Arg::Enum(code) => out.push(format!("#{code}")),
            Arg::Axis(c) => out.push(c.to_ascii_lowercase().to_string()),
            Arg::String(text) => out.push(word(text)),
            Arg::FormatVars(vars) => {
                for var in vars {
                    self.arg(var, out);
                }
            }
            // The message duration: written only when the source gives one (0 is what the compiler stores otherwise).
            Arg::Int32(value) => {
                if *value != 0 {
                    out.push(value.to_string());
                }
            }
            Arg::Raw(bytes) => out.push(format!("?{}", hex(bytes))),
        }
    }

    fn args(&self, args: &[Arg]) -> Vec<String> {
        let mut out = Vec::new();
        for arg in args {
            self.arg(arg, &mut out);
        }
        out
    }

    fn func_name(&self, opcode: u16) -> String {
        match self.table.get(opcode) {
            Some(function) => function.name.to_lowercase(),
            None => format!("#0x{opcode:04x}"),
        }
    }

    fn call_head(&self, call: &Call) -> String {
        match call.on {
            Some(on) => format!("{}.{}", self.slot(on), self.func_name(call.opcode)),
            None => self.func_name(call.opcode),
        }
    }

    /// A call statement: `[ref.]name arg arg`.
    #[must_use]
    pub fn call_stmt(&self, call: &Call) -> String {
        let mut line = self.call_head(call);
        for arg in self.args(&call.args) {
            line.push(' ');
            line.push_str(&arg);
        }
        line
    }

    /// A call inside an expression: `[ref.]name(arg arg)`.
    fn call_expr(&self, call: &Call) -> String {
        format!(
            "{}({})",
            self.call_head(call),
            self.args(&call.args).join(" ")
        )
    }

    /// An expression, token by token in postfix order.
    #[must_use]
    pub fn expr(&self, expr: &Expr) -> String {
        expr.0
            .iter()
            .map(|token| match token {
                Token::Num { value, .. } => number(*value),
                Token::Var { var } => self.var(*var),
                Token::Ref { r } => self.slot(*r),
                Token::Call { call } => self.call_expr(call),
                Token::Op { op } => op.symbol().to_owned(),
                Token::Raw { bytes } => format!("?{}", hex(bytes)),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn with_expr(head: &str, expr: &str) -> String {
        if expr.is_empty() {
            head.to_owned()
        } else {
            format!("{head} {expr}")
        }
    }

    fn stmts(&self, stmts: &[Stmt], out: &mut Vec<String>) {
        for stmt in stmts {
            match stmt {
                Stmt::Set { target, expr } => {
                    out.push(format!("set {} to {}", self.var(*target), self.expr(expr)));
                }
                Stmt::If { arms, otherwise } => {
                    for (i, arm) in arms.iter().enumerate() {
                        let head = if i == 0 { "if" } else { "elseif" };
                        out.push(Self::with_expr(head, &self.expr(&arm.cond)));
                        self.stmts(&arm.body, out);
                    }
                    if let Some(otherwise) = otherwise {
                        out.push("else".into());
                        self.stmts(otherwise, out);
                    }
                    out.push("endif".into());
                }
                Stmt::Return => out.push("return".into()),
                Stmt::Call { call } => out.push(self.call_stmt(call)),
                Stmt::Unmatched { marker, cond, .. } => out.push(match marker {
                    Marker::Else => "else".into(),
                    Marker::EndIf => "endif".into(),
                    Marker::ElseIf => Self::with_expr(
                        "elseif",
                        &cond.as_ref().map_or_else(String::new, |c| self.expr(c)),
                    ),
                }),
                Stmt::Raw { opcode, body } => {
                    out.push(
                        format!("?0x{opcode:04x} {}", hex(body))
                            .trim_end()
                            .to_owned(),
                    );
                }
            }
        }
    }

    // Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/decompile.rs: lines
    /// The canonical lines of a program.
    #[must_use]
    pub fn lines(&self, program: &Program) -> Vec<String> {
        let mut out = Vec::new();
        if program.script_name {
            out.push("scriptname".into());
        }
        self.stmts(&program.top, &mut out);
        for block in &program.blocks {
            let mut head = match self.table.block_name(block.event) {
                Some(name) => format!("begin {}", name.to_lowercase()),
                None => format!("begin #{}", block.event),
            };
            for arg in self.args(block.params.as_deref().unwrap_or(&[])) {
                head.push(' ');
                head.push_str(&arg);
            }
            out.push(head);
            self.stmts(&block.body, &mut out);
            out.push("end".into());
        }
        out
    }
}

/// The canonical lines of `program`, decoded from `unit`.
#[must_use]
pub fn decompile<F: Copy + fmt::UpperHex>(
    unit: &ScriptUnit<F>,
    program: &Program,
    table: &FunctionTable,
    names: &dyn Names<F>,
) -> Vec<String> {
    Decompiler { unit, table, names }.lines(program)
}

#[cfg(test)]
mod tests;
