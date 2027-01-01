// SPDX-License-Identifier: GPL-3.0-only

//! The run log of the engine. It has the form and the folder of the other programs of the project,
//! so `raul logs` reads it, and a launcher that logs too hands its run down: both are one run then.
//!
//! Only this crate starts the log. Every other crate of the engine writes with the `tracing`
//! macros.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use nvdiag_log::{Config, Redactor};
use nvplay_contract::invoke::Invocation;
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::Verb;
use tracing::level_filters::LevelFilter;

pub use nvdiag_log::Session;

/// The variable that says how much of the log also goes to standard error. The other programs have
/// the same one.
const LEVEL: &str = "NVMOD_LOG";

/// Starts the run log for a command line, or joins the run of the launcher. The caller ends it with
/// [`Session::finish`]. A panic of the program ends up in it.
///
/// `describe` leaves no log, because a launcher asks that before everything else, and neither does
/// a command line that is none, which is `None` here.
#[must_use]
pub fn start(invocation: Option<&Invocation>) -> Session {
    let (verb, plan) = match invocation {
        Some(Invocation::Check { plan }) => (Some(Verb::Check), Some(plan)),
        Some(Invocation::Play { plan, .. }) => (Some(Verb::Play), Some(plan)),
        Some(Invocation::Scene { .. }) => (Some(Verb::Scene), None),
        Some(Invocation::Describe) | None => (None, None),
    };
    let level = std::env::var(LEVEL).ok().and_then(|word| word.parse().ok());
    let mut redactor = Redactor::new().with_home();
    if let Some(plan) = plan.and_then(|file| read(file)) {
        redactor = with_folders(redactor, &plan);
    }
    Session::start(Config {
        op: verb.map_or("nvengine", Verb::as_str).to_owned(),
        version: include_str!("../../nvengine/version.txt")
            .trim_ascii()
            .to_owned(),
        state_dir: None,
        redactor,
        stderr_level: level.unwrap_or(LevelFilter::WARN),
        write_file: verb.is_some(),
    })
}

/// The plan, when it can be read. The verb reads it again and says what is wrong with it.
fn read(file: &Path) -> Option<LaunchPlan> {
    LaunchPlan::from_json(&fs::read_to_string(file).ok()?).ok()
}

/// Gives a name to the folders of the plan. The log would have `<path>` for them otherwise, and
/// nobody could tell which one a line is about.
fn with_folders(redactor: Redactor, plan: &LaunchPlan) -> Redactor {
    fn parent(path: &String) -> Option<&Path> {
        Path::new(path).parent()
    }
    let mut data = plan.data_folders.iter();
    // The first data folder is `Data` in the folder of the game.
    let game = data.next().and_then(parent);
    let mods: BTreeSet<&Path> = data.filter_map(parent).collect();
    let inis: BTreeSet<&Path> = plan.inis.iter().filter_map(parent).collect();
    let named = [
        (Path::new(&plan.saves_folder), "$SAVES"),
        (Path::new(&plan.overwrite_folder), "$OVERWRITE"),
    ];
    let named = game.map(|game| (game, "$GAME")).into_iter().chain(named);
    let named = named
        .chain(mods.into_iter().map(|folder| (folder, "$MODS")))
        .chain(inis.into_iter().map(|folder| (folder, "$INI")));
    named.fold(redactor, |redactor, (folder, name)| {
        redactor.with_folder(folder, name)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folders_of_the_plan_have_a_name_in_the_log() {
        let path = |path: &str| path.to_owned();
        let plan = LaunchPlan {
            data_folders: vec![
                path("/s/game/Data"),
                path("/s/instance/mods/Better Roads"),
                path("/s/instance/mods/Doors"),
            ],
            inis: vec![path("/s/profile/made-up.ini")],
            saves_folder: path("/s/profile/saves"),
            overwrite_folder: path("/s/instance/overwrite"),
            ..LaunchPlan::default()
        };
        let redactor = with_folders(Redactor::new(), &plan);
        for (text, hidden) in [
            ("/s/game/Data/a.esm", "$GAME/Data/a.esm"),
            ("/s/instance/mods/Better Roads", "$MODS/Better Roads"),
            ("/s/profile/saves/one", "$SAVES/one"),
            ("/s/instance/overwrite/x", "$OVERWRITE/x"),
            ("/s/profile/made-up.ini", "$INI/made-up.ini"),
            ("/s/other", "<path>"),
        ] {
            assert_eq!(redactor.apply(text), hidden);
        }
    }

    #[test]
    fn an_empty_plan_names_no_folder() {
        let redactor = with_folders(Redactor::new(), &LaunchPlan::default());
        assert_eq!(redactor.apply("in /s/game"), "in <path>");
    }
}
