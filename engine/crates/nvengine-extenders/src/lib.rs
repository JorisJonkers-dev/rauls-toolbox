// SPDX-License-Identifier: GPL-3.0-only

//! Script function bodies that need the client, and the plugin that builds the function table.
//!
//! A script extender's documented functions are more rows of the one function catalogue
//! (`nvdata-script`). A body that is pure simulation lives in the `nvsim` crate of its domain.
//! A body that needs the client (UI, input, sound, rendering) lives here, in
//! `src/functions/<group>.rs`. It gets the capabilities that its row names in `needs`, and nothing
//! else of the engine. No DLL is ever loaded.
//!
//! [`ExtenderPlugins`] is this crate's one plugin group. It puts two resources into the app:
//! [`ScriptFunctions`], the table with every body bound, and [`BindingProblems`], the rows and
//! bodies that did not match.

#![forbid(unsafe_code)]

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder};
use bevy::ecs::resource::Resource;
use nvdata_script::Catalogue;
use nvsim_script::capabilities::WITH_A_TRAIT;
use nvsim_script::{BindProblem, FunctionTable};

/// The client-side bodies: one module per file of `src/functions/`.
pub mod functions {
    include!(concat!(env!("OUT_DIR"), "/functions.rs"));
}

/// The function table of the running engine: every row, with every body bound.
#[derive(Resource, Debug, Clone)]
// state: presentation
pub struct ScriptFunctions(pub FunctionTable);

/// What did not match when the table was built: a row or a body without the other, or a row that
/// needs a capability which the engine does not offer. Empty in a correct build.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
// state: presentation
pub struct BindingProblems(pub Vec<BindProblem>);

/// The complete table: the built-in catalogue, the simulation's bodies, then the client's. The
/// engine offers every capability that has a trait: their bridges write into the event log.
///
/// # Errors
///
/// Returns the catalogue's error when a group file cannot be read.
pub fn build_table() -> Result<FunctionTable, nvdata_script::ParseError> {
    let mut table = FunctionTable::new(Catalogue::builtin()?, &WITH_A_TRAIT);
    nvsim_script::functions::register(&mut table);
    nvsim_items::functions::register(&mut table);
    nvsim_light::functions::register(&mut table);
    nvsim_quests::functions::register(&mut table);
    nvsim_weather::functions::register(&mut table);
    functions::register(&mut table);
    Ok(table)
}

/// Builds the function table when the app is built.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScriptFunctionsPlugin;

impl Plugin for ScriptFunctionsPlugin {
    fn build(&self, app: &mut App) {
        // The catalogue is compiled in and checked by its own tests, so it reads. If it does
        // not, the engine starts with an empty table rather than not at all, and says why.
        let (table, mut problems) = match build_table() {
            Ok(table) => (table, Vec::new()),
            Err(error) => (
                FunctionTable::new(Catalogue::default(), &WITH_A_TRAIT),
                vec![BindProblem::RowWithoutBody(error.to_string())],
            ),
        };
        problems.extend(table.problems());
        app.insert_resource(ScriptFunctions(table))
            .insert_resource(BindingProblems(problems));
    }
}

/// The plugin group of this crate. `nvengine-app` lists it.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExtenderPlugins;

impl PluginGroup for ExtenderPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(ScriptFunctionsPlugin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_complete_table_binds_every_row_and_every_body() {
        let table = build_table().expect("the catalogue reads");
        assert_eq!(table.problems(), []);
    }

    #[test]
    fn the_plugin_group_puts_the_table_and_an_empty_problem_list_into_the_app() {
        let mut app = App::new();
        app.add_plugins(ExtenderPlugins);
        app.update();
        assert_eq!(
            app.world().resource::<BindingProblems>(),
            &BindingProblems::default()
        );
        assert!(
            app.world()
                .resource::<ScriptFunctions>()
                .0
                .has_body("ExampleClientBeep")
        );
    }
}
