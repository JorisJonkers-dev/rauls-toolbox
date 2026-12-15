// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

use nvdata_testkit::{covers, ids};

use super::*;
use crate::unit::VarType;

fn vars(names: &[(u32, &str)]) -> Vec<VarDecl> {
    names
        .iter()
        .map(|(index, name)| VarDecl {
            index: *index,
            name: (*name).to_owned(),
            ty: VarType::Integer,
        })
        .collect()
}

fn def(plugin: usize, sig: [u8; 4]) -> FormDef<u32> {
    FormDef {
        plugin,
        sig,
        script: None,
        base: None,
        template: None,
        template_script: false,
    }
}

// Plugin 0 is a master, plugin 1 depends on it, plugin 2 depends on both, plugin 3 on nothing.
fn index() -> ScriptIndex<u32> {
    ScriptIndex::new(vec![vec![], vec![0], vec![1, 0, 1], vec![]])
}

#[test]
fn a_form_runs_its_own_script_and_a_placed_reference_runs_its_base_forms() {
    covers(&[ids::formats::script_bytecode::REMOTE_SCRIPT_INDEX]);
    let mut index = index();
    index.add_def(
        10,
        FormDef {
            script: Some(100),
            ..def(0, *b"QUST")
        },
    );
    index.add_def(
        20,
        FormDef {
            script: Some(200),
            ..def(0, *b"ACTI")
        },
    );
    index.add_def(
        30,
        FormDef {
            base: Some(20),
            ..def(0, *b"REFR")
        },
    );
    index.add_def(
        31,
        FormDef {
            script: Some(300),
            base: Some(20),
            ..def(0, *b"REFR")
        },
    );
    assert_eq!(index.script_of(10, Viewer::LoadOrder), Some(100));
    assert_eq!(index.script_of(30, Viewer::LoadOrder), Some(200));
    assert_eq!(
        index.script_of(31, Viewer::LoadOrder),
        Some(300),
        "its own script wins over its base's"
    );
    assert_eq!(index.script_of(99, Viewer::LoadOrder), None);
    assert_eq!(
        index.script_of(30, Viewer::Plugin(3)),
        None,
        "plugin 3 sees nothing of plugin 0"
    );
}

#[test]
fn the_last_definition_a_viewer_sees_wins() {
    covers(&[ids::formats::script_bytecode::REMOTE_SCRIPT_INDEX]);
    let mut index = index();
    index.add_def(
        10,
        FormDef {
            script: Some(100),
            ..def(0, *b"QUST")
        },
    );
    index.add_def(
        10,
        FormDef {
            script: Some(101),
            ..def(1, *b"QUST")
        },
    );
    index.add_def(
        10,
        FormDef {
            script: Some(102),
            ..def(3, *b"QUST")
        },
    );
    assert_eq!(index.script_of(10, Viewer::LoadOrder), Some(102));
    assert_eq!(index.script_of(10, Viewer::Plugin(1)), Some(101));
    assert_eq!(index.script_of(10, Viewer::Plugin(0)), Some(100));
    assert_eq!(
        index.script_of(10, Viewer::Plugin(2)),
        Some(101),
        "plugin 2 sees 1 and 0, not 3"
    );
    assert_eq!(index.script_of(10, Viewer::Plugin(3)), Some(102));
    assert_eq!(
        index.script_of(10, Viewer::Plugin(9)),
        None,
        "a plugin that is not in the list sees only itself"
    );
}

#[test]
fn variables_are_the_definition_the_viewer_sees_and_remote_var_finds_one_by_index() {
    covers(&[ids::formats::script_bytecode::REMOTE_SCRIPT_INDEX]);
    let mut index = index();
    index.add_def(
        10,
        FormDef {
            script: Some(100),
            ..def(0, *b"QUST")
        },
    );
    index.add_script(100, 0, vars(&[(1, "first"), (2, "second")]));
    index.add_script(100, 1, vars(&[(1, "renamed")]));
    assert_eq!(
        index.variables(100, Viewer::LoadOrder).map(<[_]>::len),
        Some(1)
    );
    assert_eq!(
        index.variables(100, Viewer::Plugin(0)).map(<[_]>::len),
        Some(2)
    );
    assert_eq!(index.variables(100, Viewer::Plugin(3)), None);
    assert_eq!(index.variables(5, Viewer::LoadOrder), None);
    assert_eq!(
        index
            .remote_var(10, 2, Viewer::Plugin(0))
            .map(|v| v.name.as_str()),
        Some("second")
    );
    assert_eq!(index.remote_var(10, 2, Viewer::LoadOrder), None);
    assert_eq!(
        index
            .remote_var(10, 1, Viewer::LoadOrder)
            .map(|v| v.name.as_str()),
        Some("renamed")
    );
    assert_eq!(index.remote_var(11, 1, Viewer::LoadOrder), None);
}

