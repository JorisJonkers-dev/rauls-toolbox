// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! The FOMOD choices a Mod list carries for a Mod (ADR-0034): the options the list recommends, keyed by the names of
//! the install step, the group and the option (never by position, so a new version of the Mod's installer is still
//! matched), with the author's message for the Mod, a short `why` per option and the options the list locks.
//!
//! Nothing here reads an archive. [`walk`] answers an installer through the [`Installer`] seam with the recommended
//! options, and stops to ask the person when the installer no longer has an option the list names, or asks a question
//! the list has no answer for: it never guesses.

use std::collections::BTreeMap;
use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Question id (`step name/group name`, a repeated pair gets ` #2`, ` #3`, ...) to the names of the options chosen:
/// the form nvmod's installer reads and keeps in `.nvmod/fomod-answers.json`.
pub type Answers = BTreeMap<String, Vec<String>>;

/// The FOMOD choices of one Mod: `[mods.fomod]`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choices {
    /// The list author's word on this Mod: why these choices, what they change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// One entry per group of the installer that the list answers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<GroupChoice>,
}

/// The options chosen in one group: `[[mods.fomod.choices]]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupChoice {
    /// The install step's name.
    pub step: String,
    /// The group's name.
    pub group: String,
    /// The options chosen; none is a valid answer for a group that allows none.
    #[serde(default)]
    pub options: Vec<OptionChoice>,
}

/// One option chosen: `[[mods.fomod.choices.options]]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionChoice {
    /// The option's name, as the installer spells it.
    pub name: String,
    /// One sentence on what it does for the list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// The list breaks without this option: it stays chosen, and the options it rules out cannot be chosen.
    #[serde(default, skip_serializing_if = "is_false")]
    pub locked: bool,
    /// Why it is locked; required with `locked`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip_serializing_if hands a reference
fn is_false(b: &bool) -> bool {
    !*b
}

impl GroupChoice {
    /// The option names, in order.
    #[must_use]
    pub fn names(&self) -> Vec<String> {
        self.options.iter().map(|o| o.name.clone()).collect()
    }
}

/// One group of an installer as it stands on a step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallerGroup {
    /// The question id (`step/group`, with ` #n` for a repeated pair).
    pub id: String,
    /// The group's name.
    pub name: String,
    /// Whether at most one option can be chosen (`SelectExactlyOne`, `SelectAtMostOne`).
    pub one: bool,
    /// The options the installer settled itself, when it did.
    pub decided: Option<Vec<String>>,
    /// The options, in the installer's order.
    pub options: Vec<InstallerOption>,
}

/// One option of an installer group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallerOption {
    /// Its name.
    pub name: String,
    /// Whether it can be chosen here.
    pub usable: bool,
    /// Whether the installer shows it ticked (the author's default).
    pub ticked: bool,
    /// The author's description; empty when there is none.
    pub description: String,
    /// The option's picture, a path inside the archive as the installer names it.
    pub image: Option<String>,
}

/// One step of an installer, with every group of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallerStep {
    /// The step's name.
    pub step: String,
    /// Its groups.
    pub groups: Vec<InstallerGroup>,
}

/// What an installer says next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A step with groups to answer.
    Step(InstallerStep),
    /// Everything is answered or settled.
    Done,
}

/// The seam to an installer (nvmod's FOMOD session in `raul`, a fake in tests).
pub trait Installer {
    /// The next step after `answers`. With `every_choice` a group the installer could settle by itself (one option
    /// the author marks recommended) is asked all the same.
    ///
    /// # Errors
    /// The installer refuses the answers (an option that does not exist, a group rule broken), in its own words.
    fn next(&mut self, answers: &Answers, every_choice: bool) -> Result<Event, String>;
}

/// How one installer group stands against the list's choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupMatch {
    /// The list answers it and every option it names is there: the options, spelled as the installer spells them.
    Recommended(Vec<String>),
    /// The list answers it, but these options are not in the installer (or cannot be chosen there).
    Unmatched(Vec<String>),
    /// The list has no answer for it.
    NotCovered,
}

