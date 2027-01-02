// SPDX-License-Identifier: GPL-3.0-only

//! `raul sort rules update` and `raul sort rules status`: the masterlist that this Raul pins for a game, that of the Instance.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;

use loot_api::api::{Masterlist, plain};
use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvmod_api::describe_open_error;
use nvmod_instance::{Game, NvmodInstance, is_new_vegas, new_vegas, values};
use raul_core::sort_rules::{self, Pinned, Record};
use raul_job::{ChangingEntry, Entry, Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::source::{Source, fail};
use super::{PAGE, hide_home};
use crate::env::Env;

/// What `sort rules update` and `sort rules status` are asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SortRulesIn {
    /// The name of the Instance whose game the rules are for. Without it, the current Instance; without any, New Vegas.
    pub instance: Option<String>,
}

/// `source` for the game of the Instance that `request` means. The current Instance may be broken, because the rules are
/// for every one on this machine; one that the player names has to say its game.
fn for_request(env: &Env, source: &Source, request: &SortRulesIn) -> Result<Source, Failure> {
    let folder = env
        .resolve_instance(request.instance.as_deref())
        .map(|instance| &instance.folder);
    let game = folder.and_then(|folder| {
        NvmodInstance::open_read_only(folder)
            .map(|opened| opened.config.game)
            .map_err(|error| Failure::refused(describe_open_error(folder, &error)))
    });
    match game {
        Err(failure) if request.instance.is_some() => Err(failure),
        game => Ok(source.for_game(game.unwrap_or(Game::NewVegas))),
    }
}

/// Which rules this machine has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct RulesStatus {
    /// The game that the rules are for. Left out for New Vegas.
    #[serde(default = "new_vegas", skip_serializing_if = "is_new_vegas")]
    pub game: Game,
    /// The version of the masterlist that this Raul pins.
    pub pinned: String,
    /// Whether that version is on this machine.
    pub stored: bool,
    /// The version of the last update. None before the first one, and after an update by an older Raul.
    pub version: Option<String>,
    /// How many whole days ago the last update was. None before the first one.
    pub updated_days_ago: Option<u64>,
    /// How many messages the rules held at the last update.
    pub messages: u64,
    /// How many of them were new.
    pub new_messages: u64,
    /// The Bash Tags that the pinned masterlist knows. Empty when it is not on this machine or cannot be read.
    pub bash_tags: Vec<String>,
}

impl RulesStatus {
    fn of(game: Game, pinned: &Pinned, record: Option<&Record>, now: u64) -> Self {
        Self {
            game,
            pinned: pinned.version.clone(),
            stored: pinned.file.is_some(),
            bash_tags: Vec::new(),
            version: record.and_then(|record| record.version.clone()),
            updated_days_ago: record.map(|record| record.days_ago(now)),
            messages: record.map_or(0, |record| record.messages),
            new_messages: record.map_or(0, |record| record.new_messages),
        }
    }

    /// The same with the Bash Tags that the masterlist `file` knows. The whole file is read for it.
    fn knowing(mut self, file: Option<&Path>) -> Self {
        if let Some(Ok(masterlist)) = file.map(Masterlist::from_file) {
            self.bash_tags = masterlist.bash_tags().to_vec();
        }
        self
    }

    /// Whether an update has nothing to do.
    fn is_current(&self) -> bool {
        self.stored && self.version.as_ref() == Some(&self.pinned)
    }

    fn text(&self) -> String {
        let rules = if is_new_vegas(&self.game) {
            "the rules".to_owned()
        } else {
            format!("the rules for {}", values(self.game).name)
        };
        let updated = match self.updated_days_ago {
            None => format!("{rules} were never updated on this machine"),
            Some(days) => format!(
                "{rules} were updated {} ago: {}, {} new",
                crate::instance::plural(days, "day"),
                crate::instance::plural(self.messages, "message"),
                self.new_messages
            ),
        };
        let pinned = &self.pinned;
        let version = if self.is_current() {
            format!("they are the version that this Raul pins, {pinned}")
        } else {
            format!("this Raul pins version {pinned}: `raul sort rules update` downloads it")
        };
        let mut text = format!("{updated}\n{version}");
        if !self.bash_tags.is_empty() {
            let tags = plain(&self.bash_tags.join(", "));
            let _ = write!(
                text,
                "\nthey know {} Bash Tags: {tags}",
                self.bash_tags.len()
            );
        }
        text
    }
}

/// The state of the rules at `now`, without their Bash Tags, and the pinned ones.
fn status_of(source: &Source, now: u64) -> Result<(RulesStatus, Pinned), Failure> {
    let pinned = sort_rules::pinned(&source.pin).map_err(|error| fail(&error))?;
    let game = source.pin.game;
    let record = sort_rules::read_record(source.data()?, game).map_err(Failure::failed)?;
    Ok((RulesStatus::of(game, &pinned, record.as_ref(), now), pinned))
}

