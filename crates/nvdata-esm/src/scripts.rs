// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-formats
//! The compiled scripts (`SCDA`) of a plugin and the command opcodes they call. Only numbers leave this module: no
//! script text (`SCTX`), no names and no form data is returned. Every reader takes bytes, bounds every read, and
//! leaves out what does not fit, so a hostile plugin cannot make it run away or panic. What was left out is said:
//! a [`ScanReport`] counts the records that could not be read and names the place where a scan ended early.
//!
//! The statement layout is the game's compiler's: a 16-bit code and a 16-bit length, then the data; `0x1C` is a
//! reference prefix (the reference index follows, then the real statement). A command is a statement whose code is
//! its opcode. Commands also appear in the expressions of `Set`, `If` and `ElseIf` (token `X` or `x`), and in the
//! expression arguments of a command (version byte 1, a count, then a length-prefixed expression each); those are
//! followed with a strict shape check. Lambda bodies and arguments of another shape are not followed, so a count
//! is a lower bound of the real call sites.

use std::fmt;

/// Most plugin nesting (`GRUP` in `GRUP`) followed.
const MAX_GROUP_DEPTH: usize = 16;
/// Most compiled scripts returned from one plugin.
pub const MAX_SCRIPTS: usize = 200_000;
/// Most bytes of compiled scripts returned from one plugin, together: as many as one record may unpack to, so that a
/// caller that keeps all of them never needs more than twice the memory of one that takes them one at a time.
pub const MAX_SCRIPT_BYTES: usize = 64 * 1024 * 1024;
/// Most bytes one compressed record may inflate to.
const MAX_INFLATED: u64 = 64 * 1024 * 1024;
/// Most bytes the compressed records of one plugin may inflate to, together: 4 GiB, a plugin of 1 GiB packed to a
/// quarter of its size. It bounds the time and not the memory: the records are inflated one after the other, and a
/// file of 4 MB can hold streams that inflate to this much.
pub const MAX_INFLATED_TOTAL: u64 = 4 * 1024 * 1024 * 1024;
/// How deep expressions nest inside command arguments.
const MAX_NESTING: usize = 8;
/// The record flag for a zlib-compressed record body.
const COMPRESSED: u32 = 0x0004_0000;
/// Operator tokens of an expression are single bytes below this.
const OPERATOR_LIMIT: u8 = 45;

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

/// The limits on reading the scripts of one plugin. A plugin file is untrusted input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanLimits {
    /// The most scripts.
    pub scripts: usize,
    /// The most bytes of scripts, together.
    pub script_bytes: usize,
    /// The most bytes one compressed record may inflate to. A record over it is left out and counted.
    pub inflated: u64,
    /// The most bytes the compressed records may inflate to, together.
    pub inflated_total: u64,
}

impl ScanLimits {
    /// The limits [`compiled_scripts`] uses.
    pub const DEFAULT: Self = Self {
        scripts: MAX_SCRIPTS,
        script_bytes: MAX_SCRIPT_BYTES,
        inflated: MAX_INFLATED,
        inflated_total: MAX_INFLATED_TOTAL,
    };
}

impl Default for ScanLimits {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// What a scan of one plugin has used of its limits.
#[derive(Debug)]
pub(crate) struct Spent<'l> {
    limits: &'l ScanLimits,
    scripts: usize,
    script_bytes: usize,
    inflated: u64,
}

impl<'l> Spent<'l> {
    pub(crate) fn new(limits: &'l ScanLimits) -> Self {
        Self {
            limits,
            scripts: 0,
            script_bytes: 0,
            inflated: 0,
        }
    }

    /// Takes one more script from the limits.
    pub(crate) fn script(&mut self) -> Result<(), FaultKind> {
        if self.scripts >= self.limits.scripts {
            return Err(FaultKind::TooManyScripts);
        }
        self.scripts += 1;
        Ok(())
    }

    /// Takes `count` more bytes of scripts from the limits.
    pub(crate) fn script_bytes(&mut self, count: usize) -> Result<(), FaultKind> {
        self.script_bytes = self.script_bytes.saturating_add(count);
        if self.script_bytes > self.limits.script_bytes {
            return Err(FaultKind::TooManyScriptBytes);
        }
        Ok(())
    }

