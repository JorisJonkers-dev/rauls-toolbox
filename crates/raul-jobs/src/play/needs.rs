// SPDX-License-Identifier: GPL-3.0-only

//! What a Profile needs before the game starts, besides its Mods: the game settings of Tale of Two Wastelands, and the
//! add-ons that Raul makes itself. Neither ever stops the start: what does not work is a warning. The rules are those of
//! `raul_core::game_ini::ttw` and `raul_drivers::addons`.

use std::path::Path;

use nvmod_api::run::{self, GameIni};
use raul_core::display::Refusal;
use raul_core::game_ini::ttw::{self, IniFile, TtwSettings};
use raul_core::game_settings::LineChange;

use crate::env::KnownInstance;

/// The Profile that is started, and what decides about its settings.
#[derive(Debug, Clone)]
pub(super) struct Settings {
    /// The Profile.
    pub profile: String,
    /// Whether the master of Tale of Two Wastelands is active and there.
    pub ttw: bool,
    /// Whether the game reads the INIs where the Profile is placed, and not where the launch plan says.
    pub place: bool,
}

/// What a start does about the settings.
enum Way {
    /// Nothing, for this reason, which matters only with Tale of Two Wastelands.
    Not(String),
    /// This.
    So(TtwSettings),
}

fn line(ttw: bool, change: &LineChange) -> String {
    if ttw {
        format!("for Tale of Two Wastelands: {change}")
    } else {
        format!("without Tale of Two Wastelands: {change}")
    }
}

impl Settings {
    /// What has to change in the file that `pick` takes of the places where the settings are.
    fn plan(
        &self,
        instance: &KnownInstance,
        pick: impl Fn(&GameIni) -> Option<std::path::PathBuf>,
    ) -> Result<Way, String> {
        if self.place && cfg!(windows) {
            return Ok(Way::Not(format!(
                "on Windows the game reads the settings in your own Documents, which Raul does not change. Set these in \
                 its Fallout.ini: {}",
                ttw::by_hand().join(", ")
            )));
        }
        let ini = run::game_ini(&instance.folder, &self.profile).map_err(|e| e.to_string())?;
        let missing = || {
            Way::Not("there is no Fallout.ini yet, which the first start makes. The next start sets them".to_owned())
        };
        // Without a prefix the Profile is not placed yet either.
        if self.place && ini.placed.is_none() {
            return Ok(missing());
        }
        let Some(file) = pick(&ini) else {
            return Ok(missing());
        };
        let file = IniFile {
            instance: &instance.folder,
            file: &file,
            defaults: ini.defaults.as_deref().filter(|_| self.place),
            kept: ini.kept.as_deref(),
        };
        match ttw::plan(&file, self.ttw) {
            Ok(settings) => Ok(Way::So(settings)),
            Err(Refusal::NoFile(_)) => Ok(missing()),
            Err(why) => Err(why.to_string()),
        }
    }

    /// The lines of the plan.
    pub fn lines(&self, instance: &KnownInstance) -> Vec<String> {
        // Before the start the settings are where the Profile keeps them, if it has them already.
        let way = self.plan(instance, |ini| {
            let kept = ini.kept.clone().filter(|kept| kept.is_file());
            kept.or_else(|| ini.placed.clone().filter(|_| self.place))
        });
        let not = |why: &str| {
            format!("note: the game settings that Tale of Two Wastelands needs are not set: {why}")
        };
        match way {
            Ok(Way::So(settings)) => {
                let lines = settings
                    .change
                    .lines()
                    .iter()
                    .map(|change| line(self.ttw, change));
                let own = settings.own.iter().map(|own| format!("note: {own}"));
                lines.chain(own).collect()
            }
            Ok(Way::Not(_)) if !self.ttw => Vec::new(),
            Ok(Way::Not(why)) | Err(why) => vec![not(&why)],
        }
    }

    /// Sets them, right before the start, when the Profile is where the game reads it. Gives the lines that changed.
    ///
    /// # Errors
    /// Why they are not set. Nothing was changed then.
    pub fn set(&self, instance: &KnownInstance) -> Result<Vec<String>, String> {
        let way = self.plan(instance, |ini| {
            if self.place {
                ini.placed.clone()
            } else {
                ini.kept.clone()
            }
        });
        let why = match way {
            Ok(Way::So(settings)) => match settings.change.write() {
                Ok(()) => {
                    let lines = settings.change.lines().iter();
                    return Ok(lines.map(|change| line(self.ttw, change)).collect());
                }
                Err(why) => why.to_string(),
            },
            // The plan said so already.
            Ok(Way::Not(_)) => return Ok(Vec::new()),
            Err(why) => why,
        };
        Err(format!(
            "the game settings that Tale of Two Wastelands needs were not looked at: {why}"
        ))
    }
}

/// What was done, and what did not work.
#[derive(Debug, Default)]
pub(super) struct Seen {
    /// What changed.
    pub done: Vec<String>,
    /// What to look at.
    pub warnings: Vec<String>,
}

/// The lines of the plan about the add-ons.
pub(super) fn addons_due(folder: &Path, profile: &str) -> Vec<String> {
    crate::tools::addons::due(folder, profile).unwrap_or_else(|why| {
        vec![format!(
            "note: the add-ons are not checked: {}",
            why.summary
        )]
    })
}

/// Brings the add-ons up to date.
pub(super) fn addons(folder: &Path, profile: &str) -> Seen {
    match crate::tools::addons::bring_up_to_date(folder, profile) {
        Ok((done, warnings)) => Seen { done, warnings },
        Err(why) => Seen {
            done: Vec::new(),
            warnings: vec![format!("the add-ons were not checked: {}", why.summary)],
        },
    }
}
