// SPDX-License-Identifier: GPL-3.0-only

//! Every creature of the plugins, and whether the files are there from which the engine puts them together.
//!
//! A creature is whole when it has everything that its record names, and a movement to stand. Whether there is one to walk is
//! counted beside that, because a gun on a wall needs none.

use nvdata_testkit::game_data::Table;
use nvengine_actors::{Does, PersonFiles, Way, files_of};
use nvsim_actors::forms::looks::CreatureLook;
use nvsim_core::Forms;

use super::people::{Files, Found, NAMED, NO_NAME, NONE_NAMED, skeleton};
use super::{CREATURE_ROWS, Part};

/// Counts all of them.
pub fn creatures(part: &Part, forms: Forms<'_>, files: &mut Files<'_>, table: &mut Table) {
    for id in CreatureLook::all(forms) {
        let luck = id.as_u64();
        let look = CreatureLook::of(forms, id, luck).expect("it is a creature");
        let found = match files_of(forms, &part.source, id, luck) {
            Some(all) => creature(files, &all, &look),
            None if look.skeleton.is_none() => vec![("skeleton", Err(NONE_NAMED))],
            None => vec![("skeleton", Err("what is named is no skeleton"))],
        };
        let is_whole = found.iter().all(|(_, found)| found.is_ok());
        let whole = if is_whole {
            "whole"
        } else {
            "something is missing"
        };
        let mut add = |what, how, is_fine| {
            table.add(
                part.root,
                [CREATURE_ROWS, what, how, is_fine],
                "creatures",
                1,
            );
        };
        add("all of them", whole, "");
        for (what, found) in found {
            let (Ok(how) | Err(how)) = found;
            add(what, how, if found.is_ok() { "" } else { "missing" });
        }
    }
}

fn creature(
    files: &mut Files<'_>,
    all: &PersonFiles,
    look: &CreatureLook,
) -> Vec<(&'static str, Found)> {
    let has = |does| all.moves.animations.contains_key(&does);
    let goes = [Does::Walks(Way::Ahead), Does::Runs(Way::Ahead)];
    let goes = if goes.into_iter().any(has) {
        NAMED
    } else {
        "it stands while it goes"
    };
    vec![
        ("skeleton", skeleton(files, all)),
        (
            "a movement to stand",
            has(Does::Stands).then_some(NAMED).ok_or(NO_NAME),
        ),
        ("a movement to walk or to run", Ok(goes)),
        ("models", models(files, look)),
        ("bones", files.bones(all)),
    ]
}

/// All that the record names, also what the engine leaves out because it is not there.
fn models(files: &mut Files<'_>, look: &CreatureLook) -> Found {
    if look.models.is_empty() {
        return Err(NONE_NAMED);
    }
    for path in &look.models {
        files.model(path)?;
    }
    Ok(NAMED)
}