    /// Takes a record that says it inflates to `count` bytes from the limits, before anything is inflated.
    pub(crate) fn inflate(&mut self, count: u64) -> Result<(), FaultKind> {
        if count > self.limits.inflated {
            return Err(FaultKind::RecordTooLarge);
        }
        self.inflated = self.inflated.saturating_add(count);
        if self.inflated > self.limits.inflated_total {
            return Err(FaultKind::TooMuchInflated);
        }
        Ok(())
    }
}

/// Why a part of a plugin was left out of a scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FaultKind {
    /// Fewer bytes are left than the header of a record or group has.
    HeaderCut,
    /// The size of a record or group is larger than what is left of the file or of the group around it.
    SizePastEnd,
    /// The size of a group is smaller than its own header.
    GroupTooSmall,
    /// Groups nest deeper than any plugin does.
    TooDeep,
    /// A compressed record that does not inflate to the size it declares.
    NotInflated,
    /// A compressed record that declares more bytes than one record may inflate to.
    RecordTooLarge,
    /// A record whose data is not a run of whole subrecords.
    SubrecordCut,
    /// The plugin has more scripts than the limit.
    TooManyScripts,
    /// The scripts have more bytes than the limit.
    TooManyScriptBytes,
    /// The compressed records declare more bytes than the limit for all of them. What a record declares counts also when
    /// it then does not inflate, because the attempt can take as long.
    TooMuchInflated,
}

impl fmt::Display for FaultKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HeaderCut => "too few bytes for the header of a record or group",
            Self::SizePastEnd => "a record or group is larger than what is left",
            Self::GroupTooSmall => "a group is smaller than its own header",
            Self::TooDeep => "groups nest too deep",
            Self::NotInflated => "a compressed record cannot be unpacked",
            Self::RecordTooLarge => "a compressed record declares more bytes than the limit",
            Self::SubrecordCut => "a subrecord is larger than what is left of its record",
            Self::TooManyScripts => "the plugin has more scripts than the limit",
            Self::TooManyScriptBytes => "the scripts have more bytes than the limit",
            Self::TooMuchInflated => {
                "the compressed records declare more bytes than the limit for all of them"
            }
        })
    }
}

/// A part of a plugin that was left out of a scan: where it is and why. It holds nothing of what the file says there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault {
    /// The offset in the file of the record or group.
    pub at: usize,
    /// What is wrong there.
    pub kind: FaultKind,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at byte {}: {}", self.at, self.kind)
    }
}

/// What a scan of one plugin read and what it left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct ScanReport {
    /// The scripts given.
    pub scripts: usize,
    /// The records that could not be read, or only up to a point. The scan goes on after such a record.
    pub unread_records: usize,
    /// The first of them.
    pub first_unread: Option<Fault>,
    /// The place where the scan ended early: a limit of the whole plugin, which ends it for good, or else the first
    /// record or group whose size does not fit. What follows that one in the group around it was not looked at; the
    /// scan then goes on after that group.
    pub ended_early: Option<Fault>,
}

impl ScanReport {
    /// Whether the whole plugin was read, so that the scripts given are all it has.
    #[must_use]
    pub const fn is_whole(&self) -> bool {
        self.unread_records == 0 && self.ended_early.is_none()
    }
}

/// The compiled scripts of one plugin, and what was left out. Iterating gives the scripts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CompiledScripts {
    /// The `SCDA` payloads, in file order.
    pub scripts: Vec<Vec<u8>>,
    /// What was read and what was left out.
    pub report: ScanReport,
}

impl IntoIterator for CompiledScripts {
    type Item = Vec<u8>;
    type IntoIter = std::vec::IntoIter<Vec<u8>>;

    fn into_iter(self) -> Self::IntoIter {
        self.scripts.into_iter()
    }
}

/// The `SCDA` payloads of every record of `plugin` (scripts, dialogue results, quest stages, terminals and so on),
/// in file order, within [`ScanLimits::DEFAULT`]. [`visit_compiled_scripts`] gives the same scripts without keeping
/// them.
#[must_use]
pub fn compiled_scripts(plugin: &[u8]) -> CompiledScripts {
    let mut scripts = Vec::new();
    let report = visit_compiled_scripts(plugin, &ScanLimits::DEFAULT, |script| {
        scripts.push(script.to_vec());
    });
    CompiledScripts { scripts, report }
}

