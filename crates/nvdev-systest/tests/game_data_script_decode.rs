// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3, joining `nvdata-esm` (the script units of a record) and `nvdata-script` (the bytecode decoder) with
//! the game's plugins (`docs/testing.md`, "The game-data lane").
//!
//! Every compiled script of every `.esm` and `.esp` under the roots is decoded within the decoder's limits. The
//! function table is the empty one (the repository holds no game function rows), so every call is counted as an
//! opcode that is not in the table; that count is the lane's evidence of how much a table must hold. A script fails
//! the lane only when the decoder refuses it (`script_decode.too_long`) or panics. Everything else is counted:
//! scripts, statements, calls, distinct opcodes, and notes by kind. Only counts and error kinds are printed.

use std::collections::BTreeSet;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use nvdata_esm::Plugin;
use nvdata_esm::script_units::{ReadIssues, read_nodes};
use nvdata_script::decode::{IssueKind, decode};
use nvdata_script::ir::{Expr, Program, Stmt, Token};
use nvdata_script::table::FunctionTable;
use nvdata_testkit::game_data::{
    self, Findings, Found, Roots, Source, guarded, is_empty_file, note_caps, par_map,
};

/// Floor: the fewest plugins of the game root the lane must read. New Vegas has 10.
const FLOOR_PLUGINS: usize = 5;
/// A plugin larger than this is read with no other big one at the same time.
const BIG_PLUGIN_BYTES: u64 = 64 * 1024 * 1024;
static BIG_ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn plugins(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["esm", "esp"]))
}

fn opcodes_in_expr(expr: &Expr, into: &mut BTreeSet<u16>) {
    for token in &expr.0 {
        if let Token::Call { call } = token {
            into.insert(call.opcode);
        }
    }
}

fn opcodes_of(program: &Program) -> BTreeSet<u16> {
    let mut opcodes = BTreeSet::new();
    program.walk(&mut |stmt| match stmt {
        Stmt::Call { call } => {
            opcodes.insert(call.opcode);
        }
        Stmt::Set { expr, .. } => opcodes_in_expr(expr, &mut opcodes),
        Stmt::If { arms, .. } => {
            for arm in arms {
                opcodes_in_expr(&arm.cond, &mut opcodes);
            }
        }
        Stmt::Unmatched {
            cond: Some(cond), ..
        } => opcodes_in_expr(cond, &mut opcodes),
        _ => {}
    });
    opcodes
}

fn read_one(source: &Source) -> (Findings, BTreeSet<u16>) {
    let mut findings = Findings::new();
    let mut opcodes = BTreeSet::new();
    guarded(&mut findings, "script_decode", source, |findings| {
        opcodes = read_inner(findings, source);
    });
    (findings, opcodes)
}

fn read_inner(findings: &mut Findings, source: &Source) -> BTreeSet<u16> {
    let mut opcodes = BTreeSet::new();
    findings.checked(source.root);
    if is_empty_file(findings, "script_decode", source) {
        return opcodes;
    }
    let _big = (source.len() > BIG_PLUGIN_BYTES).then(|| {
        BIG_ONE_AT_A_TIME
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    });
    let Ok(bytes) = std::fs::read(&source.path) else {
        findings.fail("script_decode.io", source, "");
        return opcodes;
    };
    let Ok(plugin) = Plugin::parse(&bytes) else {
        findings.fail("script_decode.plugin_refused", source, "");
        return opcodes;
    };
    let started = Instant::now();
    let mut read_issues = ReadIssues::default();
    let units = read_nodes(plugin.nodes(), &mut read_issues);
    for (kind, count) in read_issues.iter() {
        findings.count(&format!("unit_read.{}", kind.name()), count);
    }
    let table = FunctionTable::empty();
    findings.count("units", units.len() as u64);
    for unit in &units {
        if !unit.has_compiled {
            findings.count("units.without_compiled_bytes", 1);
            continue;
        }
        findings.count("scripts", 1);
        match decode(&unit.bytes, &table) {
            Ok(decoded) => {
                findings.count("statements", decoded.report.statements as u64);
                findings.count("calls", decoded.report.calls as u64);
                findings.count("raw.statements", decoded.report.raw_statements as u64);
                findings.count("raw.tokens", decoded.report.raw_tokens as u64);
                findings.count("raw.args", decoded.report.raw_args as u64);
                for kind in IssueKind::ALL {
                    let count = decoded.report.count(kind);
                    if count > 0 {
                        findings.count(&format!("issue.{}", kind.name()), count as u64);
                    }
                }
                opcodes.extend(opcodes_of(&decoded.program));
            }
            Err(_) => findings.fail("script_decode.too_long", source, ""),
        }
    }
    findings.time(
        "script_decode.read",
        source,
        started.elapsed(),
        source.len(),
    );
    opcodes
}

#[test]
fn game_data_every_compiled_script_decodes_within_the_limits() {
    let name = "game_data_every_compiled_script_decodes_within_the_limits";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let mut findings = Findings::new();
    if let Some(any) = found.files.first() {
        note_caps(&mut findings, found, any);
    }
    let mut distinct = BTreeSet::new();
    for (part, opcodes) in par_map(&found.files, read_one) {
        findings.merge(part);
        distinct.extend(opcodes);
    }
    // With the empty table every opcode seen is one the table does not hold.
    findings.count("opcodes.distinct", distinct.len() as u64);
    findings.count("opcodes.not_in_table", distinct.len() as u64);
    if let Some(&most) = distinct.iter().next_back() {
        findings.count("opcodes.highest_seen", u64::from(most));
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}
