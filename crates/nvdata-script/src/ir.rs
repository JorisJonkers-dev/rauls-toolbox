// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! The decoded form of a compiled script: a tree of blocks, statements, expressions and calls.
//!
//! The tree keeps everything the bytes say, in order: flattening it statement by statement gives back the compiled
//! statement sequence. Nothing is dropped. A parameter or token the decoder cannot explain is kept as `Raw` and
//! counted. The byte layouts behind every node are in `specs/script/bytecode.md`.
//!
//! The tree has no node for the extended statements (`let`, loops, labels) of `NVForever`'s own compiler: those never
//! occur in a plugin, and they belong to the compiler port.

/// A 1-based index into the reference list of a script unit, as stored in the bytes after `r`, `Z`, `G` and the
/// reference prefix statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RefIndex(pub u16);

/// The type letter of a variable slot as the bytes spell it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VarLetter {
    /// `s`: a variable declared as an integer.
    Short,
    /// `f`: a variable declared as a float or a reference.
    Float,
}

impl VarLetter {
    /// The letter of a byte, or `None` for any other byte.
    #[must_use]
    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            b's' => Some(Self::Short),
            b'f' => Some(Self::Float),
            _ => None,
        }
    }

    /// The byte of the letter.
    #[must_use]
    pub fn byte(self) -> u8 {
        match self {
            Self::Short => b's',
            Self::Float => b'f',
        }
    }
}

/// Where a variable lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VarSlot {
    /// A local of the script instance (a letter and a 16-bit index); with [`VarRef::on`], a local of the script
    /// attached to that reference or quest.
    Local {
        /// The variable's index, as the unit declares it.
        index: u16,
        /// The letter the bytes spell.
        letter: VarLetter,
    },
    /// A global variable (`G` and a 16-bit index); the reference list entry names the record.
    Global {
        /// The reference list entry.
        global: RefIndex,
    },
}

/// A variable read or written by a statement or an expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VarRef {
    /// `r` and a 16-bit index before the slot: the variable belongs to the script of that reference.
    pub on: Option<RefIndex>,
    /// The variable.
    pub var: VarSlot,
}

/// A function call: a statement (opcode from 0x1000) or an `X` token in an expression.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    /// The reference the call runs on: the reference prefix of a statement, or `r` and an index before `X` in an
    /// expression.
    pub on: Option<RefIndex>,
    /// The function's opcode.
    pub opcode: u16,
    /// `false` when the call has no parameter block at all (a body of length 0); `true` when it has a 16-bit
    /// parameter count, even if that count is 0.
    pub has_params: bool,
    /// The parameters, in order.
    pub args: Vec<Arg>,
}

/// One function or event parameter.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    /// `n` and a 32-bit integer.
    Int(i32),
    /// `z` and a 64-bit float.
    Float(f64),
    /// `r` and a 16-bit index: a reference list entry.
    Ref(RefIndex),
    /// `s`, `f` or `G` and an index, or `r`, an index, a letter and an index.
    Var(VarRef),
    /// A bare 16-bit code (an enumeration).
    Enum(u16),
    /// One ASCII letter: `X`, `Y` or `Z`.
    Axis(char),
    /// A 16-bit length and that many bytes, read as Windows-1252, with no terminator.
    String(String),
    /// The variables of a formatted message: a 16-bit count and that many values.
    FormatVars(Vec<Arg>),
    /// A bare 32-bit integer that follows the format variables of a message.
    Int32(i32),
    /// Bytes the decoder could not explain: everything from that point to the end of the parameter block. Counted in
    /// the report, never dropped.
    Raw(Vec<u8>),
}

/// An operator of an expression, stored as ASCII text in the bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Op {
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
    /// `&&`
    And,
    /// `||`
    Or,
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Mod,
    /// `~`: unary minus.
    Neg,
}

impl Op {
    /// Reads the text of an operator token.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "==" => Self::Eq,
            "!=" => Self::Ne,
            "<" => Self::Lt,
            "<=" => Self::Le,
            ">" => Self::Gt,
            ">=" => Self::Ge,
            "&&" => Self::And,
            "||" => Self::Or,
            "+" => Self::Add,
            "-" => Self::Sub,
            "*" => Self::Mul,
            "/" => Self::Div,
            "%" => Self::Mod,
            "~" => Self::Neg,
            _ => return None,
        })
    }

    /// The text of the operator as the bytes spell it.
    #[must_use]
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Eq => "==",
            Self::Ne => "!=",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::And => "&&",
            Self::Or => "||",
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Mod => "%",
            Self::Neg => "~",
        }
    }

    /// The number of operands the operator takes from the stack.
    #[must_use]
    pub fn arity(self) -> usize {
        if self == Self::Neg { 1 } else { 2 }
    }
}

