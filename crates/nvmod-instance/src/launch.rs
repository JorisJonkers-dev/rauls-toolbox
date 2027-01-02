// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-instance
//! The launch plan of the vanilla engine with the script extender: what a person or a launcher would run to start the game
//! from an Instance's base copy, per platform. It is a description; nothing here starts a program.
//!
//! On Linux the Windows game runs under Proton, so the entry invokes Proton. On Windows the entry invokes the
//! game executable directly. The script extender starts through its loader when the base copy has it; otherwise the plan
//! falls back to the program of the game and says that no plugin of the extender will load. Native nv-rs launch is not
//! part of this plan (docs/DECISIONS.md).
//!
//! The common patcher of Fallout 3 makes a program that starts FOSE by itself, and says that the loader is not needed then
//! `[documented]` <https://fose.silverlock.org>. The loader knows the program by its checksum, which a patch changes, so
//! the plan starts a patched program of Fallout 3 itself.
//!
//! A loader without the library beside it has nothing to load `[hypothesis]`, so the plan does not count on it.

use crate::{NvmodInstance, find_ci, patched_by};
use nvmod_core::games::{ExtenderFiles, values};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

/// The Proton program named in the plan when none is given.
pub const DEFAULT_PROTON: &str = "proton";

/// One way to start the game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LaunchEntry {
    /// `linux` or `windows`.
    pub platform: String,
    /// The program to run.
    pub program: String,
    /// Its arguments.
    pub args: Vec<String>,
    /// Environment variables to set.
    pub env: BTreeMap<String, String>,
    /// The folder to run in.
    pub working_dir: String,
}

/// How the game is started from an Instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LaunchPlan {
    /// The name of the path: `vanilla+xnvse`, or `vanilla+fose` for Fallout 3.
    pub path: String,
    /// Whether the plan starts the script extender.
    pub extender: bool,
    /// What the plan does, and what it cannot do.
    pub note: String,
    /// One entry per platform.
    pub entries: Vec<LaunchEntry>,
    /// Where native nv-rs launch stands.
    pub nv_rs: String,
}

/// The plan for `instance`. `proton` is the Proton program to name on Linux ([`DEFAULT_PROTON`] when `None`).
#[must_use]
pub fn launch_plan(instance: &NvmodInstance, proton: Option<&str>) -> LaunchPlan {
    let base = &instance.config.base;
    let game = values(instance.config.game);
    let own = &game.extender;
    let by_itself = patched_by(game, base);
    let files = game.extender_files(|name| find_ci(base, name).is_some());
    let loader = if by_itself.is_none() && files == ExtenderFiles::Whole {
        find_ci(base, own.loader)
    } else {
        None
    };
    let extender = by_itself.is_some() || loader.is_some();
    let exe = loader
        .or_else(|| find_ci(base, game.program()))
        .unwrap_or_else(|| base.join(game.program()));
    let show = |p: &Path| p.display().to_string();
    let dir = show(base);
    let env = BTreeMap::from([(
        "STEAM_COMPAT_DATA_PATH".to_owned(),
        show(&instance.root.join("compatdata")),
    )]);
    let (name, loader, plugins) = (own.name, own.loader, own.plugins);
    let note = if let Some(patcher) = by_itself {
        format!(
            "vanilla plus {name}: the {patcher} was used on the game, whose program starts {name} by itself, so {plugins} plugins load"
        )
    } else if extender {
        format!("vanilla plus {name}: the game starts through {loader}, so {plugins} plugins load")
    } else if files == ExtenderFiles::LoaderAlone {
        format!(
            "vanilla: the base copy has {loader} without {}, so the game starts without {name} and no {plugins} plugin loads. Put the files of {name} into the base copy again",
            own.library
        )
    } else {
        format!(
            "vanilla: the base copy has no {loader}, so the game starts without {name} and no {plugins} plugin loads"
        )
    };
    LaunchPlan {
        path: format!("vanilla+{}", name.to_ascii_lowercase()),
        extender,
        note,
        entries: vec![
            LaunchEntry {
                platform: "linux".to_owned(),
                program: proton.unwrap_or(DEFAULT_PROTON).to_owned(),
                args: vec!["run".to_owned(), show(&exe)],
                env,
                working_dir: dir.clone(),
            },
            LaunchEntry {
                platform: "windows".to_owned(),
                program: show(&exe),
                args: Vec::new(),
                env: BTreeMap::new(),
                working_dir: dir,
            },
        ],
        nv_rs: "`raul play --engine nv-rs` starts the installed nv-viewer from a run folder with the prepared Data folder; this plan is the one of the original engine".to_owned(),
    }
}