/// An option the list locks, or one that a locked option rules out, with the reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Lock {
    /// The option, as the installer spells it.
    pub option: String,
    /// Why.
    pub reason: String,
    /// `false` for the locked option itself (shown chosen), `true` for one it rules out (shown not chosen).
    pub conflict: bool,
}

/// Why a recommended install stopped to ask the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mismatch {
    /// The installer no longer has these options of the group the list answers.
    Stale {
        /// The question id.
        group: String,
        /// The options it lacks.
        missing: Vec<String>,
    },
    /// The installer asks a question the list has no answer for.
    New {
        /// The question id.
        group: String,
    },
    /// The installer refused the recommended answers.
    Refused(String),
}

impl fmt::Display for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Mismatch::Stale { group, missing } => write!(
                f,
                "the installer no longer offers {} in `{group}`",
                missing
                    .iter()
                    .map(|m| format!("`{m}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Mismatch::New { group } => {
                write!(
                    f,
                    "the installer asks `{group}`, which the collection does not answer"
                )
            }
            Mismatch::Refused(why) => {
                write!(f, "the installer refused the recommended choices: {why}")
            }
        }
    }
}

/// What [`walk`] came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Walk {
    /// Every question is answered: install with these answers.
    Answers(Answers),
    /// The person has to choose; why.
    Ask(Vec<Mismatch>),
}

fn same(a: &str, b: &str) -> bool {
    a == b || a.trim().eq_ignore_ascii_case(b.trim())
}

impl Choices {
    /// The question id of each group choice, in the list's order: `step/group`, with ` #2`, ` #3`, ... for a pair that
    /// comes again, as nvmod names a repeated group.
    #[must_use]
    pub fn ids(&self) -> Vec<String> {
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        self.choices
            .iter()
            .map(|c| {
                let base = format!("{}/{}", c.step, c.group);
                let n = seen.entry(base.clone()).or_insert(0);
                *n += 1;
                if *n == 1 {
                    base
                } else {
                    format!("{base} #{n}")
                }
            })
            .collect()
    }

    /// The recommended answers, by question id.
    #[must_use]
    pub fn answers(&self) -> Answers {
        self.ids()
            .into_iter()
            .zip(&self.choices)
            .map(|(id, c)| (id, c.names()))
            .collect()
    }

    /// The choice for the installer group `id`: by its exact id, else by the id without regard to case and spaces.
    #[must_use]
    pub fn choice_for(&self, id: &str) -> Option<&GroupChoice> {
        let ids = self.ids();
        let at = ids
            .iter()
            .position(|i| i == id)
            .or_else(|| ids.iter().position(|i| same(i, id)))?;
        self.choices.get(at)
    }

    /// How the installer group `group` stands against the list's choices. Options are matched by name: exactly, else
    /// without regard to case and the spaces around it.
    #[must_use]
    pub fn match_group(&self, group: &InstallerGroup) -> GroupMatch {
        let Some(choice) = self.choice_for(&group.id) else {
            return GroupMatch::NotCovered;
        };
        let mut found = Vec::new();
        let mut missing = Vec::new();
        for o in &choice.options {
            let hit = group
                .options
                .iter()
                .find(|x| x.name == o.name)
                .or_else(|| group.options.iter().find(|x| same(&x.name, &o.name)))
                .filter(|x| x.usable);
            match hit {
                Some(x) => found.push(x.name.clone()),
                None => missing.push(o.name.clone()),
            }
        }
        if missing.is_empty() {
            GroupMatch::Recommended(found)
        } else {
            GroupMatch::Unmatched(missing)
        }
    }