#[test]
fn an_actor_takes_its_templates_script_only_when_the_flag_says_so() {
    covers(&[ids::formats::script_bytecode::REMOTE_SCRIPT_INDEX]);
    let mut index = index();
    index.add_def(
        1,
        FormDef {
            script: Some(11),
            ..def(0, *b"NPC_")
        },
    );
    index.add_def(
        2,
        FormDef {
            script: Some(12),
            template: Some(1),
            template_script: true,
            ..def(0, *b"NPC_")
        },
    );
    index.add_def(
        3,
        FormDef {
            script: Some(13),
            template: Some(1),
            template_script: false,
            ..def(0, *b"CREA")
        },
    );
    index.add_def(
        4,
        FormDef {
            script: Some(14),
            template: Some(2),
            template_script: true,
            ..def(0, *b"CREA")
        },
    );
    assert_eq!(index.script_of(1, Viewer::LoadOrder), Some(11));
    assert_eq!(
        index.script_of(2, Viewer::LoadOrder),
        Some(11),
        "taken from the template"
    );
    assert_eq!(
        index.script_of(3, Viewer::LoadOrder),
        Some(13),
        "flag off: its own"
    );
    assert_eq!(
        index.script_of(4, Viewer::LoadOrder),
        Some(11),
        "a chain of templates"
    );
    // A placed reference of an actor goes through the actor's rules.
    index.add_def(
        5,
        FormDef {
            base: Some(2),
            ..def(0, *b"ACHR")
        },
    );
    assert_eq!(index.script_of(5, Viewer::LoadOrder), Some(11));
}

#[test]
fn a_template_that_is_not_an_actor_ends_the_chain_at_the_actors_own_script() {
    let mut index = index();
    index.add_def(
        1,
        FormDef {
            script: Some(11),
            ..def(0, *b"ACTI")
        },
    );
    index.add_def(
        2,
        FormDef {
            script: Some(12),
            template: Some(1),
            template_script: true,
            ..def(0, *b"NPC_")
        },
    );
    assert_eq!(index.script_of(2, Viewer::LoadOrder), Some(12));
    // A template that is not defined at all.
    index.add_def(
        3,
        FormDef {
            script: Some(13),
            template: Some(77),
            template_script: true,
            ..def(0, *b"NPC_")
        },
    );
    assert_eq!(index.script_of(3, Viewer::LoadOrder), Some(13));
}

#[test]
fn a_cycle_of_templates_ends_at_the_depth_limit() {
    covers(&[ids::formats::script_bytecode::REMOTE_SCRIPT_INDEX]);
    let mut index = index();
    index.add_def(
        1,
        FormDef {
            script: Some(11),
            template: Some(2),
            template_script: true,
            ..def(0, *b"NPC_")
        },
    );
    index.add_def(
        2,
        FormDef {
            script: Some(12),
            template: Some(1),
            template_script: true,
            ..def(0, *b"NPC_")
        },
    );
    // Neither is the end of the chain: the walk stops and gives the script of the form it started from.
    assert_eq!(index.script_of(1, Viewer::LoadOrder), Some(11));
    assert_eq!(index.script_of(2, Viewer::LoadOrder), Some(12));
    assert_eq!(MAX_TEMPLATE_DEPTH, 16);
}

#[test]
fn a_reference_whose_base_is_an_actor_with_a_template_script_takes_the_templates() {
    let mut index = index();
    index.add_def(
        1,
        FormDef {
            script: Some(11),
            ..def(0, *b"NPC_")
        },
    );
    index.add_def(
        2,
        FormDef {
            template: Some(1),
            template_script: true,
            ..def(0, *b"NPC_")
        },
    );
    index.add_def(
        3,
        FormDef {
            base: Some(2),
            ..def(0, *b"ACHR")
        },
    );
    assert_eq!(index.script_of(3, Viewer::LoadOrder), Some(11));
    // A reference whose base is not defined has no script.
    index.add_def(
        4,
        FormDef {
            base: Some(88),
            ..def(0, *b"REFR")
        },
    );
    assert_eq!(index.script_of(4, Viewer::LoadOrder), None);
}

#[test]
fn a_definition_maps_to_another_id_type_and_drops_an_id_that_does_not_map() {
    let def = FormDef {
        script: Some(1_u32),
        base: Some(2),
        template: Some(3),
        template_script: true,
        ..def(4, *b"NPC_")
    };
    let mapped = def.map(|id| (id != 2).then(|| u64::from(id) + 100));
    assert_eq!(mapped.script, Some(101));
    assert_eq!(mapped.base, None);
    assert_eq!(mapped.template, Some(103));
    assert_eq!(mapped.plugin, 4);
    assert_eq!(mapped.sig, *b"NPC_");
    assert!(mapped.template_script);
}
