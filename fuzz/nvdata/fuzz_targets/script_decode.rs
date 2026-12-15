// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
use nvdata_script::decode::{Limits, decode_with};
use nvdata_script::table::FunctionTable;
use nvdata_script::{Catalogue, parse_group};

/// Rows that use every parameter encoding and a trailer, so the input reaches every branch of the parameter reader.
const ROWS: &str = r#"
origin = "example"

[[function]]
name = "A"
opcode = 0x1000
returns = "nothing"
source = "synthetic"
summary = "Made up."
params = [{ name = "axis", type = "text", encoding = "axis" }, { name = "v", type = "float" }]

[[function]]
name = "B"
opcode = 0x1001
returns = "nothing"
source = "synthetic"
summary = "Made up."
params = [{ name = "k", type = "int", encoding = "enum:kind" }, { name = "v", type = "float", optional = true }]

[[function]]
name = "C"
opcode = 0x1002
returns = "nothing"
source = "synthetic"
summary = "Made up."
trailer = ["format_vars", "int32"]
params = [{ name = "t", type = "text", encoding = "string" }]

[[block]]
code = 3
name = "E"
source = "synthetic"

[[block]]
code = 5
name = "F"
params = true
source = "synthetic"
"#;

/// Limits low enough that a hostile input costs little here.
const LIMITS: Limits = Limits {
    max_bytes: 1 << 16,
    max_nesting: 16,
    max_params: 16,
};

// The first byte picks the table: an even byte is the empty table, an odd one the rows above.
fuzz_target!(|data: &[u8]| {
    let Some((&pick, bytes)) = data.split_first() else {
        return;
    };
    let table = if pick % 2 == 0 {
        FunctionTable::empty()
    } else {
        let group = parse_group("fuzz", ROWS).expect("the rows read");
        FunctionTable::from_catalogue(&Catalogue::from_groups(vec![group])).expect("a table")
    };
    match decode_with(bytes, &table, &LIMITS) {
        Ok(decoded) => {
            // Every statement is one of the counted ones or one the walk left out; the counts never exceed the
            // bytes, since a statement is at least four bytes and a raw argument or token is one piece.
            assert!(decoded.report.statements <= bytes.len() / 4 + 1);
            assert!(decoded.report.raw_statements <= decoded.report.statements);
        }
        Err(error) => {
            assert!(bytes.len() > LIMITS.max_bytes);
            let _ = error.to_string();
        }
    }
});
