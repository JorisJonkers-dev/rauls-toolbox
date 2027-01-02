// SPDX-License-Identifier: GPL-3.0-only

//! The engines Raul knows: where the program of each is, and what it says about itself.

use std::path::{Path, PathBuf};

use nvmod_api::target::Target;
use nvplay_contract::describe::Description;
use nvplay_contract::protocol::Verb;
use raul_engine::EngineAdapter;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::env::Env;

/// An engine, by the name a person types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum EngineName {
    /// The engine of this project.
    #[serde(rename = "nvengine")]
    NvEngine,
    /// The older engine of its own.
    NvRs,
    /// The game's own engine.
    Original,
}

impl EngineName {
    /// The engine that the file of an Instance names.
    pub(crate) const fn of(target: Target) -> Self {
        match target {
            Target::NvEngine => Self::NvEngine,
            Target::NvRs => Self::NvRs,
            Target::Vanilla => Self::Original,
        }
    }

    /// What the file of an Instance says for it.
    pub(crate) const fn target(self) -> Target {
        match self {
            Self::NvEngine => Target::NvEngine,
            Self::NvRs => Target::NvRs,
            Self::Original => Target::Vanilla,
        }
    }

    /// The word for it.
    pub(crate) const fn word(self) -> &'static str {
        self.target().engine()
    }
}

/// Why an engine that is a program of its own is not there, with the words for the player.
fn not_installed(engine: EngineName, looked: Option<&Path>) -> String {
    let place = looked.map_or_else(String::new, |at| {
        format!(" (a build of your own goes to {})", at.display())
    });
    match engine {
        EngineName::NvEngine => {
            format!("it is not installed; `raul engine install nvengine` downloads it{place}")
        }
        _ => "it is not installed".to_owned(),
    }
}

/// The program of the engine `name`, which is one of its own.
///
/// # Errors
///
/// Why there is none, in the words for the player.
pub(crate) fn program_of(env: &Env, name: EngineName) -> Result<PathBuf, String> {
    let Some(data) = &env.data else {
        return Err("this machine has no folder where Raul keeps the engines".to_owned());
    };
    if name == EngineName::NvRs {
        return raul_core::engine::nv_rs_program(data)?.ok_or_else(|| not_installed(name, None));
    }
    let program = raul_core::engine::nvengine_program(data);
    if program.is_file() {
        Ok(program)
    } else {
        Err(not_installed(name, Some(&program)))
    }
}

/// The engine program at `program`, and what it says about itself.
///
/// # Errors
///
/// Why it cannot be asked, in the words for the player.
pub(crate) fn ask(
    env: &Env,
    program: &Path,
) -> Result<(Box<dyn EngineAdapter>, Description), String> {
    let work = env.data.as_ref().map(|data| data.join("engines/work"));
    let work = work.ok_or("this machine has no folder where Raul keeps the engines")?;
    let engine = env
        .engines()
        .map_err(|refused| refused.summary)?
        .at(program, &work);
    let description = engine.describe().map_err(|error| error.to_string())?;
    Ok((engine, description))
}

/// Why the engine that `description` describes cannot play. None when it can.
pub(crate) fn cannot_play(name: EngineName, description: &Description) -> Option<String> {
    if description.verbs.contains(&Verb::Play) {
        return None;
    }
    Some(if name == EngineName::NvEngine {
        "it does not check yet that you own the game, and it starts no game without that".to_owned()
    } else {
        "it has no way to start the game yet".to_owned()
    })
}
