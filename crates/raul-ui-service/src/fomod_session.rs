// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The questions of one FOMOD, asked step by step through one open `nvmod_install::Session`.
//!
//! A session extracts the archive once; every page after it is one call that takes the answers given so far.
//! The session lives on a worker thread of its own, so a big archive never stops the window, and it goes away with
//! the [`Worker`]: closing the dialog drops the channel, the thread ends after the call it is in, and the session's
//! scratch folder is removed with it. Only this dialog asks for every choice (`every_choice`): an install nobody
//! answers (a Mod list, a reinstall) keeps the author's own defaults.

use nvmod_install::{
    FomodEvent, GroupKind, LimitOverrides, Limits, PlanEvent, PluginType, Session, StepEvent,
};
use nvmod_instance::NvmodInstance;
use raul_ui_model::pages::mods_install::{Locked, PageInfo};
use raul_ui_model::wizard::{FomodOption, FomodQuestion, GroupRule, OptionKind};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

/// Question id (`step/group`) to the names of the options chosen.
pub type Answers = BTreeMap<String, Vec<String>>;

/// One question to the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// The answers of the pages that are shown.
    pub answers: Answers,
    /// What to show ticked in a group that is not answered: earlier picks of pages that are not shown now.
    pub previous: Answers,
}

/// What the worker says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    /// The archive was read. `fomod` says whether it has install options at all.
    Opened {
        /// Whether the archive has a `fomod/ModuleConfig.xml`.
        fomod: bool,
    },
    /// The next page, or the plan, for an [`Ask`].
    Event(Box<FomodEvent>),
    /// The archive was refused, or the answers broke a rule, in the engine's words.
    Failed(String),
}

/// The session on its thread.
#[derive(Debug)]
pub struct Worker {
    requests: Option<Sender<Ask>>,
    replies: Receiver<Reply>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    /// Opens `archive` on a thread of its own for the Instance and profile (`None` for the only one).
    pub fn open(instance: &Path, profile: Option<&str>, archive: &Path) -> Worker {
        let (ask_send, ask_receive) = channel::<Ask>();
        let (reply_send, reply_receive) = channel::<Reply>();
        let (instance, archive): (PathBuf, PathBuf) =
            (instance.to_path_buf(), archive.to_path_buf());
        let profile = profile.map(str::to_owned);
        let thread = std::thread::spawn(move || {
            let opened = NvmodInstance::open_read_only(&instance)
                .map_err(|e| e.to_string())
                .and_then(|open| {
                    let name = open
                        .resolve_profile(profile.as_deref())
                        .map_err(|e| e.to_string())?;
                    Session::open(
                        &open,
                        &name,
                        &archive,
                        Limits::with_overrides(&LimitOverrides::default()),
                    )
                });
            let session = match opened {
                Ok(session) => session,
                Err(why) => {
                    let _ = reply_send.send(Reply::Failed(why));
                    return;
                }
            };
            let _ = reply_send.send(Reply::Opened {
                fomod: session.is_fomod(),
            });
            while let Ok(ask) = ask_receive.recv() {
                let reply = match session.next_with(&ask.answers, &ask.previous, true) {
                    Ok(event) => Reply::Event(Box::new(event)),
                    Err(why) => Reply::Failed(why),
                };
                if reply_send.send(reply).is_err() {
                    break;
                }
            }
            // The session, and with it the extracted archive, is dropped here.
        });
        Worker {
            requests: Some(ask_send),
            replies: reply_receive,
            thread: Some(thread),
        }
    }

    /// Asks for the page after `ask.answers`.
    pub fn ask(&self, ask: Ask) {
        if let Some(requests) = &self.requests {
            let _ = requests.send(ask);
        }
    }

    /// The next thing the worker said, if it said anything since the last call.
    pub fn poll(&self) -> Option<Reply> {
        self.replies.try_recv().ok()
    }