/// Gives each script of [`compiled_scripts`] to `visit`, one at a time and in file order. At most one inflated record
/// is held at a time.
pub fn visit_compiled_scripts(
    plugin: &[u8],
    limits: &ScanLimits,
    visit: impl FnMut(&[u8]),
) -> ScanReport {
    let mut scan = Scan {
        spent: Spent::new(limits),
        report: ScanReport::default(),
        visit,
    };
    if let Err(limit) = scan.walk_records(plugin, 0, 0) {
        // The one that ended the scan for good says more than a size that did not fit before it.
        scan.report.ended_early = Some(limit);
    }
    scan.report.scripts = scan.spent.scripts;
    scan.report
}

struct Scan<'l, V> {
    spent: Spent<'l>,
    report: ScanReport,
    visit: V,
}

impl<V: FnMut(&[u8])> Scan<'_, V> {
    /// Walks the records and groups in `data`, which starts at `base` in the file. The error is the limit that ends
    /// the whole scan.
    fn walk_records(&mut self, data: &[u8], base: usize, depth: usize) -> Result<(), Fault> {
        let mut at = 0;
        while at < data.len() {
            let here = base + at;
            let (Some(kind), Some(size), Some(flags)) = (
                data.get(at..at + 4),
                u32_at(data, at + 4).map(|n| n as usize),
                u32_at(data, at + 8),
            ) else {
                self.ended(here, FaultKind::HeaderCut);
                return Ok(());
            };
            let Some(rest) = data.get(at + 24..) else {
                self.ended(here, FaultKind::HeaderCut);
                return Ok(());
            };
            let group = kind == b"GRUP";
            // The size of a group includes its own 24 byte header.
            let Some(size) = (if group {
                size.checked_sub(24)
            } else {
                Some(size)
            }) else {
                self.ended(here, FaultKind::GroupTooSmall);
                return Ok(());
            };
            let Some(body) = rest.get(..size) else {
                self.ended(here, FaultKind::SizePastEnd);
                return Ok(());
            };
            if !group {
                self.record(body, flags, here)?;
            } else if depth < MAX_GROUP_DEPTH {
                self.walk_records(body, here + 24, depth + 1)?;
            } else if !body.is_empty() {
                self.ended(here, FaultKind::TooDeep);
            }
            at += 24 + size;
        }
        Ok(())
    }

    fn ended(&mut self, at: usize, kind: FaultKind) {
        self.report.ended_early.get_or_insert(Fault { at, kind });
    }

    fn record(&mut self, body: &[u8], flags: u32, at: usize) -> Result<(), Fault> {
        let read = if flags & COMPRESSED == 0 {
            self.walk_subrecords(body)
        } else {
            self.inflate(body)
                .and_then(|inflated| self.walk_subrecords(&inflated))
        };
        match read {
            Ok(()) => Ok(()),
            Err(
                kind @ (FaultKind::TooManyScripts
                | FaultKind::TooManyScriptBytes
                | FaultKind::TooMuchInflated),
            ) => Err(Fault { at, kind }),
            Err(kind) => {
                self.report.unread_records += 1;
                self.report.first_unread.get_or_insert(Fault { at, kind });
                Ok(())
            }
        }
    }

    fn inflate(&mut self, body: &[u8]) -> Result<Vec<u8>, FaultKind> {
        let (Some(expected), Some(stream)) = (u32_at(body, 0), body.get(4..)) else {
            return Err(FaultKind::NotInflated);
        };
        self.spent.inflate(u64::from(expected))?;
        // The stream must inflate to the size it declares. A trailer that is missing or wrong is accepted when the
        // size is right (the container reader of this crate does the same): the game's own plugins can hold such
        // streams.
        let expected = usize::try_from(expected).map_err(|_| FaultKind::RecordTooLarge)?;
        nvdata_inflate::zlib_decompress_ex(stream, Some(expected))
            .map(|(inflated, _)| inflated)
            .map_err(|_| FaultKind::NotInflated)
    }

    /// Gives the scripts of one record. On an error the scripts before it were given.
    fn walk_subrecords(&mut self, body: &[u8]) -> Result<(), FaultKind> {
        let mut at = 0;
        let mut large: Option<usize> = None;
        while at < body.len() {
            let (Some(kind), Some(small)) = (body.get(at..at + 4), u16_at(body, at + 4)) else {
                return Err(FaultKind::SubrecordCut);
            };
            let small = usize::from(small);
            let size = large.take().unwrap_or(small);
            if kind == b"XXXX" {
                large = u32_at(body, at + 6).map(|n| n as usize);
                at += 6 + small;
                continue;
            }
            let Some(data) = body.get(at + 6..).and_then(|rest| rest.get(..size)) else {
                return Err(FaultKind::SubrecordCut);
            };
            if kind == b"SCDA" {
                self.spent.script_bytes(data.len())?;
                self.spent.script()?;
                (self.visit)(data);
            }
            at += 6 + size;
        }
        if at > body.len() || large.is_some() {
            return Err(FaultKind::SubrecordCut);
        }
        Ok(())
    }
}

