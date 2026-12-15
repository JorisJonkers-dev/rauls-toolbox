// SPDX-License-Identifier: GPL-3.0-only

//! Compiled script blobs from an instruction list, for the tests of the script decoder, and the records that embed
//! them.
//!
//! The assembler writes the layout itself and does not use the decoder's crate, so that a test that decodes what it
//! wrote compares two implementations. It computes what a compiler computes: the length of a `Begin` and the skip
//! counts of the `If` chain. Every value is made up; the opcodes a test passes are numbers it chose.
//!
//! The pieces: [`arg`] writes the parameters of a call, [`tok`] the tokens of an expression, [`Ins`] is one statement
//! and [`assemble`] turns a list of them into bytes. [`random_script`] writes a well-formed script from a seed. The
//! script record helpers ([`script_header`], [`local_variable`]) write the subrecords of a unit.

use crate::rng::Rng;

/// The parameters of a call.
pub mod arg {
    /// `n` and a 32-bit integer.
    #[must_use]
    pub fn int(value: i32) -> Vec<u8> {
        let mut out = vec![b'n'];
        out.extend_from_slice(&value.to_le_bytes());
        out
    }

    /// `z` and a 64-bit float.
    #[must_use]
    pub fn float(value: f64) -> Vec<u8> {
        let mut out = vec![b'z'];
        out.extend_from_slice(&value.to_le_bytes());
        out
    }

    /// `r` and a reference index.
    #[must_use]
    pub fn reference(index: u16) -> Vec<u8> {
        tagged(b'r', index)
    }

    /// A local variable: the letter (`s` or `f`) and its index.
    #[must_use]
    pub fn local(letter: char, index: u16) -> Vec<u8> {
        tagged(u8::try_from(letter).unwrap_or(b's'), index)
    }

    /// `G` and a reference index.
    #[must_use]
    pub fn global(index: u16) -> Vec<u8> {
        tagged(b'G', index)
    }

    /// A variable of another script: `r`, the reference index, the letter and the variable's index.
    #[must_use]
    pub fn remote(reference: u16, letter: char, index: u16) -> Vec<u8> {
        let mut out = tagged(b'r', reference);
        out.extend(tagged(u8::try_from(letter).unwrap_or(b's'), index));
        out
    }

    /// A bare 16-bit code.
    #[must_use]
    pub fn code(value: u16) -> Vec<u8> {
        value.to_le_bytes().to_vec()
    }

    /// One axis letter.
    #[must_use]
    pub fn axis(letter: char) -> Vec<u8> {
        vec![u8::try_from(letter).unwrap_or(b'X')]
    }

    /// A 16-bit length and the bytes of the text.
    #[must_use]
    pub fn string(text: &str) -> Vec<u8> {
        let mut out = u16::try_from(text.len())
            .unwrap_or(u16::MAX)
            .to_le_bytes()
            .to_vec();
        out.extend_from_slice(text.as_bytes());
        out
    }

    /// A bare 32-bit integer.
    #[must_use]
    pub fn bare_int(value: i32) -> Vec<u8> {
        value.to_le_bytes().to_vec()
    }

    fn tagged(tag: u8, index: u16) -> Vec<u8> {
        let mut out = vec![tag];
        out.extend_from_slice(&index.to_le_bytes());
        out
    }

    /// A parameter block: the 16-bit count `count`, then the parts. The count is a parameter of its own so that a
    /// test can write a block whose count is wrong.
    #[must_use]
    pub fn block_with_count(count: u16, parts: &[Vec<u8>]) -> Vec<u8> {
        let mut out = count.to_le_bytes().to_vec();
        for part in parts {
            out.extend_from_slice(part);
        }
        out
    }

    /// A parameter block of these parameters, with the right count.
    #[must_use]
    pub fn block(parts: &[Vec<u8>]) -> Vec<u8> {
        block_with_count(u16::try_from(parts.len()).unwrap_or(u16::MAX), parts)
    }
}