/// The state of the rules now, with everything that they hold.
fn whole_status(source: &Source) -> Result<RulesStatus, Failure> {
    let (status, pinned) = status_of(source, source.now())?;
    Ok(status.knowing(pinned.file.as_deref()))
}

/// What an update would do: the version it found pinned, and whether it is here already.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct UpdatePlan {
    game: Game,
    version: String,
    current: bool,
}

fn plan(source: &Source) -> Result<Planned<UpdatePlan>, Failure> {
    let (status, pinned) = status_of(source, source.now())?;
    let current = status.is_current();
    let game = status.game;
    let version = status.pinned;
    let of_game = if is_new_vegas(&game) {
        String::new()
    } else {
        format!(" for {}", values(game).name)
    };
    let changes = if current {
        Vec::new()
    } else if status.stored {
        vec![format!(
            "record version {version} of the rules{of_game}, which is on this machine"
        )]
    } else {
        vec![format!(
            "update version {version} of the rules{of_game} from {}",
            pinned.url
        )]
    };
    Ok(Planned {
        changes,
        data: UpdatePlan {
            game,
            version,
            current,
        },
    })
}

fn apply(
    source: &Source,
    plan: &UpdatePlan,
    progress: &mut dyn ProgressSink,
) -> Result<RulesStatus, Failure> {
    let source = &source.for_game(plan.game);
    let now = source.now();
    let (status, _) = status_of(source, now)?;
    if status.pinned != plan.version {
        return Err(Failure::refused(
            "the plan is out of date: this Raul pins another version now. Nothing was done; make the plan again",
        ));
    }
    if plan.current {
        return whole_status(source);
    }
    let data = source.data()?;
    progress.report(&Event::new("sort.rules.fetching", 0, 0));
    sort_rules::update(data, data, &source.pin, source.fetcher()?, now)
        .map_err(|error| fail(&error))?;
    whole_status(source)
}

const UPDATE_HELP: &str = "Updates the masterlist that this Raul pins, checks its checksum and keeps it, so that a \
later sort needs no network. Each game has its own: the one of the Instance is meant, New Vegas without any. It says how many messages the rules hold and how many are new since the last update. A new \
version of the masterlist comes with a new version of Raul, so this does nothing when the pinned one is here already.";

const STATUS_HELP: &str = "Says which version of the masterlist this Raul pins, whether it is on this machine, when \
the rules were last updated, how many messages they hold and which Bash Tags they know. Each game has its own rules: \
those of the Instance are meant, those of New Vegas without any. It reads only and downloads \
nothing.";

/// `sort rules update`: fetches the pinned masterlist.
pub(super) fn update(env: &Env, source: &Source) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SortRulesIn, RulesStatus>(
        &["sort", "rules", "update"],
        "Update the masterlist that this Raul pins.",
        UPDATE_HELP,
        PAGE,
    )
    .changes(true)
    .finish()?;
    let env = env.clone();
    let (planning, applying) = (source.clone(), source.clone());
    Ok(Arc::new(ChangingEntry::new(
        spec,
        move |request: &SortRulesIn, _progress: &mut dyn ProgressSink, _cancel: &CancelToken| {
            let planned = for_request(&env, &planning, request).and_then(|source| plan(&source));
            hide_home(Outcome::from_result(planned))
        },
        move |_request: SortRulesIn,
              plan: UpdatePlan,
              progress: &mut dyn ProgressSink,
              cancel: &CancelToken| {
            // The fetch obeys the token of the run that this thread works for.
            let _scope = cancel.scope();
            if cancel.is_cancelled() {
                return Outcome::Cancelled;
            }
            hide_home(Outcome::from_result(apply(&applying, &plan, progress)))
        },
        RulesStatus::text,
        |_| Verdict::Clean,
    )))
}

/// `sort rules status`: which rules this machine has.
pub(super) fn status(env: &Env, source: &Source) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SortRulesIn, RulesStatus>(
        &["sort", "rules", "status"],
        "Say which rules a sort uses, and when they were updated.",
        STATUS_HELP,
        PAGE,
    )
    .finish()?;
    let (env, source) = (env.clone(), source.clone());
    Ok(Arc::new(Entry::new(
        spec,
        move |request: SortRulesIn, _progress: &mut dyn ProgressSink, _cancel: &CancelToken| {
            let status = for_request(&env, &source, &request).and_then(|s| whole_status(&s));
            hide_home(Outcome::from_result(status))
        },
        RulesStatus::text,
        |_| Verdict::Clean,
    )))
}