/// The opcodes of the commands one compiled script calls, one entry per call site, in script order. Opcodes below
/// `0x1000` (the game's own statements and commands) are included; the caller picks the ranges it wants.
#[must_use]
pub fn command_calls(script: &[u8]) -> Vec<u16> {
    let mut calls = Vec::new();
    let mut at = 0;
    while at + 4 <= script.len() {
        let (code, length, data_at) = if u16_at(script, at) == Some(0x1c) {
            let (Some(code), Some(length)) = (u16_at(script, at + 4), u16_at(script, at + 6))
            else {
                break;
            };
            (code, usize::from(length), at + 8)
        } else {
            let (Some(code), Some(length)) = (u16_at(script, at), u16_at(script, at + 2)) else {
                break;
            };
            (code, usize::from(length), at + 4)
        };
        let Some(data) = script.get(data_at..data_at + length) else {
            break;
        };
        match code {
            0x15 => set_calls(data, &mut calls),
            0x16 | 0x18 => {
                if let Some(expr) = data.get(2..) {
                    expression_calls(expr, 0, &mut calls);
                }
            }
            // The statements of the language itself: `Begin`, `End`, `Else`, `EndIf`, `Return`, `ScriptName`...
            0x10..=0x1f => {}
            opcode => {
                calls.push(opcode);
                argument_calls(data, 0, &mut calls);
            }
        }
        at = data_at + length;
    }
    calls
}

/// `Set <variable> to <expression>`: skip the variable (`r` and a reference first for another script's, the type
/// byte, an index for a local; or `G` and a global's index), then read the expression.
fn set_calls(data: &[u8], calls: &mut Vec<u16>) {
    let mut at = 0;
    if data.first() == Some(&b'G') {
        at = 3;
    } else {
        if data.first() == Some(&b'r') {
            at = 3;
        }
        match data.get(at) {
            Some(b'f' | b's') => at += 3,
            Some(b'r') | None => return,
            Some(_) => at += 1,
        }
    }
    if let Some(expr) = data.get(at..) {
        expression_calls(expr, 0, calls);
    }
}

/// The calls of `args` when it has the shape of expression arguments, at either of the two usual starts.
fn argument_calls(args: &[u8], depth: usize, calls: &mut Vec<u16>) {
    if depth >= MAX_NESTING {
        return;
    }
    for start in [0usize, 2] {
        if args.get(start) != Some(&1) {
            continue;
        }
        let Some(&count) = args.get(start + 1) else {
            continue;
        };
        let mut at = start + 2;
        let mut parts = Vec::new();
        for _ in 0..count {
            let Some(length) = u16_at(args, at).map(usize::from) else {
                break;
            };
            if length < 2 || at + length > args.len() {
                break;
            }
            parts.push(&args[at..at + length]);
            at += length;
        }
        if parts.len() == usize::from(count) && at == args.len() {
            for part in parts {
                expression_calls(part, depth + 1, calls);
            }
            return;
        }
    }
}