    /// The options of `group` the list locks, and, in a group of one choice, every other option, which a locked one
    /// rules out. A locked option the installer lacks locks nothing: the group is stale and asked.
    #[must_use]
    pub fn locks(&self, group: &InstallerGroup) -> Vec<Lock> {
        let Some(choice) = self.choice_for(&group.id) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for o in choice.options.iter().filter(|o| o.locked) {
            let Some(x) = group.options.iter().find(|x| same(&x.name, &o.name)) else {
                continue;
            };
            let reason = o.reason.clone().unwrap_or_default();
            out.push(Lock {
                option: x.name.clone(),
                reason: reason.clone(),
                conflict: false,
            });
            if group.one {
                for other in group.options.iter().filter(|y| y.name != x.name) {
                    out.push(Lock {
                        option: other.name.clone(),
                        reason: reason.clone(),
                        conflict: true,
                    });
                }
            }
        }
        out
    }

    /// Whether `answers` (the ones an install counted) leave the recommended set: a group the list answers was
    /// answered otherwise. Names are compared without regard to case and order.
    #[must_use]
    pub fn is_custom(&self, answers: &Answers) -> bool {
        let norm = |v: &[String]| {
            let mut v: Vec<String> = v.iter().map(|s| s.trim().to_lowercase()).collect();
            v.sort();
            v
        };
        self.answers().iter().any(|(id, want)| {
            let given = answers
                .get(id)
                .or_else(|| answers.iter().find(|(k, _)| same(k, id)).map(|(_, v)| v));
            given.is_some_and(|g| norm(g) != norm(want))
        })
    }

    /// The choices an install counted, as a list writes them: the messages, `why`s and locks of `notes` kept for the
    /// options that are still chosen.
    #[must_use]
    pub fn from_answers(answers: &Answers, notes: Option<&Choices>) -> Choices {
        let choices = answers
            .iter()
            .filter_map(|(id, names)| {
                let base = id.rsplit_once(" #").map_or(id.as_str(), |(b, n)| {
                    if n.bytes().all(|c| c.is_ascii_digit()) {
                        b
                    } else {
                        id.as_str()
                    }
                });
                let (step, group) = base.split_once('/')?;
                let from_notes = notes.and_then(|n| n.choice_for(id));
                Some(GroupChoice {
                    step: step.to_owned(),
                    group: group.to_owned(),
                    options: names
                        .iter()
                        .map(|name| {
                            from_notes
                                .and_then(|c| c.options.iter().find(|o| same(&o.name, name)))
                                .map_or_else(
                                    || OptionChoice {
                                        name: name.clone(),
                                        why: None,
                                        locked: false,
                                        reason: None,
                                    },
                                    |o| OptionChoice {
                                        name: name.clone(),
                                        ..o.clone()
                                    },
                                )
                        })
                        .collect(),
                })
            })
            .collect();
        Choices {
            message: notes.and_then(|n| n.message.clone()),
            choices,
        }
    }

    /// Every rule of the format the choices of Mod `id` break, one sentence each.
    pub(crate) fn problems(&self, id: &str, out: &mut Vec<String>) {
        let ids = self.ids();
        for (c, key) in self.choices.iter().zip(&ids) {
            if c.step.trim().is_empty() || c.group.trim().is_empty() {
                out.push(format!(
                    "Mod `{id}`: a FOMOD choice needs both a `step` and a `group`"
                ));
            }
            let mut names = std::collections::BTreeSet::new();
            for o in &c.options {
                if o.name.trim().is_empty() {
                    out.push(format!("Mod `{id}`: `{key}` names a blank option"));
                } else if !names.insert(o.name.to_lowercase()) {
                    out.push(format!(
                        "Mod `{id}`: `{key}` names the option `{}` twice",
                        o.name
                    ));
                }
                if o.locked && o.reason.as_deref().is_none_or(|r| r.trim().is_empty()) {
                    out.push(format!(
                        "Mod `{id}`: the option `{}` of `{key}` is locked and does not say why (`reason`)",
                        o.name
                    ));
                }
            }
        }
    }
}

