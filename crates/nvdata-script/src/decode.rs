// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! Compiled script bytes to a [`Program`].
//!
//! Everything the bytes contain ends up in the tree; what the decoder cannot explain is kept as `Raw` and counted in
//! the [`Report`]. The decoder never panics and bounds its work on hostile input by the [`Limits`]: the length of the
//! script, the depth of nested `If` blocks and the number of parameters of one call. The byte layouts are in
//! `specs/script/bytecode.md`.

use std::collections::HashSet;
use std::fmt;

use nvdata_text::decode_windows_1252;

use crate::ir::{
    Arg, Arm, Block, Call, Expr, Marker, Op, Program, RefIndex, Stmt, Token, VarLetter, VarRef,
    VarSlot,
};
use crate::row::{Encoding, Trailer};
use crate::table::FunctionTable;

/// The statement opcodes below 0x1000.
pub mod op {
    /// `Begin`: opens a block.
    pub const BEGIN: u16 = 0x10;
    /// `End`: closes a block.
    pub const END: u16 = 0x11;
    /// `Set`.
    pub const SET: u16 = 0x15;
    /// `If`.
    pub const IF: u16 = 0x16;
    /// `Else`.
    pub const ELSE: u16 = 0x17;
    /// `ElseIf`.
    pub const ELSEIF: u16 = 0x18;
    /// `EndIf`.
    pub const ENDIF: u16 = 0x19;
    /// The reference prefix: the statement that follows runs on the reference its 16-bit operand names.
    pub const REF_PREFIX: u16 = 0x1C;
    /// `ScriptName`.
    pub const SCRIPT_NAME: u16 = 0x1D;
    /// `Return`.
    pub const RETURN: u16 = 0x1E;
    /// Opcodes from here on are function calls.
    pub const FIRST_FUNCTION: u16 = 0x1000;
    /// The opcode the decoder gives the truncated tail of a script.
    pub const TRUNCATED: u16 = 0xFFFF;
}

/// How deep blocks may nest: `If` inside `If`. A block opened inside this many open ones is not rebuilt: it stays one
/// undecoded statement and what it holds is left out, so that no walk over the tree (a VM, a check, the decompiler,
/// dropping it) can run out of stack on a hostile script. The value is `NVForever`'s.
pub const MAX_NESTING: usize = 128;

/// The longest script, in bytes, the decoder takes. The statement length of a script is 16 bits, so a real script
/// stays far below it; the limit stops a hostile caller's input from costing memory in proportion to its size.
pub const MAX_SCRIPT_BYTES: usize = 16 << 20;

/// The most parameters one call may declare. The parameter reader backtracks over ambiguous spots with a memory of
/// the states it has failed in, so its cost grows with the square of this number; the limit keeps one statement cheap.
pub const MAX_PARAMS: usize = 256;

/// The limits on one decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The longest script in bytes.
    pub max_bytes: usize,
    /// The deepest nesting of blocks.
    pub max_nesting: usize,
    /// The most parameters of one call.
    pub max_params: usize,
}

impl Limits {
    /// The limits of [`decode`].
    pub const DEFAULT: Self = Self {
        max_bytes: MAX_SCRIPT_BYTES,
        max_nesting: MAX_NESTING,
        max_params: MAX_PARAMS,
    };
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// A script that cannot be decoded at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The script is longer than the limit.
    TooLong {
        /// The script's length in bytes.
        len: usize,
        /// The limit.
        limit: usize,
    },
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong { len, limit } => {
                write!(f, "a script of {len} bytes, the limit is {limit}")
            }
        }
    }
}

impl std::error::Error for DecodeError {}