/// One postfix token.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// A number literal, stored as the ASCII text of the source.
    Num {
        /// The value of the text.
        value: f64,
        /// The text as stored.
        text: String,
    },
    /// A variable.
    Var {
        /// Which one.
        var: VarRef,
    },
    /// `Z` and a 16-bit index: a reference list entry used as a value.
    Ref {
        /// The entry.
        r: RefIndex,
    },
    /// A function call.
    Call {
        /// The call.
        call: Call,
    },
    /// An operator.
    Op {
        /// Which one.
        op: Op,
    },
    /// A token the decoder could not explain; the rest of the expression is kept here.
    Raw {
        /// The bytes from the token's start to the end of the expression.
        bytes: Vec<u8>,
    },
}

/// A postfix token list, evaluated left to right with a stack.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Expr(pub Vec<Token>);

/// One branch of an `If` chain: the condition and the statements under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Arm {
    /// The `If` or `ElseIf` condition.
    pub cond: Expr,
    /// The statements of the branch.
    pub body: Vec<Stmt>,
}

/// A branch marker that has no matching `If`, or an `EndIf` with nothing open. The game's compiler accepts these;
/// they are kept in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marker {
    /// `Else`
    Else,
    /// `ElseIf`
    ElseIf,
    /// `EndIf`
    EndIf,
}

/// One statement.
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    /// `Set <variable> to <expression>`.
    Set {
        /// The variable written.
        target: VarRef,
        /// The value.
        expr: Expr,
    },
    /// `If`, any `ElseIf`, an optional `Else`, `EndIf`: nesting rebuilt from the markers and checked against their
    /// skip counts.
    If {
        /// The branches with a condition.
        arms: Vec<Arm>,
        /// The `Else` branch.
        otherwise: Option<Vec<Stmt>>,
    },
    /// `Return`.
    Return,
    /// A function call as a statement.
    Call {
        /// The call.
        call: Call,
    },
    /// A branch marker with no match, with its stored skip count and, for `ElseIf`, its condition.
    Unmatched {
        /// Which marker.
        marker: Marker,
        /// The skip count stored with it.
        skip: Option<u16>,
        /// The condition of an `ElseIf`.
        cond: Option<Expr>,
    },
    /// A statement whose opcode or body the decoder could not explain.
    Raw {
        /// The opcode as stored.
        opcode: u16,
        /// The body as stored.
        body: Vec<u8>,
    },
}

/// A `Begin <event> [params]` ... `End` block.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    /// The event code.
    pub event: u16,
    /// The event parameters, encoded like function parameters; `None` when the `Begin` statement has no parameter
    /// block.
    pub params: Option<Vec<Arg>>,
    /// The statements of the block.
    pub body: Vec<Stmt>,
}

/// A decoded unit.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Program {
    /// The unit starts with a `ScriptName` statement (a script record's does; a result script's does not).
    pub script_name: bool,
    /// The blocks, in order.
    pub blocks: Vec<Block>,
    /// The statements outside any block: the whole body of a result script (a quest stage, a dialogue line).
    pub top: Vec<Stmt>,
}

impl Program {
    /// Calls `visit` for every statement in compiled order (block bodies included; `Begin` and `End` are not
    /// statements here).
    pub fn walk<'a>(&'a self, visit: &mut impl FnMut(&'a Stmt)) {
        fn rec<'a>(stmts: &'a [Stmt], visit: &mut impl FnMut(&'a Stmt)) {
            for stmt in stmts {
                visit(stmt);
                if let Stmt::If { arms, otherwise } = stmt {
                    for arm in arms {
                        rec(&arm.body, visit);
                    }
                    if let Some(otherwise) = otherwise {
                        rec(otherwise, visit);
                    }
                }
            }
        }
        rec(&self.top, visit);
        for block in &self.blocks {
            rec(&block.body, visit);
        }
    }
}