/// The tokens of an expression, without the space that precedes each in the bytes ([`expr`] adds it).
pub mod tok {
    /// A number literal as its text.
    #[must_use]
    pub fn num(text: &str) -> Vec<u8> {
        text.as_bytes().to_vec()
    }

    /// An operator as its text.
    #[must_use]
    pub fn op(text: &str) -> Vec<u8> {
        text.as_bytes().to_vec()
    }

    /// A local variable.
    #[must_use]
    pub fn local(letter: char, index: u16) -> Vec<u8> {
        super::arg::local(letter, index)
    }

    /// A global variable.
    #[must_use]
    pub fn global(index: u16) -> Vec<u8> {
        super::arg::global(index)
    }

    /// A variable of another script.
    #[must_use]
    pub fn remote(reference: u16, letter: char, index: u16) -> Vec<u8> {
        super::arg::remote(reference, letter, index)
    }

    /// `Z` and a reference index: a reference used as a value.
    #[must_use]
    pub fn reference(index: u16) -> Vec<u8> {
        let mut out = vec![b'Z'];
        out.extend_from_slice(&index.to_le_bytes());
        out
    }

    /// A call: `X`, the opcode, the length of the block and the block; `on` puts `r` and an index in front.
    #[must_use]
    pub fn call(on: Option<u16>, opcode: u16, block: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        if let Some(on) = on {
            out.push(b'r');
            out.extend_from_slice(&on.to_le_bytes());
        }
        out.push(b'X');
        out.extend_from_slice(&opcode.to_le_bytes());
        out.extend_from_slice(&u16::try_from(block.len()).unwrap_or(u16::MAX).to_le_bytes());
        out.extend_from_slice(block);
        out
    }
}

/// An expression: every token preceded by a space.
#[must_use]
pub fn expr(tokens: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    for token in tokens {
        out.push(b' ');
        out.extend_from_slice(token);
    }
    out
}

/// One statement of a script.
#[derive(Debug, Clone)]
pub enum Ins {
    /// `ScriptName`.
    ScriptName,
    /// `Begin`, with the event code and its parameter block if it has one; the length is computed at the `End`.
    Begin(u16, Option<Vec<u8>>),
    /// `Begin` with the length a test chooses.
    BeginLen(u16, u32, Option<Vec<u8>>),
    /// `End`.
    End,
    /// `Set`: the target (see [`arg::local`], [`arg::global`], [`arg::remote`]) and the tokens of the value.
    Set(Vec<u8>, Vec<Vec<u8>>),
    /// `If` with the tokens of its condition; the skip count is computed.
    If(Vec<Vec<u8>>),
    /// `If` with the skip count a test chooses.
    IfSkip(u16, Vec<Vec<u8>>),
    /// `ElseIf`; the skip count is computed.
    ElseIf(Vec<Vec<u8>>),
    /// `Else`; the skip count is computed.
    Else,
    /// `Else` with the skip count a test chooses.
    ElseSkip(u16),
    /// `EndIf`.
    EndIf,
    /// `Return`.
    Return,
    /// A call as a statement: the reference it runs on, the opcode and the parameter block (`None` for no block at
    /// all, which is not a block with a count of 0).
    Call(Option<u16>, u16, Option<Vec<u8>>),
    /// A statement with this opcode and this body, as it is.
    Raw(u16, Vec<u8>),
    /// These bytes, as they are.
    Bytes(Vec<u8>),
}

fn statement(opcode: u16, body: &[u8]) -> Vec<u8> {
    let mut out = opcode.to_le_bytes().to_vec();
    out.extend_from_slice(&u16::try_from(body.len()).unwrap_or(u16::MAX).to_le_bytes());
    out.extend_from_slice(body);
    out
}

fn with_expression(head: &[u8], tokens: &[Vec<u8>]) -> Vec<u8> {
    let e = expr(tokens);
    let mut out = head.to_vec();
    out.extend_from_slice(&u16::try_from(e.len()).unwrap_or(u16::MAX).to_le_bytes());
    out.extend_from_slice(&e);
    out
}