/// What the decoder met that it could not explain or that is not as a compiler writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IssueKind {
    /// A parameter block too short for its count, or with bytes no reading explains. `value` is the count.
    RawParams,
    /// A call declares more parameters than the limit. `value` is the count.
    TooManyParams,
    /// A call whose opcode the table does not hold. `value` is the opcode.
    UnknownOpcode,
    /// An expression token that no reading explains.
    RawToken,
    /// A statement the decoder cannot explain. `value` is the opcode.
    RawStatement,
    /// A branch marker whose stored skip count is not the distance to the next marker. `value` is the stored count.
    SkipMismatch,
    /// `ElseIf` or `Else` after the `Else` of the same chain.
    ChainAfterElse,
    /// An `ElseIf` with no `If` open.
    UnmatchedElseIf,
    /// An `Else` with no `If` open.
    UnmatchedElse,
    /// An `EndIf` with no `If` open.
    UnmatchedEndIf,
    /// A `ScriptName` statement that is not the first statement, or the second one.
    MisplacedScriptName,
    /// A `Begin` while another block is open.
    BeginInsideBlock,
    /// An `If` still open at a `Begin`.
    IfOpenAtBegin,
    /// Statements before the first block that are not a result script's. `value` is their count.
    StatementsOutsideBlocks,
    /// An `End` with no `Begin`.
    EndWithoutBegin,
    /// An `If` still open at an `End`.
    IfOpenAtEnd,
    /// A `Begin` whose stored length is not the bytes up to its `End`. `value` is the stored length.
    BlockLengthMismatch,
    /// A block with no `End`.
    UnterminatedBlock,
    /// An `If` with no `EndIf` at the end of the script.
    UnterminatedIf,
    /// Blocks nested deeper than the limit were left out. `value` is the limit.
    NestedTooDeep,
}

impl IssueKind {
    /// Every kind, in the order of the enumeration.
    pub const ALL: [Self; 20] = [
        Self::RawParams,
        Self::TooManyParams,
        Self::UnknownOpcode,
        Self::RawToken,
        Self::RawStatement,
        Self::SkipMismatch,
        Self::ChainAfterElse,
        Self::UnmatchedElseIf,
        Self::UnmatchedElse,
        Self::UnmatchedEndIf,
        Self::MisplacedScriptName,
        Self::BeginInsideBlock,
        Self::IfOpenAtBegin,
        Self::StatementsOutsideBlocks,
        Self::EndWithoutBegin,
        Self::IfOpenAtEnd,
        Self::BlockLengthMismatch,
        Self::UnterminatedBlock,
        Self::UnterminatedIf,
        Self::NestedTooDeep,
    ];

    /// The kind's name, for reports.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::RawParams => "raw_params",
            Self::TooManyParams => "too_many_params",
            Self::UnknownOpcode => "unknown_opcode",
            Self::RawToken => "raw_token",
            Self::RawStatement => "raw_statement",
            Self::SkipMismatch => "skip_mismatch",
            Self::ChainAfterElse => "chain_after_else",
            Self::UnmatchedElseIf => "unmatched_elseif",
            Self::UnmatchedElse => "unmatched_else",
            Self::UnmatchedEndIf => "unmatched_endif",
            Self::MisplacedScriptName => "misplaced_scriptname",
            Self::BeginInsideBlock => "begin_inside_block",
            Self::IfOpenAtBegin => "if_open_at_begin",
            Self::StatementsOutsideBlocks => "statements_outside_blocks",
            Self::EndWithoutBegin => "end_without_begin",
            Self::IfOpenAtEnd => "if_open_at_end",
            Self::BlockLengthMismatch => "block_length_mismatch",
            Self::UnterminatedBlock => "unterminated_block",
            Self::UnterminatedIf => "unterminated_if",
            Self::NestedTooDeep => "nested_too_deep",
        }
    }
}

/// One thing the decoder noted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Issue {
    /// What kind.
    pub kind: IssueKind,
    /// The statement's index (from 0; a call with a reference prefix counts as one statement).
    pub statement: usize,
    /// A number that goes with the kind, as the kind says; 0 when it has none.
    pub value: u32,
}

/// What a decode found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// The statements, as the compiler counts them for skip counts.
    pub statements: usize,
    /// The function calls, as statements and inside expressions.
    pub calls: usize,
    /// The [`Arg::Raw`] parameters.
    pub raw_args: usize,
    /// The [`Token::Raw`] expression tokens.
    pub raw_tokens: usize,
    /// The [`Stmt::Raw`] statements.
    pub raw_statements: usize,
    /// Everything noted, in statement order.
    pub issues: Vec<Issue>,
}

impl Report {
    /// The undecoded pieces of any kind.
    #[must_use]
    pub fn raw_total(&self) -> usize {
        self.raw_args + self.raw_tokens + self.raw_statements
    }

    /// How many issues of a kind.
    #[must_use]
    pub fn count(&self, kind: IssueKind) -> usize {
        self.issues
            .iter()
            .filter(|issue| issue.kind == kind)
            .count()
    }
}

/// A program and what the decode found.
#[derive(Debug, Clone, PartialEq)]
pub struct Decoded {
    /// The tree.
    pub program: Program,
    /// The report.
    pub report: Report,
}

