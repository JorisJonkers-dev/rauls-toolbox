// SPDX-License-Identifier: GPL-3.0-only

//! Rules that hold for every input of the script decoder: it never panics, it is bounded, and a well-formed script
//! decodes without a note. Scripts come from the generator of the testkit.

use nvdata_script::decode::{IssueKind, Limits, decode, decode_with};
use nvdata_script::ir::{Program, Stmt};
use nvdata_script::table::FunctionTable;
use nvdata_script::{Catalogue, parse_group};
use nvdata_testkit::script_blob::{random_script, synthetic as s};
use nvdata_testkit::{covers, ids};
use proptest::prelude::*;

fn table() -> FunctionTable {
    let group = parse_group("test", s::GROUP_TOML).expect("a group");
    FunctionTable::from_catalogue(&Catalogue::from_groups(vec![group])).expect("a table")
}

fn raw_statements(program: &Program) -> usize {
    let mut count = 0;
    program.walk(&mut |stmt| {
        if matches!(stmt, Stmt::Raw { .. }) {
            count += 1;
        }
    });
    count
}

proptest! {
    #[test]
    fn any_bytes_decode_without_panicking_and_the_report_agrees_with_the_tree(
        bytes in proptest::collection::vec(any::<u8>(), 0..400)
    ) {
        covers(&[ids::formats::script_bytecode::DECODE_NEVER_PANICS]);
        let decoded = decode(&bytes, &table()).expect("short input");
        if decoded.report.count(IssueKind::NestedTooDeep) == 0 {
            prop_assert_eq!(decoded.report.raw_statements, raw_statements(&decoded.program));
        }
        prop_assert!(decoded.report.raw_total() <= decoded.report.statements + decoded.report.raw_tokens + decoded.report.raw_args);
    }

    #[test]
    fn bytes_that_look_like_statements_decode_without_panicking(
        statements in proptest::collection::vec((0_u16..0x30, proptest::collection::vec(any::<u8>(), 0..24)), 0..30)
    ) {
        covers(&[ids::formats::script_bytecode::DECODE_NEVER_PANICS]);
        let mut bytes = Vec::new();
        for (opcode, body) in &statements {
            bytes.extend_from_slice(&opcode.to_le_bytes());
            bytes.extend_from_slice(&u16::try_from(body.len()).unwrap().to_le_bytes());
            bytes.extend_from_slice(body);
        }
        let decoded = decode(&bytes, &table()).expect("short input");
        prop_assert!(decoded.report.statements <= statements.len() * 2 + 1);
    }

    #[test]
    fn a_well_formed_script_decodes_with_no_note_and_every_prefix_of_it_decodes(
        seed in any::<u64>(), blocks in 1_u32..4, statements in 0_u32..25
    ) {
        covers(&[ids::formats::script_bytecode::DECODE_NEVER_PANICS]);
        let bytes = random_script(seed, blocks, statements, &[s::PLAIN, s::UNLISTED]);
        let table = table();
        let decoded = decode(&bytes, &table).expect("short input");
        let notes: Vec<_> = decoded
            .report
            .issues
            .iter()
            .filter(|issue| issue.kind != IssueKind::UnknownOpcode)
            .collect();
        prop_assert!(notes.is_empty(), "{notes:?}");
        prop_assert_eq!(decoded.report.raw_total(), 0);
        prop_assert_eq!(decoded.program.blocks.len(), usize::try_from(blocks).unwrap());
        for end in 0..bytes.len() {
            prop_assert!(decode(&bytes[..end], &table).is_ok());
        }
    }

    #[test]
    fn a_limit_on_the_script_length_is_exact(len in 0_usize..64, limit in 0_usize..64) {
        covers(&[ids::formats::script_bytecode::DECODE_LIMITS]);
        let limits = Limits { max_bytes: limit, ..Limits::DEFAULT };
        let result = decode_with(&vec![0; len], &table(), &limits);
        prop_assert_eq!(result.is_ok(), len <= limit);
    }
}