/// The statements of one chain that are waiting for their skip count.
fn patch_skip(out: &mut [Vec<u8>], marker: usize, at: usize) {
    let skip = u16::try_from(at - marker - 1).unwrap_or(u16::MAX);
    out[marker][4..6].copy_from_slice(&skip.to_le_bytes());
}

/// Writes the bytes of a script: the statements in order, with the length of each `Begin` and the skip counts of each
/// `If` chain filled in as a compiler fills them in. An `ElseIf`, `Else` or `EndIf` with no `If` open is written with
/// a skip count of 0.
#[must_use]
pub fn assemble(instructions: &[Ins]) -> Vec<u8> {
    /// A chain whose skip counts a test chose is not patched.
    const FIXED: usize = usize::MAX;
    let end = statement(0x11, &[]);
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut chains: Vec<usize> = Vec::new();
    // The statement index of each open `Begin`, and whether its length is computed.
    let mut begins: Vec<(usize, bool)> = Vec::new();
    for ins in instructions {
        let at = out.len();
        let bytes = match ins {
            Ins::ScriptName => statement(0x1D, &[]),
            Ins::Begin(event, params) | Ins::BeginLen(event, _, params) => {
                let explicit = if let Ins::BeginLen(_, len, _) = ins {
                    Some(*len)
                } else {
                    None
                };
                begins.push((at, explicit.is_none()));
                let mut body = event.to_le_bytes().to_vec();
                body.extend_from_slice(&explicit.unwrap_or(0).to_le_bytes());
                body.extend(params.iter().flatten());
                statement(0x10, &body)
            }
            Ins::End => {
                if let Some((begin, true)) = begins.pop() {
                    let len: usize =
                        out[begin + 1..].iter().map(Vec::len).sum::<usize>() + end.len();
                    let len = u32::try_from(len).unwrap_or(u32::MAX);
                    out[begin][6..10].copy_from_slice(&len.to_le_bytes());
                }
                end.clone()
            }
            Ins::Set(target, tokens) => statement(0x15, &with_expression(target, tokens)),
            Ins::If(tokens) => {
                chains.push(at);
                statement(0x16, &with_expression(&0_u16.to_le_bytes(), tokens))
            }
            Ins::IfSkip(skip, tokens) => {
                chains.push(FIXED);
                statement(0x16, &with_expression(&skip.to_le_bytes(), tokens))
            }
            Ins::ElseIf(tokens) => {
                advance(&mut chains, &mut out, at);
                statement(0x18, &with_expression(&0_u16.to_le_bytes(), tokens))
            }
            Ins::Else => {
                advance(&mut chains, &mut out, at);
                statement(0x17, &0_u16.to_le_bytes())
            }
            Ins::ElseSkip(skip) => {
                if let Some(last) = chains.last_mut() {
                    *last = FIXED;
                }
                statement(0x17, &skip.to_le_bytes())
            }
            Ins::EndIf => {
                if let Some(marker) = chains.pop().filter(|&marker| marker != FIXED) {
                    patch_skip(&mut out, marker, at);
                }
                statement(0x19, &[])
            }
            Ins::Return => statement(0x1E, &[]),
            Ins::Call(on, opcode, params) => {
                let mut bytes = Vec::new();
                if let Some(on) = on {
                    bytes.extend_from_slice(&0x1C_u16.to_le_bytes());
                    bytes.extend_from_slice(&on.to_le_bytes());
                }
                bytes.extend(statement(*opcode, params.as_deref().unwrap_or(&[])));
                bytes
            }
            Ins::Raw(opcode, body) => statement(*opcode, body),
            Ins::Bytes(bytes) => bytes.clone(),
        };
        out.push(bytes);
    }
    out.concat()
}