/// A little-endian reader over a byte slice that never panics.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    fn left(&self) -> usize {
        self.bytes.len() - self.at
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn peek_at(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.at.checked_add(ahead)?).copied()
    }

    fn u8(&mut self) -> Option<u8> {
        let value = self.peek()?;
        self.at += 1;
        Some(value)
    }

    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(len)?;
        let slice = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(slice)
    }

    fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Option<u32> {
        self.take(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn i32(&mut self) -> Option<i32> {
        self.u32().map(|v| i32::from_le_bytes(v.to_le_bytes()))
    }

    fn f64(&mut self) -> Option<f64> {
        let bytes: [u8; 8] = self.take(8)?.try_into().ok()?;
        Some(f64::from_le_bytes(bytes))
    }

    fn rest(&mut self) -> &'a [u8] {
        let rest = &self.bytes[self.at..];
        self.at = self.bytes.len();
        rest
    }
}

/// One statement of the flat stream.
struct Flat<'a> {
    /// The byte offset just past the statement.
    end: usize,
    opcode: u16,
    on: Option<RefIndex>,
    body: &'a [u8],
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/decode.rs: split
/// Splits the bytes into statements: a 16-bit opcode, a 16-bit length, the body; the reference prefix and its
/// operand go with the statement that follows. A truncated tail becomes one statement with the opcode
/// [`op::TRUNCATED`] that holds the remaining bytes.
fn split(bytes: &[u8]) -> Vec<Flat<'_>> {
    let mut out = Vec::new();
    let mut reader = Reader::new(bytes);
    while reader.left() > 0 {
        let start = reader.at;
        let header = |r: &mut Reader<'_>| -> Option<(u16, u16)> { Some((r.u16()?, r.u16()?)) };
        let mut on = None;
        let Some((mut opcode, mut len)) = header(&mut reader) else {
            reader.at = start;
            out.push(truncated(&mut reader, bytes.len()));
            break;
        };
        if opcode == op::REF_PREFIX {
            on = Some(RefIndex(len));
            if let Some((next, next_len)) = header(&mut reader) {
                opcode = next;
                len = next_len;
            } else {
                reader.at = start;
                out.push(truncated(&mut reader, bytes.len()));
                break;
            }
        }
        if let Some(body) = reader.take(usize::from(len)) {
            out.push(Flat {
                end: reader.at,
                opcode,
                on,
                body,
            });
        } else {
            reader.at = start;
            out.push(truncated(&mut reader, bytes.len()));
            break;
        }
    }
    out
}

fn truncated<'a>(reader: &mut Reader<'a>, end: usize) -> Flat<'a> {
    Flat {
        end,
        opcode: op::TRUNCATED,
        on: None,
        body: reader.rest(),
    }
}

/// A statement decoded on its own, before nesting is rebuilt.
enum Piece {
    Begin {
        event: u16,
        len: u32,
        params: Option<Vec<Arg>>,
    },
    End,
    ScriptName,
    If {
        skip: u16,
        cond: Expr,
    },
    ElseIf {
        skip: u16,
        cond: Expr,
    },
    Else {
        skip: u16,
    },
    EndIf,
    Stmt(Stmt),
}

struct Ctx<'t> {
    table: &'t FunctionTable,
    limits: Limits,
    report: Report,
    stmt: usize,
}

impl Ctx<'_> {
    fn issue(&mut self, kind: IssueKind, value: u32) {
        let statement = self.stmt;
        self.report.issues.push(Issue {
            kind,
            statement,
            value,
        });
    }
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/decode.rs: tagged_value
/// A tagged value. With `allow_refvar`, `r`, an index and `s` or `f` is read as one remote variable; otherwise `r`
/// and an index alone is a reference.
fn tagged_value(r: &mut Reader<'_>, allow_refvar: bool) -> Option<Arg> {
    let save = r.at;
    let value = (|| {
        let tag = r.u8()?;
        Some(match tag {
            b'n' => Arg::Int(r.i32()?),
            b'z' => Arg::Float(r.f64()?),
            b's' | b'f' => Arg::Var(VarRef {
                on: None,
                var: VarSlot::Local {
                    index: r.u16()?,
                    letter: VarLetter::from_byte(tag)?,
                },
            }),
            b'G' => Arg::Var(VarRef {
                on: None,
                var: VarSlot::Global {
                    global: RefIndex(r.u16()?),
                },
            }),
            b'r' => {
                let index = RefIndex(r.u16()?);
                if allow_refvar {
                    let letter = VarLetter::from_byte(r.u8()?)?;
                    Arg::Var(VarRef {
                        on: Some(index),
                        var: VarSlot::Local {
                            index: r.u16()?,
                            letter,
                        },
                    })
                } else {
                    Arg::Ref(index)
                }
            }
            _ => return None,
        })
    })();
    if value.is_none() {
        r.at = save;
    }
    value
}