/// The open groups of `step`: neither settled by the installer nor answered yet.
fn open<'a>(step: &'a InstallerStep, answers: &Answers) -> Vec<&'a InstallerGroup> {
    step.groups
        .iter()
        .filter(|g| g.decided.is_none() && !answers.contains_key(&g.id))
        .collect()
}

/// The upper bound of steps a walk takes; an installer that asks more is refused.
const MAX_STEPS: usize = 256;

/// Answers `installer` with the list's recommended `choices`, step by step.
///
/// A group the list answers takes the list's options when the installer has all of them. A group the list does not
/// answer takes what the installer would settle by itself (the author's own default, as an install that nobody answers
/// gets it); a group the installer would really ask is a [`Mismatch::New`]. An option the installer no longer has is a
/// [`Mismatch::Stale`]. Any mismatch ends the walk with [`Walk::Ask`]: the person chooses, nothing is guessed.
///
/// # Errors
/// The installer could not be read at all (its first step failed).
pub fn walk(choices: &Choices, installer: &mut dyn Installer) -> Result<Walk, String> {
    let mut answers = Answers::new();
    for round in 0..MAX_STEPS {
        let event = match installer.next(&answers, true) {
            Ok(e) => e,
            Err(why) if round == 0 => return Err(why),
            Err(why) => return Ok(Walk::Ask(vec![Mismatch::Refused(why)])),
        };
        let step = match event {
            Event::Done => return Ok(Walk::Answers(answers)),
            Event::Step(step) => step,
        };
        let groups = open(&step, &answers);
        if groups.is_empty() {
            return Ok(Walk::Ask(vec![Mismatch::Refused(format!(
                "the step `{}` has nothing to answer",
                step.step
            ))]));
        }
        // What the installer would ask of this step by itself, read once when a group the list does not answer is met.
        let mut own: Option<Result<Event, String>> = None;
        let mut mismatches = Vec::new();
        let mut adds = Answers::new();
        for g in groups {
            match choices.match_group(g) {
                GroupMatch::Recommended(options) => {
                    adds.insert(g.id.clone(), options);
                }
                GroupMatch::Unmatched(missing) => mismatches.push(Mismatch::Stale {
                    group: g.id.clone(),
                    missing,
                }),
                GroupMatch::NotCovered => {
                    let own = own.get_or_insert_with(|| installer.next(&answers, false));
                    let settled = match own {
                        Ok(Event::Step(s)) if s.step == step.step => {
                            match s.groups.iter().find(|x| x.id == g.id) {
                                Some(x) => x.decided.clone(),
                                None => Some(ticked(g)),
                            }
                        }
                        Ok(_) => Some(ticked(g)),
                        Err(_) => None,
                    };
                    match settled {
                        Some(options) => {
                            adds.insert(g.id.clone(), options);
                        }
                        None => mismatches.push(Mismatch::New {
                            group: g.id.clone(),
                        }),
                    }
                }
            }
        }
        if !mismatches.is_empty() {
            return Ok(Walk::Ask(mismatches));
        }
        answers.extend(adds);
    }
    Ok(Walk::Ask(vec![Mismatch::Refused(format!(
        "the installer asked more than {MAX_STEPS} steps"
    ))]))
}

/// Where the chosen options of an explored group come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Source {
    /// The list's choices answer it.
    Baked,
    /// The list does not answer it: the installer's own default (its ticked options).
    Default,
    /// The list answers it, but an option it names is not in the installer: the installer's default stands in.
    Stale,
}

/// One option of an explored group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExploredOption {
    /// The option's name, as the installer spells it.
    pub name: String,
    /// The author's description.
    pub description: String,
    /// The option's picture inside the archive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Whether it can be chosen.
    pub usable: bool,
    /// Whether it is chosen on this path.
    pub chosen: bool,
    /// The list's word on it, when the list names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// Locked by the list (chosen and kept), or ruled out by a locked option; with the reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock: Option<Lock>,
}