/// One expression: its length word (which counts itself), then tokens. Stops at a token it does not know.
fn expression_calls(expr: &[u8], depth: usize, calls: &mut Vec<u16>) {
    let Some(length) = u16_at(expr, 0).map(usize::from) else {
        return;
    };
    let Some(tokens) = expr.get(2..length.min(expr.len())) else {
        return;
    };
    let mut at = 0;
    while let Some(&token) = tokens.get(at) {
        at += 1;
        let step = match token {
            b'B' | b'b' => 1,
            b'I' | b'i' | b'R' | b'G' => 2,
            b'L' | b'l' => 4,
            b'Z' => 8,
            b'V' => 5,
            b'K' => 0,
            b'S' => match u16_at(tokens, at) {
                Some(n) => 2 + usize::from(n),
                None => return,
            },
            b'F' => match u32_at(tokens, at) {
                Some(n) => 4 + n as usize,
                None => return,
            },
            b'X' | b'x' => {
                let (Some(opcode), Some(args_len)) =
                    (u16_at(tokens, at + 2), u16_at(tokens, at + 4))
                else {
                    return;
                };
                let args_len = usize::from(args_len);
                if args_len < 2 {
                    return;
                }
                calls.push(opcode);
                if let Some(args) = tokens.get(at + 6..at + 4 + args_len) {
                    argument_calls(args, depth, calls);
                }
                4 + args_len
            }
            t if t < OPERATOR_LIMIT => 0,
            _ => return,
        };
        at += step;
        if at > tokens.len() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::plugin_builder::{PluginBuilder, ScdaBuilder};
    use nvdata_testkit::plugin_file::{Body, GroupSpec, PluginFile, RecordSpec};
    use nvdata_testkit::{covers, ids};

    #[test]
    fn statements_expressions_and_nested_arguments_are_counted() {
        covers(&[ids::formats::data_files::SCRIPT_SCAN]);
        let script = ScdaBuilder::new()
            .call(0x1401)
            .call_on(2, 0x2201)
            .set_to(&[0x2202, 0x1401])
            .if_calls(&[0x3101], Some("marker"))
            .call_with_expressions(0x1500, &[&[0x2203], &[0x3c93]])
            .build();
        assert_eq!(
            command_calls(&script),
            [
                0x1401, 0x2201, 0x2202, 0x1401, 0x3101, 0x1500, 0x2203, 0x3c93
            ]
        );
    }

    #[test]
    fn plugin_scripts_are_found_in_their_group() {
        let a = ScdaBuilder::new().call(0x1401).build();
        let b = ScdaBuilder::new().call(0x1402).build();
        let plugin = PluginBuilder::new()
            .script(a.clone(), "secret one")
            .script(b.clone(), "secret two")
            .build();
        let read = compiled_scripts(&plugin);
        assert!(read.report.is_whole());
        assert_eq!(read.report.scripts, 2);
        assert_eq!(read.scripts, [a, b]);
    }

    #[test]
    fn a_compressed_record_is_read() {
        use flate2::{Compression, write::ZlibEncoder};
        use std::io::Write;
        covers(&[ids::formats::data_files::SCRIPT_SCAN]);
        let script = ScdaBuilder::new().call(0x1401).build();
        let mut body = Vec::new();
        body.extend_from_slice(b"SCDA");
        body.extend_from_slice(&u16::try_from(script.len()).unwrap().to_le_bytes());
        body.extend_from_slice(&script);
        let mut z = ZlibEncoder::new(Vec::new(), Compression::default());
        z.write_all(&body).unwrap();
        let packed = z.finish().unwrap();
        let mut record = Vec::new();
        record.extend_from_slice(b"INFO");
        record.extend_from_slice(&u32::try_from(packed.len() + 4).unwrap().to_le_bytes());
        record.extend_from_slice(&COMPRESSED.to_le_bytes());
        record.extend_from_slice(&[0; 12]);
        record.extend_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
        record.extend_from_slice(&packed);
        assert_eq!(compiled_scripts(&record).scripts, [script]);
    }

    /// A script record of `len` zero bytes of compiled code, which pack to almost nothing.
    fn packed(id: u32, len: usize) -> RecordSpec {
        RecordSpec::new(b"SCPT", id)
            .sub(b"SCDA", &vec![0; len])
            .body(Body::Zlib)
    }

    fn plugin_of(records: impl IntoIterator<Item = RecordSpec>) -> Vec<u8> {
        let group = records
            .into_iter()
            .fold(GroupSpec::top(b"SCPT"), GroupSpec::record);
        PluginFile::new().group(group).build()
    }

    #[test]
    fn a_small_plugin_cannot_ask_for_much_memory() {
        covers(&[ids::formats::data_files::SCRIPT_SCAN]);
        // 24 scripts of 4 MiB from less than 200 KiB: 96 MiB if all were kept.
        let plugin = plugin_of((0..24).map(|id| packed(id + 1, 4 << 20)));
        assert!(plugin.len() < 200 << 10, "{} bytes", plugin.len());
        let read = compiled_scripts(&plugin);
        let kept: usize = read.scripts.iter().map(Vec::len).sum();
        assert_eq!(kept, MAX_SCRIPT_BYTES);
        assert_eq!(read.report.scripts, 16);
        let end = read.report.ended_early.unwrap();
        assert_eq!(end.kind, FaultKind::TooManyScriptBytes);
        assert_eq!(&plugin[end.at..end.at + 4], b"SCPT");
        assert_eq!(&plugin[end.at + 12..end.at + 16], 17_u32.to_le_bytes());

        // The same plugin with limits a caller picks: on what is inflated together, for one record, and on scripts.
        let mib = |n: u64| n << 20;
        let scan = |limits: ScanLimits| visit_compiled_scripts(&plugin, &limits, |_| {});
        let few = scan(ScanLimits {
            inflated_total: mib(9),
            ..ScanLimits::DEFAULT
        });
        assert_eq!(few.scripts, 2);
        assert_eq!(few.ended_early.unwrap().kind, FaultKind::TooMuchInflated);
        let few = scan(ScanLimits {
            scripts: 3,
            ..ScanLimits::DEFAULT
        });
        assert_eq!(few.scripts, 3);
        assert_eq!(few.ended_early.unwrap().kind, FaultKind::TooManyScripts);
        let none = scan(ScanLimits {
            inflated: mib(4),
            ..ScanLimits::DEFAULT
        });
        assert_eq!((none.scripts, none.unread_records), (0, 24));
        assert_eq!(none.first_unread.unwrap().kind, FaultKind::RecordTooLarge);
        assert!(none.ended_early.is_none() && !none.is_whole());
    }

    #[test]
    fn a_damaged_plugin_says_where_the_scan_ended() {
        covers(&[ids::formats::data_files::SCRIPT_SCAN]);
        let script = |opcode| ScdaBuilder::new().call(opcode).build();
        let record = |id, opcode| RecordSpec::new(b"SCPT", id).sub(b"SCDA", &script(opcode));
        let good = plugin_of([record(1, 0x1401), record(2, 0x1402), record(3, 0x1403)]);
        let place = |id: u32| {
            let mut wanted = b"SCPT\0\0\0\0\0\0\0\0".to_vec();
            wanted.extend_from_slice(&id.to_le_bytes());
            wanted[4..8].copy_from_slice(
                &u32::try_from(script(0x1401).len() + 6)
                    .unwrap()
                    .to_le_bytes(),
            );
            good.windows(16).position(|w| w == wanted).unwrap()
        };
        let group = place(1) - 24;
        let (second, third) = (place(2), place(3));
        assert!(compiled_scripts(&good).report.is_whole());

        let mut file = good.clone();
        file[second + 7] = 0x7F; // the size of the second record
        let read = compiled_scripts(&file);
        assert_eq!(read.scripts, [script(0x1401)]);
        let end = Fault {
            at: second,
            kind: FaultKind::SizePastEnd,
        };
        assert_eq!(read.report.ended_early, Some(end));
        assert_eq!(
            end.to_string(),
            format!("at byte {second}: a record or group is larger than what is left")
        );

        // The file ends inside the third record: the group around it is larger than what is left.
        let read = compiled_scripts(&good[..third + 30]);
        assert_eq!(read.scripts, Vec::<Vec<u8>>::new());
        assert_eq!(
            read.report.ended_early,
            Some(Fault {
                at: group,
                kind: FaultKind::SizePastEnd
            })
        );
        let mut file = good.clone();
        file[group + 4..group + 8].copy_from_slice(&23_u32.to_le_bytes());
        let end = compiled_scripts(&file).report.ended_early.unwrap();
        assert_eq!((end.at, end.kind), (group, FaultKind::GroupTooSmall));
        let mut file = good.clone();
        file.extend_from_slice(b"SCPT");
        let read = compiled_scripts(&file);
        assert_eq!(read.scripts.len(), 3);
        let end = read.report.ended_early.unwrap();
        assert_eq!((end.at, end.kind), (good.len(), FaultKind::HeaderCut));
    }

    #[test]
    fn a_record_that_cannot_be_read_is_counted_and_the_scan_goes_on() {
        let script = |opcode| ScdaBuilder::new().call(opcode).build();
        let mut not_a_stream = RecordSpec::new(b"SCPT", 1).sub(b"SCDA", &script(0x1401));
        not_a_stream.flags = COMPRESSED;
        let plugin = plugin_of([
            not_a_stream,
            RecordSpec::new(b"SCPT", 2).sub(b"SCDA", &script(0x1402)),
        ]);
        let read = compiled_scripts(&plugin);
        assert_eq!(read.scripts, [script(0x1402)]);
        assert_eq!(read.report.unread_records, 1);
        assert_eq!(read.report.ended_early, None);
        assert!(!read.report.is_whole());

        // A subrecord that runs past its record: what stands before it is given.
        let mut record = RecordSpec::new(b"SCPT", 2)
            .sub(b"SCDA", &script(0x1402))
            .sub(b"SCTX", b"made up");
        let plugin = plugin_of([record.clone()]);
        let at = plugin.windows(4).position(|w| w == b"SCTX").unwrap();
        let mut file = plugin;
        file[at + 5] = 1;
        let read = compiled_scripts(&file);
        assert_eq!(read.scripts, [script(0x1402)]);
        assert_eq!(
            read.report.first_unread.unwrap().kind,
            FaultKind::SubrecordCut
        );
        // A size marker with nothing behind it.
        record = record.sub(b"XXXX", &9_u32.to_le_bytes());
        let read = compiled_scripts(&plugin_of([record]));
        assert_eq!((read.scripts.len(), read.report.unread_records), (1, 1));
    }

    #[test]
    fn groups_that_nest_too_deep_are_said() {
        let nest = |depth: usize| {
            let record =
                RecordSpec::new(b"SCPT", 1).sub(b"SCDA", &ScdaBuilder::new().call(0x1401).build());
            let inner = GroupSpec::top(b"SCPT").record(record);
            let group = (1..depth).fold(inner, |inner, _| GroupSpec::top(b"CELL").group(inner));
            compiled_scripts(&PluginFile::new().group(group).build())
        };
        assert!(nest(MAX_GROUP_DEPTH).report.is_whole());
        assert_eq!(nest(MAX_GROUP_DEPTH).scripts.len(), 1);
        let deep = nest(MAX_GROUP_DEPTH + 1);
        assert_eq!(deep.scripts.len(), 0);
        assert_eq!(deep.report.ended_early.unwrap().kind, FaultKind::TooDeep);
    }

    #[test]
    fn no_changed_bit_makes_the_scan_panic_or_give_more_than_it_counts() {
        let plugin = plugin_of([
            RecordSpec::new(b"SCPT", 1).sub(b"SCDA", &ScdaBuilder::new().call(0x1401).build()),
            packed(2, 64),
        ]);
        for bit in 0..plugin.len() * 8 {
            let mut file = plugin.clone();
            file[bit / 8] ^= 1 << (bit % 8);
            let read = compiled_scripts(&file);
            assert_eq!(read.scripts.len(), read.report.scripts);
            let faults = [read.report.first_unread, read.report.ended_early];
            for fault in faults.into_iter().flatten() {
                assert!(fault.at <= file.len() && !fault.to_string().is_empty());
            }
        }
    }

    #[test]
    fn truncated_and_hostile_input_stops_without_panic() {
        let plugin = PluginBuilder::new()
            .script(ScdaBuilder::new().call(0x1401).build(), "x")
            .build();
        for cut in 0..plugin.len() {
            let _ = compiled_scripts(&plugin[..cut]);
        }
        let script = ScdaBuilder::new()
            .set_to(&[0x2202])
            .call_with_expressions(0x1500, &[&[0x2203]])
            .build();
        for cut in 0..script.len() {
            let _ = command_calls(&script[..cut]);
        }
        let _ = command_calls(&[0xff; 64]);
        let _ = compiled_scripts(&[0xff; 64]);
    }
}
