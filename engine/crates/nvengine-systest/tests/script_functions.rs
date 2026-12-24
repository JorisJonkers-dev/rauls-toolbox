// SPDX-License-Identifier: GPL-3.0-only

//! Joins `nvdata-script` (rows), `nvsim-script` (table and simulation bodies),
//! `nvengine-extenders` (client bodies) and `nvengine-app` (wiring). No lower level can show
//! that the engine's own plugin list ends with a table in which every row that says it is built has its body,
//! and no other row has one. The functions called here are synthetic examples.

use bevy::app::App;
use nvengine_app::EnginePlugins;
use nvengine_extenders::{BindingProblems, ClientHost, ScriptFunctions};
use nvsim_script::{CallError, RecordingHost, Value};

fn engine() -> App {
    let mut app = App::new();
    app.add_plugins(EnginePlugins);
    app.update();
    app
}

#[test]
fn the_engine_starts_with_every_row_bound_to_a_body() {
    // "Every row" means every row that says `built`. A row from documentation says nothing and has no body;
    // the next test holds the two apart.
    let app = engine();
    assert_eq!(app.world().resource::<BindingProblems>().0, []);
}

#[test]
fn no_row_counts_as_built_without_a_body_in_the_engine() {
    let app = engine();
    let table = &app.world().resource::<ScriptFunctions>().0;
    let mut built = 0;
    let mut documented_only = 0;
    for row in table.catalogue().functions() {
        // The word of the row and the bodies of every crate of the engine agree, row by row.
        assert_eq!(
            row.built,
            table.has_body(&row.name),
            "`{}` says built = {} and the engine disagrees",
            row.name,
            row.built
        );
        assert_eq!(table.is_built(&row.name), row.built, "{}", row.name);
        if row.built {
            built += 1;
        } else {
            documented_only += 1;
        }
    }
    // Today the bodies are the two synthetic examples, and the rows of the game and the extenders are rows only.
    assert_eq!(built, 2);
    assert!(documented_only >= 150, "{documented_only}");
}

#[test]
fn a_documented_function_without_a_body_says_so_when_it_is_called() {
    let app = engine();
    let table = &app.world().resource::<ScriptFunctions>().0;
    let mut host = ClientHost::default();
    for name in ["ListGetCount", "dk", "GetNVSEVersion"] {
        let row = table.catalogue().by_name(name).expect("the row");
        assert_eq!(
            table.call(&mut host, name, &[]),
            Err(CallError::NoBody(row.name.clone())),
            "{name}"
        );
    }
}

#[test]
fn a_simulation_body_and_a_client_body_run_through_the_engine_table() {
    let app = engine();
    let table = &app.world().resource::<ScriptFunctions>().0;
    let mut host = ClientHost::default();
    assert_eq!(
        table.call(&mut host, "ExampleAdd", &[Value::Int(1), Value::Int(2)]),
        Ok(Value::Int(3))
    );
    assert_eq!(
        table.call(&mut host, "ExampleClientBeep", &[]),
        Ok(Value::Int(1))
    );
    assert_eq!(
        table.call(&mut host, "exampleclientbeep", &[Value::Int(2)]),
        Ok(Value::Int(3))
    );
    assert_eq!(host.example.beeps, 3);
}

#[test]
fn a_client_body_says_so_when_the_host_has_no_client() {
    let app = engine();
    let table = &app.world().resource::<ScriptFunctions>().0;
    let mut headless = RecordingHost::default();
    assert_eq!(
        table.call(&mut headless, "ExampleClientBeep", &[]),
        Err(CallError::HostLacks("client"))
    );
}