fn one_param(r: &mut Reader<'_>, encoding: &Encoding, refvar: bool) -> Option<Arg> {
    let save = r.at;
    let value = match encoding {
        Encoding::Value => tagged_value(r, refvar),
        Encoding::Enum(_) => r.u16().map(Arg::Enum),
        Encoding::Axis => match r.u8() {
            Some(c @ (b'X' | b'Y' | b'Z')) => Some(Arg::Axis(char::from(c))),
            _ => None,
        },
        Encoding::String => r
            .u16()
            .and_then(|len| r.take(usize::from(len)))
            .map(|bytes| Arg::String(decode_windows_1252(bytes))),
        Encoding::InTrailer => None,
    };
    if value.is_none() {
        r.at = save;
    }
    value
}

fn trailer_items(r: &mut Reader<'_>, trailer: &[Trailer], out: &mut Vec<Arg>) -> bool {
    for item in trailer {
        match item {
            Trailer::Int32 => match r.i32() {
                Some(value) => out.push(Arg::Int32(value)),
                None => return false,
            },
            Trailer::FormatVars => {
                let Some(count) = r.u16() else { return false };
                // No capacity from the count: a hostile count must not cost memory the bytes do not back.
                let mut vars = Vec::new();
                for _ in 0..count {
                    let value = tagged_value(r, true).or_else(|| tagged_value(r, false));
                    match value {
                        Some(value) => vars.push(value),
                        None => return false,
                    }
                }
                out.push(Arg::FormatVars(vars));
            }
        }
    }
    true
}

