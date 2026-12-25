// SPDX-License-Identifier: GPL-3.0-only

//! The shipped rows and the bodies of this crate, joined through the public API.

use nvdata_script::Catalogue;
use nvsim_core::{Origin, SystemId};
use nvsim_script::capabilities::WITH_A_TRAIT;
use nvsim_script::{BindProblem, CallError, FunctionTable, Recording, Value, functions};

fn table() -> FunctionTable {
    let catalogue = Catalogue::builtin().expect("the catalogue reads");
    let mut table = FunctionTable::new(catalogue, &WITH_A_TRAIT);
    functions::register(&mut table);
    table
}

fn recording() -> Recording {
    Recording::new(Origin::System(SystemId("a test")))
}

#[test]
fn the_synthetic_function_runs_through_the_table() {
    let mut asked = recording();
    assert_eq!(
        table().call(
            &mut asked.ctx(),
            "ExampleAdd",
            &[Value::Int(40), Value::Int(2)]
        ),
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
    let mut asked = recording();
    assert_eq!(
        table.call(&mut asked.ctx(), "ExampleClientBeep", &[]),
        Err(CallError::NoBody("ExampleClientBeep".to_owned()))
    );
}

#[test]
fn a_row_from_documentation_has_no_body_and_is_no_problem() {
    // The rows of the extenders are rows only. The table does not count one as built, does not report it, and
    // says so when a script calls it.
    let table = table();
    let row = table
        .catalogue()
        .by_name("ListGetCount")
        .expect("a row from documentation");
    assert!(!row.built);
    assert!(!table.is_built("ListGetCount"));
    assert!(
        !table
            .problems()
            .contains(&BindProblem::RowWithoutBody("ListGetCount".to_owned()))
    );
    let mut asked = recording();
    assert_eq!(
        table.call(&mut asked.ctx(), "ListGetCount", &[]),
        Err(CallError::NoBody("ListGetCount".to_owned()))
    );
}