/// One group of an explored step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExploredGroup {
    /// The question id.
    pub id: String,
    /// The group's name.
    pub name: String,
    /// At most one option.
    pub one: bool,
    /// Settled by the installer itself.
    pub decided: bool,
    /// Where the chosen options come from.
    pub source: Source,
    /// The options the list names that the installer lacks (for [`Source::Stale`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<String>,
    /// The options, in the installer's order.
    pub options: Vec<ExploredOption>,
}

/// One step of an explored installer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExploredStep {
    /// The step's name.
    pub step: String,
    /// Its groups.
    pub groups: Vec<ExploredGroup>,
}

/// The steps an installer shows on the path the list's choices take, every group with every option: what is chosen
/// and why. A group the list does not answer, or answers with an option the installer lacks, goes on with the
/// installer's own default, so the steps after it still show.
///
/// # Errors
/// The installer could not be read at all (its first step failed).
pub fn explore(
    choices: &Choices,
    installer: &mut dyn Installer,
) -> Result<Vec<ExploredStep>, String> {
    let mut answers = Answers::new();
    let mut steps = Vec::new();
    for round in 0..MAX_STEPS {
        let step = match installer.next(&answers, true) {
            Ok(Event::Step(step)) => step,
            Err(why) if round == 0 => return Err(why),
            Ok(Event::Done) | Err(_) => break,
        };
        let open: Vec<String> = open(&step, &answers).iter().map(|g| g.id.clone()).collect();
        if open.is_empty() {
            break;
        }
        let mut groups = Vec::new();
        for g in &step.groups {
            let (source, picked, missing) = match (&g.decided, choices.match_group(g)) {
                (Some(d), _) => (Source::Default, d.clone(), Vec::new()),
                (None, GroupMatch::Recommended(options)) => (Source::Baked, options, Vec::new()),
                (None, GroupMatch::Unmatched(missing)) => (Source::Stale, ticked(g), missing),
                (None, GroupMatch::NotCovered) => (Source::Default, ticked(g), Vec::new()),
            };
            let picked = answers.get(&g.id).cloned().unwrap_or(picked);
            if open.contains(&g.id) {
                answers.insert(g.id.clone(), picked.clone());
            }
            let notes = choices.choice_for(&g.id);
            let locks = choices.locks(g);
            groups.push(ExploredGroup {
                id: g.id.clone(),
                name: g.name.clone(),
                one: g.one,
                decided: g.decided.is_some(),
                source,
                missing,
                options: g
                    .options
                    .iter()
                    .map(|o| ExploredOption {
                        name: o.name.clone(),
                        description: o.description.clone(),
                        image: o.image.clone(),
                        usable: o.usable,
                        chosen: picked.iter().any(|p| p == &o.name),
                        why: notes
                            .and_then(|c| c.options.iter().find(|x| same(&x.name, &o.name)))
                            .and_then(|x| x.why.clone()),
                        lock: locks.iter().find(|l| l.option == o.name).cloned(),
                    })
                    .collect(),
            });
        }
        steps.push(ExploredStep {
            step: step.step.clone(),
            groups,
        });
    }
    Ok(steps)
}

fn ticked(g: &InstallerGroup) -> Vec<String> {
    g.options
        .iter()
        .filter(|o| o.ticked)
        .map(|o| o.name.clone())
        .collect()
}

/// What is wrong with the answers for an installer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ProblemKind {
    /// The installer has no such option any more.
    MissingOption,
    /// The installer asks something that nobody answered.
    Unanswered,
    /// The installer does not take the answers.
    Refused,
    /// The archive or its installer cannot be read.
    Unreadable,
}

/// One thing that is wrong with the answers for an installer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Problem {
    /// What it is.
    pub kind: ProblemKind,
    /// The question that it is about.
    pub question: Option<String>,
    /// What to tell a person.
    pub detail: String,
}