/// A marker of an open chain moves to statement `at`, and the marker it replaces gets its skip count.
fn advance(chains: &mut [usize], out: &mut [Vec<u8>], at: usize) {
    if let Some(last) = chains.last_mut() {
        if *last != usize::MAX {
            patch_skip(out, *last, at);
        }
        *last = at;
    }
}

/// The header subrecord of a script unit (`SCHR`): the three counters, the type code and the flags.
#[must_use]
pub fn script_header(
    ref_count: u32,
    compiled_size: u32,
    variable_count: u32,
    kind: u16,
    flags: u16,
) -> Vec<u8> {
    let mut out = vec![0; 4];
    out.extend_from_slice(&ref_count.to_le_bytes());
    out.extend_from_slice(&compiled_size.to_le_bytes());
    out.extend_from_slice(&variable_count.to_le_bytes());
    out.extend_from_slice(&kind.to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out
}

/// The record of a local variable of a script unit (`SLSD`): the index and the type code.
#[must_use]
pub fn local_variable(index: u32, type_code: u8) -> Vec<u8> {
    let mut out = index.to_le_bytes().to_vec();
    out.extend_from_slice(&[0; 12]);
    out.push(type_code);
    out.extend_from_slice(&[0; 7]);
    out
}

/// A well-formed script from a seed: a `ScriptName`, then `blocks` blocks of `statements` statements each, with
/// nested `If` chains, sets with expressions and calls with parameters of every tagged kind. The opcodes of the calls
/// are `0x1000` and up and come from `opcodes`, which must not be empty.
///
/// # Panics
/// When `opcodes` is empty.
#[must_use]
pub fn random_script(seed: u64, blocks: u32, statements: u32, opcodes: &[u16]) -> Vec<u8> {
    let mut rng = Rng::new(seed);
    let mut list = vec![Ins::ScriptName];
    for _ in 0..blocks {
        list.push(Ins::Begin(u16::try_from(rng.below(40)).unwrap_or(0), None));
        let mut elses: Vec<bool> = Vec::new();
        for _ in 0..statements {
            match rng.below(8) {
                0 => {
                    list.push(Ins::If(random_expr(&mut rng, opcodes)));
                    elses.push(false);
                }
                1 if elses.last() == Some(&false) => {
                    list.push(Ins::ElseIf(random_expr(&mut rng, opcodes)));
                }
                2 if elses.last() == Some(&false) => {
                    list.push(Ins::Else);
                    elses.pop();
                    elses.push(true);
                }
                3 if !elses.is_empty() => {
                    list.push(Ins::EndIf);
                    elses.pop();
                }
                4 => list.push(Ins::Set(
                    arg::local('s', u16::try_from(rng.below(5)).unwrap_or(0)),
                    random_expr(&mut rng, opcodes),
                )),
                5 => list.push(Ins::Return),
                _ => {
                    let count = rng.below(4);
                    let parts: Vec<Vec<u8>> = (0..count).map(|_| random_arg(&mut rng)).collect();
                    let opcode = opcodes[usize::try_from(
                        rng.below(u32::try_from(opcodes.len()).unwrap_or(1)),
                    )
                    .unwrap_or(0)];
                    let on =
                        (rng.below(3) == 0).then(|| u16::try_from(1 + rng.below(4)).unwrap_or(1));
                    list.push(Ins::Call(
                        on,
                        opcode,
                        (count > 0 || rng.below(2) == 0).then(|| arg::block(&parts)),
                    ));
                }
            }
        }
        for _ in 0..elses.len() {
            list.push(Ins::EndIf);
        }
        list.push(Ins::End);
    }
    assemble(&list)
}

fn random_arg(rng: &mut Rng) -> Vec<u8> {
    match rng.below(6) {
        0 => arg::int(i32::try_from(rng.below(1000)).unwrap_or(0) - 500),
        1 => arg::float(f64::from(rng.below(1000)) / 8.0),
        2 => arg::reference(u16::try_from(1 + rng.below(4)).unwrap_or(1)),
        3 => arg::local('f', u16::try_from(rng.below(5)).unwrap_or(0)),
        4 => arg::global(u16::try_from(1 + rng.below(4)).unwrap_or(1)),
        _ => arg::remote(
            u16::try_from(1 + rng.below(4)).unwrap_or(1),
            's',
            u16::try_from(rng.below(5)).unwrap_or(0),
        ),
    }
}

fn random_expr(rng: &mut Rng, opcodes: &[u16]) -> Vec<Vec<u8>> {
    let mut tokens = vec![random_operand(rng, opcodes)];
    for _ in 0..rng.below(3) {
        tokens.push(random_operand(rng, opcodes));
        tokens.push(tok::op(
            ["+", "-", "*", "==", "<", "&&"][usize::try_from(rng.below(6)).unwrap_or(0)],
        ));
    }
    tokens
}

fn random_operand(rng: &mut Rng, opcodes: &[u16]) -> Vec<u8> {
    match rng.below(5) {
        0 => tok::num(&format!("{}", rng.below(100))),
        1 => tok::num(&format!("{}.{}", rng.below(10), rng.below(100))),
        2 => tok::local('s', u16::try_from(rng.below(5)).unwrap_or(0)),
        3 => tok::reference(u16::try_from(1 + rng.below(4)).unwrap_or(1)),
        _ => {
            let opcode =
                opcodes[usize::try_from(rng.below(u32::try_from(opcodes.len()).unwrap_or(1)))
                    .unwrap_or(0)];
            tok::call(None, opcode, &arg::block(&[random_arg(rng)]))
        }
    }
}

/// A made-up function table for decoder tests: the opcodes and the text of one catalogue group that holds them.
///
/// The names and numbers are this project's own and say nothing about the game.
pub mod synthetic {
    /// A function with no parameters.
    pub const PLAIN: u16 = 0xFF00;
    /// An axis letter, then a tagged value.
    pub const AXIS_THEN_VALUE: u16 = 0xFF01;
    /// A bare 16-bit code, then a tagged value.
    pub const CODE_THEN_VALUE: u16 = 0xFF02;
    /// A string, then a tagged value.
    pub const STRING_THEN_VALUE: u16 = 0xFF03;
    /// A string, then format variables and a bare 32-bit integer.
    pub const MESSAGE: u16 = 0xFF04;
    /// An opcode that is in no row.
    pub const UNLISTED: u16 = 0xFF77;
    /// The event code of a block with no parameter block.
    pub const EVENT_PLAIN: u16 = 3;
    /// The event code of a block that has one.
    pub const EVENT_WITH_PARAMS: u16 = 5;

    /// The text of the group file that holds the rows above.
    pub const GROUP_TOML: &str = r#"
origin = "example"

[[function]]
name = "TestPlain"
opcode = 0xFF00
returns = "nothing"
source = "synthetic"
summary = "Made up."

[[function]]
name = "TestAxis"
opcode = 0xFF01
returns = "nothing"
source = "synthetic"
summary = "Made up."
params = [
    { name = "axis", type = "text", encoding = "axis" },
    { name = "value", type = "float" },
]

[[function]]
name = "TestCode"
opcode = 0xFF02
returns = "int"
source = "synthetic"
summary = "Made up."
params = [
    { name = "kind", type = "int", encoding = "enum:made_up_kind" },
    { name = "value", type = "float", optional = true },
]

[[function]]
name = "TestString"
opcode = 0xFF03
returns = "nothing"
source = "synthetic"
summary = "Made up."
params = [
    { name = "text", type = "text", encoding = "string" },
    { name = "value", type = "int" },
]

[[function]]
name = "TestMessage"
opcode = 0xFF04
returns = "nothing"
source = "synthetic"
summary = "Made up."
trailer = ["format_vars", "int32"]
params = [
    { name = "text", type = "text", encoding = "string" },
]

[[block]]
code = 3
name = "TestBlock"
source = "synthetic"

[[block]]
code = 5
name = "TestBlockWithParams"
params = true
source = "synthetic"
"#;
}
