// SPDX-License-Identifier: GPL-3.0-only

//! The shipped rows and the bodies of this crate, joined through the public API.

use nvdata_script::Catalogue;
use nvsim_script::{BindProblem, CallError, FunctionTable, RecordingHost, Value, functions};

fn table() -> FunctionTable {
    let mut table = FunctionTable::new(Catalogue::builtin().expect("the catalogue reads"));
    functions::register(&mut table);
    table
}

#[test]
fn the_synthetic_function_runs_through_the_table() {
    let mut host = RecordingHost::default();
    assert_eq!(
        table().call(&mut host, "ExampleAdd", &[Value::Int(40), Value::Int(2)]),
        Ok(Value::Int(42))
    );
}

#[test]
fn this_crate_registers_no_body_that_lacks_a_row() {
    let problems = table().problems();
    assert!(
        problems
            .iter()
            .all(|problem| matches!(problem, BindProblem::RowWithoutBody(_))),
        "{problems:?}"
    );
}

#[test]
fn a_row_whose_body_lives_in_the_engine_is_reported_here_and_cannot_run_headless() {
    // `ExampleClientBeep` has its body in nvengine-extenders. Without the engine the table
    // says so, instead of failing somewhere inside a script.
    let table = table();
    assert!(
        table
            .problems()
            .contains(&BindProblem::RowWithoutBody("ExampleClientBeep".to_owned()))
    );
    let mut host = RecordingHost::default();
    assert_eq!(
        table.call(&mut host, "ExampleClientBeep", &[]),
        Err(CallError::NoBody("ExampleClientBeep".to_owned()))
    );
}