    /// Lets go of the session: the thread ends after the call it is in, and the scratch folder goes with it.
    /// Waits for that, so a test (or a caller that must know) sees the folder gone.
    pub fn close_and_wait(mut self) {
        self.requests = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Worker {
    /// Closing the dialog never waits for the thread: it ends by itself, and the session goes with it.
    fn drop(&mut self) {
        self.requests = None;
    }
}

/// One page as the window shows it, read off a step of the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The step's name and the groups the installer settled.
    pub info: PageInfo,
    /// The groups that are asked, in the order of the installer.
    pub questions: Vec<FomodQuestion>,
    /// What each group shows ticked.
    pub ticked: Answers,
    /// The pictures the options name: question id, option name, path inside the archive.
    pub images: Vec<(String, String, String)>,
}

fn rule_of(kind: GroupKind) -> GroupRule {
    match kind {
        GroupKind::SelectAny => GroupRule::SelectAny,
        GroupKind::SelectAll => GroupRule::SelectAll,
        GroupKind::SelectExactlyOne => GroupRule::SelectExactlyOne,
        GroupKind::SelectAtMostOne => GroupRule::SelectAtMostOne,
        GroupKind::SelectAtLeastOne => GroupRule::SelectAtLeastOne,
    }
}

fn option_kind(kind: PluginType) -> OptionKind {
    match kind {
        PluginType::Required => OptionKind::Required,
        PluginType::Recommended => OptionKind::Recommended,
        PluginType::Optional => OptionKind::Optional,
        PluginType::NotUsable => OptionKind::NotUsable,
        PluginType::CouldBeUsable => OptionKind::CouldBeUsable,
    }
}

/// The page a step is. A group the installer settled is locked with its reason; every other group is asked, with
/// the options the engine shows ticked. An option that cannot be used is `NotUsable` whatever else the type says,
/// and an option whose type depends on something nothing here can see has none.
#[must_use]
pub fn page_of(step: &StepEvent) -> Page {
    let mut locked = Vec::new();
    let mut questions = Vec::new();
    let mut ticked = Answers::new();
    let mut images = Vec::new();
    for g in &step.groups {
        if let Some(d) = &g.decided {
            locked.push(Locked {
                group: g.name.clone(),
                selected: d.selected.clone(),
                reason: d.reason.clone(),
            });
            continue;
        }
        ticked.insert(
            g.id.clone(),
            g.options
                .iter()
                .filter(|o| o.selected)
                .map(|o| o.name.clone())
                .collect(),
        );
        for o in &g.options {
            if let Some(image) = &o.image {
                images.push((g.id.clone(), o.name.clone(), image.clone()));
            }
        }
        questions.push(FomodQuestion {
            id: g.id.clone(),
            step: step.step.clone(),
            group: g.name.clone(),
            rule: rule_of(g.kind),
            min: g.min,
            max: g.max,
            options: g
                .options
                .iter()
                .map(|o| FomodOption {
                    name: o.name.clone(),
                    description: o.description.clone(),
                    kind: if o.usable {
                        o.kind.map(option_kind)
                    } else {
                        Some(OptionKind::NotUsable)
                    },
                })
                .collect(),
        });
    }
    Page {
        info: PageInfo {
            step: step.step.clone(),
            locked,
        },
        questions,
        ticked,
        images,
    }
}

/// What the plan says for the review: how many files the Mod holds, the plugins among them, and the answers that
/// counted, which the install is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanSummary {
    /// How many files.
    pub files: usize,
    /// The plugins at the top of the Mod's folder.
    pub plugins: Vec<String>,
    /// The answers the engine counted; empty for an archive with no install options.
    pub answers: Answers,
}

/// The review of a plan.
#[must_use]
pub fn plan_of(plan: &PlanEvent) -> PlanSummary {
    let plugins = plan
        .files
        .iter()
        .filter(|f| !f.contains('/'))
        .filter(|f| {
            Path::new(f)
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| {
                    ["esp", "esm", "esl"]
                        .iter()
                        .any(|x| e.eq_ignore_ascii_case(x))
                })
        })
        .cloned()
        .collect();
    PlanSummary {
        files: plan.files.len(),
        plugins,
        answers: plan.answers.clone(),
    }
}