/// What `params_from` needs besides the reader: the table, the opcode, the count and the failed states.
struct Search<'t> {
    table: &'t FunctionTable,
    opcode: Option<u16>,
    count: usize,
    failed: HashSet<(usize, usize)>,
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/decode.rs: params_from
/// Reads parameters `k..count` from `r`, then the trailer; true when every byte is used.
///
/// `r`, an index and `s` or `f` in a value position is either one remote variable or a reference followed by a local
/// variable. Both readings are tried (remote variable first) and the one that uses the bytes exactly, with the stored
/// parameter count, wins. Whether parameters `k..count` can use exactly the bytes from `r.at` to the end depends only
/// on `(r.at, k)`, so `failed` remembers the states that cannot: without it a block with many ambiguous spots that
/// never comes out exact would try every combination, and with it the work is bounded by the block length times the
/// count. The recursion is as deep as the count, which [`Limits::max_params`] bounds.
fn params_from(r: &mut Reader<'_>, search: &mut Search<'_>, k: usize, out: &mut Vec<Arg>) -> bool {
    if search.failed.contains(&(r.at, k)) {
        return false;
    }
    if k == search.count {
        let save = (r.at, out.len());
        let trailer = search.opcode.map_or(&[][..], |o| search.table.trailer(o));
        if trailer_items(r, trailer, out) && r.left() == 0 {
            return true;
        }
        r.at = save.0;
        out.truncate(save.1);
        return false;
    }
    let encoding = search
        .opcode
        .map_or(Encoding::Value, |o| search.table.param_encoding(o, k));
    let ambiguous = encoding == Encoding::Value
        && r.peek() == Some(b'r')
        && matches!(r.peek_at(3), Some(b's' | b'f'));
    let tries: &[bool] = if ambiguous { &[true, false] } else { &[false] };
    let at = r.at;
    for &refvar in tries {
        let save = (r.at, out.len());
        if let Some(arg) = one_param(r, &encoding, refvar) {
            out.push(arg);
            if params_from(r, search, k + 1, out) {
                return true;
            }
        }
        r.at = save.0;
        out.truncate(save.1);
    }
    search.failed.insert((at, k));
    false
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/decode.rs: params
/// A parameter block: empty (no parameters at all), or a 16-bit count, the parameters and the trailer. `opcode` is
/// `None` for the event parameters of a `Begin` (every one a tagged value).
fn params(c: &mut Ctx<'_>, blob: &[u8], opcode: Option<u16>) -> Option<Vec<Arg>> {
    if blob.is_empty() {
        return None;
    }
    let mut r = Reader::new(blob);
    let Some(count) = r.u16() else {
        c.report.raw_args += 1;
        c.issue(IssueKind::RawParams, 0);
        return Some(vec![Arg::Raw(blob.to_vec())]);
    };
    let count = usize::from(count);
    if count > c.limits.max_params {
        c.report.raw_args += 1;
        c.issue(
            IssueKind::TooManyParams,
            u32::try_from(count).unwrap_or(u32::MAX),
        );
        return Some(vec![Arg::Raw(blob.to_vec())]);
    }
    let mut out = Vec::new();
    let mut search = Search {
        table: c.table,
        opcode,
        count,
        failed: HashSet::new(),
    };
    if params_from(&mut r, &mut search, 0, &mut out) {
        return Some(out);
    }
    // No reading uses the bytes exactly: keep what reads greedily, then the rest raw.
    let mut r = Reader::new(blob);
    r.at = 2;
    let mut out = Vec::new();
    for k in 0..count {
        let encoding = opcode.map_or(Encoding::Value, |o| c.table.param_encoding(o, k));
        match one_param(&mut r, &encoding, false) {
            Some(arg) => out.push(arg),
            None => break,
        }
    }
    let rest = r.rest();
    c.issue(
        IssueKind::RawParams,
        u32::try_from(count).unwrap_or(u32::MAX),
    );
    c.report.raw_args += 1;
    out.push(Arg::Raw(rest.to_vec()));
    Some(out)
}

fn call(c: &mut Ctx<'_>, on: Option<RefIndex>, opcode: u16, blob: &[u8]) -> Call {
    c.report.calls += 1;
    if c.table.get(opcode).is_none() {
        c.issue(IssueKind::UnknownOpcode, u32::from(opcode));
    }
    let args = params(c, blob, Some(opcode));
    Call {
        on,
        opcode,
        has_params: args.is_some(),
        args: args.unwrap_or_default(),
    }
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/decode.rs: expr
/// A postfix expression: each token is preceded by a space (0x20).
fn expr(c: &mut Ctx<'_>, bytes: &[u8]) -> Expr {
    let mut out = Vec::new();
    let mut r = Reader::new(bytes);
    while r.left() > 0 {
        let start = r.at;
        let token = (|| -> Option<Token> {
            if r.u8()? != b' ' {
                return None;
            }
            let mut on = None;
            if r.peek()? == b'r' {
                r.u8();
                on = Some(RefIndex(r.u16()?));
            }
            let tag = r.peek()?;
            Some(match tag {
                b's' | b'f' => {
                    r.u8();
                    let index = r.u16()?;
                    Token::Var {
                        var: VarRef {
                            on,
                            var: VarSlot::Local {
                                index,
                                letter: VarLetter::from_byte(tag)?,
                            },
                        },
                    }
                }
                b'G' if on.is_none() => {
                    r.u8();
                    Token::Var {
                        var: VarRef {
                            on: None,
                            var: VarSlot::Global {
                                global: RefIndex(r.u16()?),
                            },
                        },
                    }
                }
                b'Z' if on.is_none() => {
                    r.u8();
                    Token::Ref {
                        r: RefIndex(r.u16()?),
                    }
                }
                b'X' => {
                    r.u8();
                    let opcode = r.u16()?;
                    let len = r.u16()?;
                    let blob = r.take(usize::from(len))?;
                    Token::Call {
                        call: call(c, on, opcode, blob),
                    }
                }
                _ if on.is_none() => {
                    let from = r.at;
                    while r.peek().is_some_and(|b| b != b' ') {
                        r.at += 1;
                    }
                    let text = std::str::from_utf8(&r.bytes[from..r.at]).ok()?;
                    if let Some(op) = Op::parse(text) {
                        Token::Op { op }
                    } else if is_number(text) {
                        Token::Num {
                            value: text.parse().ok()?,
                            text: text.to_owned(),
                        }
                    } else {
                        return None;
                    }
                }
                _ => return None,
            })
        })();
        if let Some(token) = token {
            out.push(token);
        } else {
            r.at = start;
            let rest = r.rest();
            c.report.raw_tokens += 1;
            c.issue(IssueKind::RawToken, 0);
            out.push(Token::Raw {
                bytes: rest.to_vec(),
            });
        }
    }
    Expr(out)
}

/// An ASCII number literal as the compiler stores it: digits with at most one `.`.
fn is_number(text: &str) -> bool {
    let mut dot = false;
    let mut digit = false;
    for ch in text.chars() {
        match ch {
            '0'..='9' => digit = true,
            '.' if !dot => dot = true,
            _ => return false,
        }
    }
    digit
}

/// The target of a `Set`: `s` or `f` and an index, `G` and an index, or `r`, an index, a letter and an index.
fn set_target(r: &mut Reader<'_>) -> Option<VarRef> {
    let mut on = None;
    if r.peek()? == b'r' {
        r.u8();
        on = Some(RefIndex(r.u16()?));
    }
    let tag = r.u8()?;
    Some(match tag {
        b's' | b'f' => VarRef {
            on,
            var: VarSlot::Local {
                index: r.u16()?,
                letter: VarLetter::from_byte(tag)?,
            },
        },
        b'G' if on.is_none() => VarRef {
            on: None,
            var: VarSlot::Global {
                global: RefIndex(r.u16()?),
            },
        },
        _ => return None,
    })
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/decode.rs: piece
fn piece(c: &mut Ctx<'_>, flat: &Flat<'_>) -> Piece {
    let opcode = flat.opcode;
    let raw = |c: &mut Ctx<'_>| {
        c.report.raw_statements += 1;
        c.issue(IssueKind::RawStatement, u32::from(opcode));
        Piece::Stmt(Stmt::Raw {
            opcode,
            body: flat.body.to_vec(),
        })
    };
    if opcode >= op::FIRST_FUNCTION && opcode != op::TRUNCATED {
        return Piece::Stmt(Stmt::Call {
            call: call(c, flat.on, opcode, flat.body),
        });
    }
    // A prefix before anything that is not a call, or a `Set`, has no meaning: the statement stays undecoded.
    if flat.on.is_some() && opcode != op::SET {
        return raw(c);
    }
    let mut r = Reader::new(flat.body);
    let empty = flat.body.is_empty();
    match opcode {
        op::BEGIN => {
            let (Some(event), Some(len)) = (r.u16(), r.u32()) else {
                return raw(c);
            };
            let rest = r.rest();
            let params = params(c, rest, None);
            Piece::Begin { event, len, params }
        }
        op::END if empty => Piece::End,
        op::SCRIPT_NAME if empty => Piece::ScriptName,
        op::RETURN if empty => Piece::Stmt(Stmt::Return),
        op::ENDIF if empty => Piece::EndIf,
        op::ELSE if flat.body.len() == 2 => Piece::Else {
            skip: r.u16().unwrap_or_default(),
        },
        op::IF | op::ELSEIF => {
            let (Some(skip), Some(len)) = (r.u16(), r.u16()) else {
                return raw(c);
            };
            if r.left() != usize::from(len) {
                return raw(c);
            }
            let cond = expr(c, r.rest());
            if opcode == op::IF {
                Piece::If { skip, cond }
            } else {
                Piece::ElseIf { skip, cond }
            }
        }
        op::SET => {
            let Some(target) = set_target(&mut r) else {
                return raw(c);
            };
            let Some(len) = r.u16() else {
                return raw(c);
            };
            if r.left() != usize::from(len) {
                return raw(c);
            }
            let value = expr(c, r.rest());
            Piece::Stmt(Stmt::Set {
                target,
                expr: value,
            })
        }
        _ => raw(c),
    }
}

/// An open `If` while nesting is rebuilt.
struct Frame {
    arms: Vec<Arm>,
    otherwise: Option<Vec<Stmt>>,
    /// The statement index and stored skip count of the last marker (`If`, `ElseIf`, `Else`).
    marker: (usize, u16),
}

impl Frame {
    fn current(&mut self) -> &mut Vec<Stmt> {
        if let Some(otherwise) = &mut self.otherwise {
            otherwise
        } else {
            &mut self
                .arms
                .last_mut()
                .expect("a frame always has an arm")
                .body
        }
    }

    fn finish(self) -> Stmt {
        Stmt::If {
            arms: self.arms,
            otherwise: self.otherwise,
        }
    }
}

/// The open block while the statements are read: the block, its `Begin`'s stored length and the byte offset after the
/// `Begin`.
struct OpenBlock {
    block: Block,
    len: u32,
    after_begin: usize,
}

/// Closes every open `If` into the sink at the end of a block or of the unit.
fn close_ifs(stack: &mut Vec<Frame>, sink: &mut Vec<Stmt>) {
    while let Some(frame) = stack.pop() {
        let stmt = frame.finish();
        match stack.last_mut() {
            Some(parent) => parent.current().push(stmt),
            None => sink.push(stmt),
        }
    }
}

fn push(stack: &mut [Frame], block: &mut Option<OpenBlock>, top: &mut Vec<Stmt>, stmt: Stmt) {
    match (stack.last_mut(), block) {
        (Some(frame), _) => frame.current().push(stmt),
        (None, Some(open)) => open.block.body.push(stmt),
        (None, None) => top.push(stmt),
    }
}

/// Decodes compiled script bytes with the default limits.
///
/// # Errors
///
/// Returns [`DecodeError::TooLong`] for a script over [`MAX_SCRIPT_BYTES`]. Anything else that is wrong with the bytes
/// is kept in the tree and counted in the report.
pub fn decode(bytes: &[u8], table: &FunctionTable) -> Result<Decoded, DecodeError> {
    decode_with(bytes, table, &Limits::DEFAULT)
}

/// Decodes compiled script bytes with the given limits.
///
/// # Errors
///
/// As [`decode`], for the limit given.
pub fn decode_with(
    bytes: &[u8],
    table: &FunctionTable,
    limits: &Limits,
) -> Result<Decoded, DecodeError> {
    if bytes.len() > limits.max_bytes {
        return Err(DecodeError::TooLong {
            len: bytes.len(),
            limit: limits.max_bytes,
        });
    }
    Ok(decode_bytes(bytes, table, *limits))
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/decode.rs: decode_bytes
// One loop over the pieces with one arm per kind of piece, as in the source: split into functions it would pass the
// block, stack, program and report between them for every arm.
#[allow(clippy::too_many_lines)]
fn decode_bytes(bytes: &[u8], table: &FunctionTable, limits: Limits) -> Decoded {
    let flats = split(bytes);
    let mut c = Ctx {
        table,
        limits,
        report: Report::default(),
        stmt: 0,
    };
    let mut program = Program::default();
    let mut block: Option<OpenBlock> = None;
    let mut stack: Vec<Frame> = Vec::new();
    // Blocks opened past the nesting limit and not yet closed: everything until the outermost one's close is left out.
    let mut skipping = 0_usize;
    let check_skip = |c: &mut Ctx<'_>, marker: (usize, u16), at: usize| {
        let expected = at - marker.0 - 1;
        if usize::from(marker.1) != expected {
            c.report.issues.push(Issue {
                kind: IssueKind::SkipMismatch,
                statement: marker.0,
                value: u32::from(marker.1),
            });
        }
    };
    for (i, flat) in flats.iter().enumerate() {
        c.stmt = i;
        let p = piece(&mut c, flat);
        if skipping > 0 {
            match &p {
                Piece::If { .. } => {
                    skipping += 1;
                    continue;
                }
                Piece::EndIf => {
                    skipping -= 1;
                    continue;
                }
                // A block's edge ends what was left out with it.
                Piece::Begin { .. } | Piece::End => skipping = 0,
                _ => continue,
            }
        }
        if matches!(p, Piece::If { .. }) && stack.len() >= c.limits.max_nesting {
            c.issue(
                IssueKind::NestedTooDeep,
                u32::try_from(c.limits.max_nesting).unwrap_or(u32::MAX),
            );
            c.report.raw_statements += 1;
            push(
                &mut stack,
                &mut block,
                &mut program.top,
                Stmt::Raw {
                    opcode: op::IF,
                    body: Vec::new(),
                },
            );
            skipping = 1;
            continue;
        }
        match p {
            Piece::ScriptName => {
                if i != 0 || program.script_name {
                    c.issue(IssueKind::MisplacedScriptName, 0);
                    push(
                        &mut stack,
                        &mut block,
                        &mut program.top,
                        Stmt::Raw {
                            opcode: op::SCRIPT_NAME,
                            body: Vec::new(),
                        },
                    );
                    c.report.raw_statements += 1;
                } else {
                    program.script_name = true;
                }
            }
            Piece::Begin { event, len, params } => {
                if let Some(mut open) = block.take() {
                    c.issue(IssueKind::BeginInsideBlock, 0);
                    close_ifs(&mut stack, &mut open.block.body);
                    program.blocks.push(open.block);
                } else if !stack.is_empty() {
                    c.issue(IssueKind::IfOpenAtBegin, 0);
                    close_ifs(&mut stack, &mut program.top);
                }
                if !program.top.is_empty() {
                    c.issue(
                        IssueKind::StatementsOutsideBlocks,
                        u32::try_from(program.top.len()).unwrap_or(u32::MAX),
                    );
                }
                block = Some(OpenBlock {
                    block: Block {
                        event,
                        params,
                        body: Vec::new(),
                    },
                    len,
                    after_begin: flat.end,
                });
            }
            Piece::End => {
                if let Some(mut open) = block.take() {
                    if !stack.is_empty() {
                        c.issue(IssueKind::IfOpenAtEnd, 0);
                        close_ifs(&mut stack, &mut open.block.body);
                    }
                    let actual = flat.end - open.after_begin;
                    if actual != open.len as usize {
                        c.issue(IssueKind::BlockLengthMismatch, open.len);
                    }
                    program.blocks.push(open.block);
                } else {
                    c.issue(IssueKind::EndWithoutBegin, 0);
                    c.report.raw_statements += 1;
                    push(
                        &mut stack,
                        &mut block,
                        &mut program.top,
                        Stmt::Raw {
                            opcode: op::END,
                            body: Vec::new(),
                        },
                    );
                }
            }
            Piece::If { skip, cond } => stack.push(Frame {
                arms: vec![Arm {
                    cond,
                    body: Vec::new(),
                }],
                otherwise: None,
                marker: (i, skip),
            }),
            Piece::ElseIf { skip, cond } => match stack.last_mut() {
                Some(frame) if frame.otherwise.is_none() => {
                    let marker = frame.marker;
                    frame.arms.push(Arm {
                        cond,
                        body: Vec::new(),
                    });
                    frame.marker = (i, skip);
                    check_skip(&mut c, marker, i);
                }
                // After the chain's `Else` the compiler still chains skip counts through it: the marker stays in the
                // `Else` body as a continuation.
                Some(frame) => {
                    let marker = frame.marker;
                    frame.marker = (i, skip);
                    frame.current().push(Stmt::Unmatched {
                        marker: Marker::ElseIf,
                        skip: Some(skip),
                        cond: Some(cond),
                    });
                    check_skip(&mut c, marker, i);
                    c.issue(IssueKind::ChainAfterElse, 0);
                }
                None => {
                    c.issue(IssueKind::UnmatchedElseIf, 0);
                    let stmt = Stmt::Unmatched {
                        marker: Marker::ElseIf,
                        skip: Some(skip),
                        cond: Some(cond),
                    };
                    push(&mut stack, &mut block, &mut program.top, stmt);
                }
            },
            Piece::Else { skip } => match stack.last_mut() {
                Some(frame) if frame.otherwise.is_none() => {
                    let marker = frame.marker;
                    frame.otherwise = Some(Vec::new());
                    frame.marker = (i, skip);
                    check_skip(&mut c, marker, i);
                }
                Some(frame) => {
                    let marker = frame.marker;
                    frame.marker = (i, skip);
                    frame.current().push(Stmt::Unmatched {
                        marker: Marker::Else,
                        skip: Some(skip),
                        cond: None,
                    });
                    check_skip(&mut c, marker, i);
                    c.issue(IssueKind::ChainAfterElse, 0);
                }
                None => {
                    c.issue(IssueKind::UnmatchedElse, 0);
                    let stmt = Stmt::Unmatched {
                        marker: Marker::Else,
                        skip: Some(skip),
                        cond: None,
                    };
                    push(&mut stack, &mut block, &mut program.top, stmt);
                }
            },
            Piece::EndIf => {
                if let Some(frame) = stack.pop() {
                    check_skip(&mut c, frame.marker, i);
                    let stmt = frame.finish();
                    push(&mut stack, &mut block, &mut program.top, stmt);
                } else {
                    c.issue(IssueKind::UnmatchedEndIf, 0);
                    let stmt = Stmt::Unmatched {
                        marker: Marker::EndIf,
                        skip: None,
                        cond: None,
                    };
                    push(&mut stack, &mut block, &mut program.top, stmt);
                }
            }
            Piece::Stmt(stmt) => push(&mut stack, &mut block, &mut program.top, stmt),
        }
    }
    c.stmt = flats.len();
    if let Some(mut open) = block.take() {
        c.issue(IssueKind::UnterminatedBlock, 0);
        close_ifs(&mut stack, &mut open.block.body);
        program.blocks.push(open.block);
    } else {
        if !stack.is_empty() {
            c.issue(IssueKind::UnterminatedIf, 0);
        }
        close_ifs(&mut stack, &mut program.top);
    }
    c.report.statements = flats.len();
    Decoded {
        program,
        report: c.report,
    }
}

#[cfg(test)]
mod tests;
