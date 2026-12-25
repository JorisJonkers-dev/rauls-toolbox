// SPDX-License-Identifier: GPL-3.0-only

//! `raul sort rules update` and `raul sort rules status`: the masterlist that this Raul pins.

use std::sync::Arc;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use raul_core::sort_rules::{self, Pinned, Record};
use raul_job::{ChangingEntry, Entry, Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::PAGE;
use super::source::{Source, fail};

/// What `sort rules update` and `sort rules status` are asked: nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SortRulesIn {}

/// Which rules this machine has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct RulesStatus {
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
}

impl RulesStatus {
    fn of(pinned: Pinned, record: Option<&Record>, now: u64) -> Self {
        Self {
            pinned: pinned.version,
            stored: pinned.stored,
            version: record.and_then(|record| record.version.clone()),
            updated_days_ago: record.map(|record| record.days_ago(now)),
            messages: record.map_or(0, |record| record.messages),
            new_messages: record.map_or(0, |record| record.new_messages),
        }
    }

    /// Whether an update has nothing to do.
    fn is_current(&self) -> bool {
        self.stored && self.version.as_ref() == Some(&self.pinned)
    }

    fn text(&self) -> String {
        let updated = match self.updated_days_ago {
            None => "the rules were never updated on this machine".to_owned(),
            Some(days) => format!(
                "the rules were updated {days} days ago: {} messages, {} new",
                self.messages, self.new_messages
            ),
        };
        let pinned = &self.pinned;
        if self.is_current() {
            format!("{updated}\nthey are the version that this Raul pins, {pinned}")
        } else {
            format!("{updated}\nthis Raul pins version {pinned}: `raul sort rules update` gets it")
        }
    }
}

/// The state of the rules at `now`, and where the pinned ones are fetched from.
fn status_of(source: &Source, now: u64) -> Result<(RulesStatus, String), Failure> {
    let pinned = sort_rules::pinned(&source.pin).map_err(|error| fail(&error))?;
    let url = pinned.url.clone();
    let record = sort_rules::read_record(source.data()?).map_err(Failure::failed)?;
    Ok((RulesStatus::of(pinned, record.as_ref(), now), url))
}

/// What an update would do: the version it found pinned, and whether it is here already.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct UpdatePlan {
    version: String,
    current: bool,
}

fn plan(source: &Source) -> Result<Planned<UpdatePlan>, Failure> {
    let (status, url) = status_of(source, source.now())?;
    let current = status.is_current();
    let version = status.pinned;
    let changes = if current {
        Vec::new()
    } else if status.stored {
        vec![format!(
            "record version {version} of the rules, which is on this machine"
        )]
    } else {
        vec![format!("fetch version {version} of the rules from {url}")]
    };
    Ok(Planned {
        changes,
        data: UpdatePlan { version, current },
    })
}

fn apply(
    source: &Source,
    plan: &UpdatePlan,
    progress: &mut dyn ProgressSink,
) -> Result<RulesStatus, Failure> {
    let now = source.now();
    let (status, _) = status_of(source, now)?;
    if status.pinned != plan.version {
        return Err(Failure::refused(
            "the plan is out of date: this Raul pins another version now. Nothing was done; make the plan again",
        ));
    }
    if plan.current {
        return Ok(status);
    }
    let data = source.data()?;
    progress.report(&Event::new("sort.rules.fetching", 0, 0));
    sort_rules::update(data, data, &source.pin, source.fetcher()?, now)
        .map_err(|error| fail(&error))?;
    status_of(source, now).map(|(status, _)| status)
}

const UPDATE_HELP: &str = "Fetches the masterlist that this Raul pins, checks its checksum and keeps it, so that a \
later sort needs no network. It says how many messages the rules hold and how many are new since the last update. A new \
version of the masterlist comes with a new version of Raul, so this does nothing when the pinned one is here already.";

const STATUS_HELP: &str = "Says which version of the masterlist this Raul pins, whether it is on this machine, when \
the rules were last updated and how many messages they hold. It reads only and fetches nothing.";

/// `sort rules update`: fetches the pinned masterlist.
pub(super) fn update(source: &Source) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SortRulesIn, RulesStatus>(
        &["sort", "rules", "update"],
        "Fetch the masterlist that this Raul pins.",
        UPDATE_HELP,
        PAGE,
    )
    .changes(true)
    .finish()?;
    let (planning, applying) = (source.clone(), source.clone());
    Ok(Arc::new(ChangingEntry::new(
        spec,
        move |_request: &SortRulesIn, _progress: &mut dyn ProgressSink, _cancel: &CancelToken| {
            Outcome::from_result(plan(&planning))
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
            Outcome::from_result(apply(&applying, &plan, progress))
        },
        RulesStatus::text,
        |_| Verdict::Clean,
    )))
}

/// `sort rules status`: which rules this machine has.
pub(super) fn status(source: &Source) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SortRulesIn, RulesStatus>(
        &["sort", "rules", "status"],
        "Say which rules a sort uses, and when they were updated.",
        STATUS_HELP,
        PAGE,
    )
    .finish()?;
    let source = source.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |_request: SortRulesIn, _progress: &mut dyn ProgressSink, _cancel: &CancelToken| {
            Outcome::from_result(status_of(&source, source.now()).map(|(status, _)| status))
        },
        RulesStatus::text,
        |_| Verdict::Clean,
    )))
}