impl LaunchPlan {
    /// The plan as text for people.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut lines = vec![format!("launch plan ({}): {}", self.path, self.note)];
        for e in &self.entries {
            let mut parts: Vec<String> = e.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
            parts.push(e.program.clone());
            parts.extend(e.args.iter().cloned());
            lines.push(format!("  {}: {}", e.platform, parts.join(" ")));
        }
        lines.push(format!("  nv-rs: {}", self.nv_rs));
        lines.join("\n") + "\n"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;
    use nvmod_core::Game;
    use nvmod_testkit::BaseBuilder;

    /// The plan for the copy that `builder` writes, and the file name of the program in it.
    fn plan(builder: &BaseBuilder) -> (LaunchPlan, String) {
        let (base, scratch) = (TempDir::new("launch-base"), TempDir::new("launch"));
        builder.write(base.path());
        let instance = NvmodInstance::create(&scratch.path().join("i"), base.path()).unwrap();
        let plan = launch_plan(&instance, None);
        let program = Path::new(&plan.entries[1].program);
        let name = program.file_name().unwrap().to_string_lossy().into_owned();
        (plan, name)
    }

    #[test]
    fn each_game_starts_through_the_loader_of_its_own_extender_when_it_is_there() {
        for (game, program, loader, path) in [
            (
                Game::NewVegas,
                "FalloutNV.exe",
                "nvse_loader.exe",
                "vanilla+xnvse",
            ),
            (
                Game::Fallout3,
                "Fallout3.exe",
                "fose_loader.exe",
                "vanilla+fose",
            ),
        ] {
            let copy = BaseBuilder::steam().of(game);
            let (bare, started) = plan(&copy);
            assert_eq!((started.as_str(), bare.extender), (program, false));
            assert!(bare.note.contains(loader), "{}", bare.note);
            let (with, started) = plan(&copy.with_extender());
            assert_eq!((started.as_str(), with.extender), (loader, true));
            assert_eq!((bare.path.as_str(), with.path.as_str()), (path, path));
        }
    }

    #[test]
    fn a_loader_without_its_library_starts_nothing_and_the_plan_says_what_is_missing() {
        for game in Game::ALL {
            let (base, scratch) = (TempDir::new("launch-base"), TempDir::new("launch"));
            let builder = BaseBuilder::steam().of(game).with_extender();
            builder.write(base.path());
            let own = values(game);
            std::fs::remove_file(base.path().join(own.extender.library)).unwrap();
            let instance = NvmodInstance::create(&scratch.path().join("i"), base.path()).unwrap();
            let plan = launch_plan(&instance, None);
            assert!(!plan.extender);
            assert!(plan.entries[1].program.ends_with(own.program()), "{plan:?}");
            for name in [own.extender.loader, own.extender.library] {
                assert!(plan.note.contains(name), "{}", plan.note);
            }
        }
    }

    #[test]
    fn a_patched_program_of_fallout_3_starts_its_extender_by_itself() {
        let patched = BaseBuilder::steam().of(Game::Fallout3);
        let patched = patched.patched_4gb().with_backup();
        // Without the library there is nothing that the program could start.
        assert!(!plan(&patched.clone()).0.extender);
        let (plan, started) = plan(&patched.with_extender());
        assert_eq!((started.as_str(), plan.extender), ("Fallout3.exe", true));
        assert!(plan.note.contains("Anniversary Patcher"), "{}", plan.note);
        // A store that repaired the game put the old program back.
        let repaired = BaseBuilder::steam().of(Game::Fallout3);
        let repaired = repaired.with_backup().with_extender();
        assert_eq!(self::plan(&repaired).1, "fose_loader.exe");
    }

    #[test]
    fn a_patched_program_of_new_vegas_still_starts_through_the_loader() {
        let patched = BaseBuilder::steam().patched_4gb().with_backup();
        assert_eq!(plan(&patched.with_extender()).1, "nvse_loader.exe");
    }
}