/// What is wrong with `choices` for `installer`. Nothing is when it takes them all and asks nothing more.
pub fn problems(choices: &Choices, installer: &mut dyn Installer) -> Vec<Problem> {
    let problem = |kind, question: Option<String>, detail| Problem {
        kind,
        question,
        detail,
    };
    let found = match walk(choices, installer) {
        Ok(Walk::Answers(_)) => return Vec::new(),
        Ok(Walk::Ask(found)) => found,
        Err(why) => return vec![problem(ProblemKind::Unreadable, None, why)],
    };
    let one = |mismatch| match mismatch {
        Mismatch::Stale { group, missing } => {
            let detail = format!("`{group}` has no option `{}`", missing.join("`, `"));
            problem(ProblemKind::MissingOption, Some(group), detail)
        }
        Mismatch::New { group } => {
            let detail = format!("the installer asks `{group}`, and nobody answered it");
            problem(ProblemKind::Unanswered, Some(group), detail)
        }
        Mismatch::Refused(why) => {
            let detail = format!("the installer does not take the answers: {why}");
            problem(ProblemKind::Refused, None, detail)
        }
    };
    found.into_iter().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opt(name: &str) -> OptionChoice {
        OptionChoice {
            name: name.into(),
            why: None,
            locked: false,
            reason: None,
        }
    }

    fn choices() -> Choices {
        Choices {
            message: Some("Set up for the look.".into()),
            choices: vec![
                GroupChoice {
                    step: "Textures".into(),
                    group: "Size".into(),
                    options: vec![OptionChoice {
                        name: "2K".into(),
                        why: Some("The LOD is built from 2K.".into()),
                        locked: true,
                        reason: Some("The LOD uses these textures.".into()),
                    }],
                },
                GroupChoice {
                    step: "Extras".into(),
                    group: "Bits".into(),
                    options: vec![opt("Patch"), opt("Glow")],
                },
            ],
        }
    }

    fn group(id: &str, one: bool, options: &[&str]) -> InstallerGroup {
        InstallerGroup {
            id: id.into(),
            name: id.rsplit('/').next().unwrap().into(),
            one,
            decided: None,
            options: options
                .iter()
                .map(|n| InstallerOption {
                    name: (*n).into(),
                    usable: true,
                    ticked: false,
                    description: String::new(),
                    image: None,
                })
                .collect(),
        }
    }

    /// A scripted installer: each step shows when the answers of the steps before it are in.
    struct Fake {
        steps: Vec<InstallerStep>,
        /// What the installer settles by itself, by group id, when not every choice is asked.
        settles: BTreeMap<String, Vec<String>>,
        asked: Vec<Answers>,
    }

    impl Installer for Fake {
        fn next(&mut self, answers: &Answers, every_choice: bool) -> Result<Event, String> {
            self.asked.push(answers.clone());
            for (id, picked) in answers {
                let g = self
                    .steps
                    .iter()
                    .flat_map(|s| &s.groups)
                    .find(|g| &g.id == id)
                    .ok_or(format!("no group {id}"))?;
                if let Some(bad) = picked
                    .iter()
                    .find(|p| !g.options.iter().any(|o| &o.name == *p))
                {
                    return Err(format!("{id} has no option {bad}"));
                }
            }
            for s in &self.steps {
                let mut s = s.clone();
                if !every_choice {
                    for g in &mut s.groups {
                        if let Some(d) = self.settles.get(&g.id) {
                            g.decided = Some(d.clone());
                        }
                    }
                }
                if s.groups
                    .iter()
                    .any(|g| g.decided.is_none() && !answers.contains_key(&g.id))
                {
                    return Ok(Event::Step(s));
                }
            }
            Ok(Event::Done)
        }
    }

    fn installer(steps: Vec<InstallerStep>) -> Fake {
        Fake {
            steps,
            settles: BTreeMap::new(),
            asked: Vec::new(),
        }
    }

    #[test]
    fn the_choices_go_through_toml_and_back_unchanged() {
        #[derive(Serialize, Deserialize, PartialEq, Debug)]
        struct Holder {
            fomod: Choices,
        }
        let held = Holder { fomod: choices() };
        let text = toml::to_string(&held).unwrap();
        assert!(text.contains("locked = true"), "{text}");
        assert!(
            !text.contains("locked = false"),
            "an unlocked option says nothing: {text}"
        );
        let back: Holder = toml::from_str(&text).unwrap();
        assert_eq!(back, held);
    }

    #[test]
    fn groups_and_options_are_matched_by_name_in_an_installer_put_in_another_order() {
        let c = choices();
        // The new version has the steps the other way round, more options, and other case.
        let mut inst = installer(vec![
            InstallerStep {
                step: "Extras".into(),
                groups: vec![group("Extras/Bits", false, &["glow", "Sound", "Patch"])],
            },
            InstallerStep {
                step: "Textures".into(),
                groups: vec![group("Textures/Size", true, &["4K", "1K", "2K"])],
            },
        ]);
        let Walk::Answers(answers) = walk(&c, &mut inst).unwrap() else {
            panic!("the walk asks")
        };
        assert_eq!(answers["Textures/Size"], ["2K"]);
        assert_eq!(
            answers["Extras/Bits"],
            ["Patch", "glow"],
            "the installer's spelling"
        );
    }

    #[test]
    fn an_option_the_installer_no_longer_has_asks_the_person_and_says_which() {
        let mut inst = installer(vec![
            InstallerStep {
                step: "Textures".into(),
                groups: vec![group("Textures/Size", true, &["2K", "4K"])],
            },
            InstallerStep {
                step: "Extras".into(),
                groups: vec![group("Extras/Bits", false, &["Patch", "Glow v2"])],
            },
        ]);
        let walked = walk(&choices(), &mut inst).unwrap();
        let Walk::Ask(why) = walked else {
            panic!("a stale option is not guessed: {walked:?}")
        };
        assert_eq!(
            why,
            [Mismatch::Stale {
                group: "Extras/Bits".into(),
                missing: vec!["Glow".into()]
            }]
        );
        assert!(why[0].to_string().contains("`Glow`"));
    }

    #[test]
    fn a_new_question_is_asked_unless_the_installer_settles_it_itself() {
        let steps = vec![
            InstallerStep {
                step: "Textures".into(),
                groups: vec![
                    group("Textures/Size", true, &["2K", "4K"]),
                    group("Textures/Normals", true, &["Sharp", "Soft"]),
                ],
            },
            InstallerStep {
                step: "Extras".into(),
                groups: vec![group("Extras/Bits", false, &["Patch", "Glow"])],
            },
        ];
        let mut asks = installer(steps.clone());
        assert_eq!(
            walk(&choices(), &mut asks).unwrap(),
            Walk::Ask(vec![Mismatch::New {
                group: "Textures/Normals".into()
            }])
        );
        let mut settles = installer(steps);
        settles
            .settles
            .insert("Textures/Normals".into(), vec!["Soft".into()]);
        let Walk::Answers(a) = walk(&choices(), &mut settles).unwrap() else {
            panic!("settled by the installer")
        };
        assert_eq!(a["Textures/Normals"], ["Soft"]);
    }

    #[test]
    fn a_locked_option_rules_out_the_other_options_of_a_group_of_one() {
        let c = choices();
        let locks = c.locks(&group("Textures/Size", true, &["2K", "4K"]));
        assert_eq!(locks.len(), 2);
        assert_eq!((locks[0].option.as_str(), locks[0].conflict), ("2K", false));
        assert_eq!((locks[1].option.as_str(), locks[1].conflict), ("4K", true));
        assert_eq!(locks[1].reason, "The LOD uses these textures.");
        assert!(
            c.locks(&group("Textures/Size", false, &["2K", "4K"]))
                .iter()
                .all(|l| !l.conflict),
            "in a group of any, a locked option rules nothing out"
        );
        assert!(
            c.locks(&group("Textures/Size", true, &["4K"])).is_empty(),
            "a locked option the installer lacks locks nothing"
        );
    }

    #[test]
    fn answers_other_than_the_recommended_ones_are_custom() {
        let c = choices();
        let mut a = c.answers();
        assert!(!c.is_custom(&a));
        a.insert("Extras/Bits".into(), vec!["glow".into(), "patch".into()]);
        assert!(!c.is_custom(&a), "order and case do not count");
        a.insert("Extras/Bits".into(), vec!["Patch".into()]);
        assert!(c.is_custom(&a));
    }

    #[test]
    fn answers_become_choices_that_keep_the_notes_of_the_options_still_chosen() {
        let mut a = Answers::new();
        a.insert("Textures/Size".into(), vec!["2K".into()]);
        a.insert("Extras/Bits".into(), vec!["Patch".into()]);
        let c = Choices::from_answers(&a, Some(&choices()));
        assert_eq!(c.message.as_deref(), Some("Set up for the look."));
        let size = c.choice_for("Textures/Size").unwrap();
        assert!(size.options[0].locked);
        assert_eq!(c.answers(), a);
        let bare = Choices::from_answers(&a, None);
        assert!(bare.message.is_none());
        assert!(!bare.choice_for("Textures/Size").unwrap().options[0].locked);
    }

    #[test]
    fn a_repeated_group_name_gets_the_installers_numbering() {
        let c = Choices {
            message: None,
            choices: vec![
                GroupChoice {
                    step: "Main".into(),
                    group: "Pick".into(),
                    options: vec![opt("A")],
                },
                GroupChoice {
                    step: "Main".into(),
                    group: "Pick".into(),
                    options: vec![opt("B")],
                },
            ],
        };
        assert_eq!(c.ids(), ["Main/Pick", "Main/Pick #2"]);
        let back = Choices::from_answers(&c.answers(), None);
        assert_eq!(back.ids(), c.ids());
    }

    #[test]
    fn a_locked_option_must_say_why() {
        let mut c = choices();
        c.choices[0].options[0].reason = None;
        c.choices[1].options.push(opt("patch"));
        let mut out = Vec::new();
        c.problems("m", &mut out);
        assert_eq!(out.len(), 2, "{out:?}");
        assert!(out[0].contains("does not say why"));
        assert!(out[1].contains("twice"));
    }

    #[test]
    fn explore_shows_every_step_with_what_is_chosen_where_from_and_why() {
        let mut inst = installer(vec![
            InstallerStep {
                step: "Textures".into(),
                groups: vec![
                    group("Textures/Size", true, &["2K", "4K"]),
                    group("Textures/Normals", true, &["Sharp", "Soft"]),
                ],
            },
            InstallerStep {
                step: "Extras".into(),
                groups: vec![group("Extras/Bits", false, &["Patch", "Glow v2"])],
            },
        ]);
        let steps = explore(&choices(), &mut inst).unwrap();
        assert_eq!(
            steps.len(),
            2,
            "the walk goes on past a group the list does not answer"
        );
        let size = &steps[0].groups[0];
        assert_eq!(size.source, Source::Baked);
        let two_k = size.options.iter().find(|o| o.name == "2K").unwrap();
        assert!(two_k.chosen);
        assert_eq!(two_k.why.as_deref(), Some("The LOD is built from 2K."));
        assert!(two_k.lock.as_ref().is_some_and(|l| !l.conflict));
        let four_k = size.options.iter().find(|o| o.name == "4K").unwrap();
        assert!(!four_k.chosen && four_k.lock.as_ref().is_some_and(|l| l.conflict));
        assert_eq!(steps[0].groups[1].source, Source::Default);
        let bits = &steps[1].groups[0];
        assert_eq!(bits.source, Source::Stale);
        assert_eq!(bits.missing, ["Glow"]);
    }
}
