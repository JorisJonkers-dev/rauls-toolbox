// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The toolkit-free state of installing a Mod from an archive, the dialog of the Mods page: the archive chosen from
//! the ones found, the plan that asks the FOMOD's questions when there are any (page by page), the review of what the
//! install will do, the install itself and how it ended.
//!
//! The first step is a plan (`raul install <archive> --dry-run`): nothing is written. An archive with no questions
//! goes to the review. One with questions shows them a page at a time, and when the last page is answered a second
//! plan with the answers (a file that maps each question to the options chosen) tells what the install would add. The
//! install runs from the review. A stop or a refusal leaves the mod list as it was.

use super::collection_fomod::{PageRules, Recommended, Use};
use super::settings::Command;
use crate::wizard::{AnswerError, FomodQuestion, FomodWizard, GroupRule, OptionKind};
use std::collections::BTreeMap;

/// `raul install <archive> --instance <dir> [--answers <file>] [--after <separator>] [--dry-run]`: with `--after`
/// the Mod is listed right below that separator, which is the first place of the group under it, in the one change
/// that installs it.
pub fn install_command(
    instance: &str,
    archive: &str,
    answers: Option<&str>,
    spot: &crate::mod_groups::Install,
    dry_run: bool,
) -> Command {
    let mut words = vec!["install", archive, "--instance", instance];
    if let Some(file) = answers {
        words.extend(["--answers", file]);
    }
    if let crate::mod_groups::Install::After(separator) = spot {
        words.extend(["--after", separator]);
    }
    if dry_run {
        words.push("--dry-run");
    }
    Command::write("install", 1, &words)
}

/// The text a person reads for why `archive` did not install, where nvmod's own words would mislead: a RAR archive of
/// a kind the reader refuses (encrypted, split into volumes, or an old or self-extracting kind), and install options
/// that pick no files. Any other reason is kept as it is.
#[must_use]
pub fn plain_reason(archive: &str, why: &str) -> String {
    let refused = [
        "encrypted",
        "another volume",
        "multi-volume",
        "not an archive nvmod can read",
    ];
    let rar =
        archive.to_ascii_lowercase().ends_with(".rar") && refused.iter().any(|r| why.contains(r));
    if rar {
        "This RAR archive is encrypted, split into parts or of an old kind, which the Toolbox can't open.".to_owned()
    } else if why.contains("holds no files to install") {
        "The options chosen install no files. Choose at least one option that installs something."
            .to_owned()
    } else {
        why.to_owned()
    }
}

/// The archive extensions the downloads list offers.
pub const ARCHIVE_EXTENSIONS: [&str; 4] = ["zip", "7z", "rar", "fomod"];

/// Whether a file name looks like a Mod archive.
pub fn is_archive(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| {
        ARCHIVE_EXTENSIONS
            .iter()
            .any(|e| ext.eq_ignore_ascii_case(e))
    })
}

/// Where the install is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    /// Nothing is open.
    #[default]
    Closed,
    /// The archive is being chosen.
    Choosing,
    /// A collection recommends install options for the Mod: its message, the options and why, and the choice between
    /// using them and choosing (ADR-0034).
    Prompt,
    /// A plan runs: the archive is being read.
    Planning,
    /// The archive asks questions, a page at a time.
    Asking,
    /// What the install will do is shown; Install starts it.
    Reviewing,
    /// The install runs.
    Installing,
    /// A stop was asked; the job ends at its next safe point.
    Stopping,
    /// The install did not happen.
    Failed,
}

/// One archive of the list the dialog offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archive {
    /// Its full path.
    pub path: String,
    /// Its file name.
    pub name: String,
    /// Its size in bytes.
    pub size: u64,
    /// Whether it has install options (a FOMOD): `None` when the archive could not be looked into.
    pub options: Option<bool>,
    /// Whether a Mod in the Instance came from it.
    pub installed: bool,
}

/// What the install will add, as the plan reports it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    /// The Mod's folder name.
    pub name: String,
    /// The version the archive's name carries, when it does.
    pub version: Option<String>,
    /// The plugins it will turn on.
    pub plugins: Vec<String>,
    /// How many files the Mod will hold.
    pub files: usize,
}

/// What an installed Mod is, for the line that says so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// The Mod's folder name.
    pub name: String,
    /// How many files it has.
    pub files: usize,
    /// The plugins it activated.
    pub plugins: Vec<String>,
}

/// Why the install did not happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The archive cannot be read: damaged, cut short or not an archive.
    Damaged,
    /// The person stopped it.
    Stopped,
    /// Refused or failed for another reason, which the problem line gives.
    Other,
}

/// A group the installer settled without asking, shown locked with its reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locked {
    /// The group's name.
    pub group: String,
    /// The options chosen for it.
    pub selected: Vec<String>,
    /// Why this was unambiguous.
    pub reason: String,
}

/// The page on show.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PageInfo {
    /// The step's name.
    pub step: String,
    /// The groups the installer settled.
    pub locked: Vec<Locked>,
}

/// A page that was answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DonePage {
    /// The page as it was shown.
    pub info: PageInfo,
    /// Its groups.
    pub questions: Vec<FomodQuestion>,
    /// What was answered for each, an empty list included where no option was chosen.
    pub answers: BTreeMap<String, Vec<String>>,
}

/// The install options a collection recommends for the Mod being installed, and how the person goes on with them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Collection {
    /// What the collection recommends.
    pub rec: Recommended,
    /// The person's choice at the prompt.
    pub using: Use,
    /// The recommendation laid over the page on show.
    pub rules: PageRules,
}

/// The state of the install.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct State {
    /// Where it is.
    pub phase: Phase,
    /// The archive path as typed or picked.
    pub archive: String,
    /// The archives found.
    pub found: Vec<Archive>,
    /// The groups of the page on show, and the rule check of its answers.
    pub questions: Option<FomodWizard>,
    /// What is ticked now on the page on show: question id to the option names.
    pub chosen: BTreeMap<String, Vec<String>>,
    /// The page on show: its step and the groups the installer settled.
    pub page: Option<PageInfo>,
    /// The pages that were answered, in the order they were shown; the one on show is not among them. Their
    /// answers are the ones that are sent, so an answer to a page that is not shown never is.
    pub done: Vec<DonePage>,
    /// What the pages that are not shown now were answered, to show ticked if such a page comes again.
    pub previous: BTreeMap<String, Vec<String>>,
    /// The answers of the plan: what the installer counted, which the install is given.
    pub plan_answers: Option<BTreeMap<String, Vec<String>>>,
    /// Why the choices of the page were refused, in plain words.
    pub refused: Option<String>,
    /// What the review shows.
    pub plan: Option<Plan>,
    /// The group the Mod goes into, or `None` for the ungrouped Mods.
    pub group: Option<String>,
    /// The Mod that was installed.
    pub installed: Option<Installed>,
    /// Why it failed: the command's last words.
    pub problem: Option<String>,
    /// How it failed.
    pub failure: Option<Failure>,
    /// The collection's recommended options, when the Mod is one of a collection that has them.
    pub collection: Option<Collection>,
}

impl State {
    /// The chooser opens with the archives found.
    pub fn open(&mut self, found: Vec<Archive>) {
        *self = State {
            phase: Phase::Choosing,
            archive: std::mem::take(&mut self.archive),
            found,
            ..State::default()
        };
    }

    /// The install is put away.
    pub fn close(&mut self) {
        *self = State::default();
    }

    /// Picks `path` as the archive.
    pub fn pick(&mut self, path: &str) {
        path.clone_into(&mut self.archive);
    }

    /// The archive chosen, without the spaces around it.
    pub fn archive_path(&self) -> &str {
        self.archive.trim()
    }

    /// The entry of the archive chosen, when it is one of the found.
    pub fn archive_entry(&self) -> Option<&Archive> {
        self.found.iter().find(|a| a.path == self.archive_path())
    }

    /// Whether Next may start: an archive is named, nothing runs, and it is not one an Installed tag marks.
    pub fn can_start(&self) -> bool {
        matches!(self.phase, Phase::Choosing | Phase::Failed)
            && !self.archive_path().is_empty()
            && !self.archive_entry().is_some_and(|a| a.installed)
    }

    /// The plan starts.
    pub fn planning(&mut self) {
        self.phase = Phase::Planning;
        self.installed = None;
        self.problem = None;
        self.failure = None;
    }

    /// A page of the installer shows. `ticked` is what to show ticked in each group (the engine's: the answers
    /// given, what the earlier picks were, else what the author marks), and `locked` the groups it settled.
    pub fn asking(
        &mut self,
        info: PageInfo,
        questions: Vec<FomodQuestion>,
        ticked: &BTreeMap<String, Vec<String>>,
    ) {
        self.phase = Phase::Asking;
        self.refused = None;
        self.plan = None;
        self.chosen = questions
            .iter()
            .map(|q| (q.id.clone(), ticked.get(&q.id).cloned().unwrap_or_default()))
            .collect();
        if let Some(c) = self.collection.as_mut() {
            c.rules = c.rec.page(&questions);
            for (id, ticked) in &c.rules.ticked {
                if let Some(picked) = self.chosen.get_mut(id) {
                    picked.clone_from(ticked);
                }
            }
            for f in &c.rules.fixed {
                let picked = self.chosen.entry(f.id.clone()).or_default();
                picked.retain(|n| *n != f.option);
                if !f.conflict {
                    picked.push(f.option.clone());
                }
            }
        }
        self.questions = Some(FomodWizard::new(questions));
        self.page = Some(info);
    }

    /// The prompt of a collection's recommended options shows, before the archive is read.
    pub fn prompt(&mut self, rec: Recommended) {
        self.phase = Phase::Prompt;
        self.collection = Some(Collection {
            rec,
            using: Use::Recommended,
            rules: PageRules::default(),
        });
    }

    /// The person's choice at the prompt.
    pub fn using(&mut self, using: Use) {
        if let Some(c) = self.collection.as_mut() {
            c.using = using;
        }
    }

    /// Whether the page on show is answered by the recommendation alone: "Use recommended" was chosen and it answers
    /// every group of the page. A page with a stale option or a new question is shown.
    pub fn auto_ready(&self) -> bool {
        self.phase == Phase::Asking
            && self
                .collection
                .as_ref()
                .is_some_and(|c| c.using == Use::Recommended && c.rules.complete())
    }

    /// Why `option` of question `id` cannot be changed on the page on show: locked, or ruled out by a locked option.
    pub fn fixed(&self, id: &str, option: &str) -> Option<&super::collection_fomod::Fixed> {
        self.collection.as_ref()?.rules.fixed(id, option)
    }

    /// Whether the answers the install is given leave the collection's recommended set.
    pub fn is_custom(&self) -> bool {
        let answers = self.plan_answers.clone().unwrap_or_else(|| self.answers());
        self.collection
            .as_ref()
            .is_some_and(|c| c.rec.is_custom(&answers))
    }

    /// The number of the page on show, from 1.
    pub fn page_number(&self) -> usize {
        self.done.len() + 1
    }

    /// The groups of the page on show.
    pub fn page_questions(&self) -> Vec<&FomodQuestion> {
        self.questions
            .as_ref()
            .map_or_else(Vec::new, |w| w.questions().iter().collect())
    }

    /// Every answer of the pages that are shown: the ones answered, never one of a page that went away.
    pub fn answers(&self) -> BTreeMap<String, Vec<String>> {
        self.done.iter().flat_map(|p| p.answers.clone()).collect()
    }

    /// Ticks or clears `option` of the question `id`. A choice of one replaces the one before it; an option that
    /// cannot be installed, or has to stay on, does not change.
    pub fn choose(&mut self, id: &str, option: &str, on: bool) {
        let Some(q) = self
            .questions
            .as_ref()
            .and_then(|w| w.questions().iter().find(|q| q.id == id))
        else {
            return;
        };
        let Some(o) = q.options.iter().find(|o| o.name == option) else {
            return;
        };
        if o.kind == Some(OptionKind::NotUsable) || q.rule == GroupRule::SelectAll {
            return;
        }
        if o.kind == Some(OptionKind::Required) && !on {
            return;
        }
        if self.fixed(id, option).is_some() {
            return;
        }
        let one = matches!(
            q.rule,
            GroupRule::SelectExactlyOne | GroupRule::SelectAtMostOne
        );
        let picked = self.chosen.entry(id.to_owned()).or_default();
        if on {
            if one {
                picked.clear();
            }
            if !picked.iter().any(|n| n == option) {
                picked.push(option.to_owned());
            }
        } else {
            picked.retain(|n| n != option);
        }
        self.refused = None;
    }

    /// Whether `option` of the question `id` is ticked.
    pub fn is_chosen(&self, id: &str, option: &str) -> bool {
        self.chosen
            .get(id)
            .is_some_and(|c| c.iter().any(|n| n == option))
    }

    /// Checks the choices of the page on show against each group's rule. Returns the first group that breaks its
    /// rule, with why; with no fault the page is answered and its answers join the others.
    ///
    /// # Errors
    /// The group's name and the [`AnswerError`] of the first group that breaks its rule.
    pub fn confirm_page(&mut self) -> Result<BTreeMap<String, Vec<String>>, (String, AnswerError)> {
        let questions: Vec<FomodQuestion> = self.page_questions().into_iter().cloned().collect();
        let Some(w) = self.questions.as_mut() else {
            return Ok(self.answers());
        };
        for q in &questions {
            let picked = self.chosen.get(&q.id).cloned().unwrap_or_default();
            let names: Vec<&str> = picked.iter().map(String::as_str).collect();
            w.answer(&q.id, &names).map_err(|e| (q.group.clone(), e))?;
        }
        self.refused = None;
        let answers = questions
            .iter()
            .map(|q| {
                (
                    q.id.clone(),
                    self.chosen.get(&q.id).cloned().unwrap_or_default(),
                )
            })
            .collect();
        self.done.push(DonePage {
            info: self.page.take().unwrap_or_default(),
            questions,
            answers,
        });
        self.questions = None;
        self.chosen.clear();
        Ok(self.answers())
    }

    /// Takes the last answered page back as the page on show, its answers ticked again. What the page on show was
    /// picked stays as `previous`, so the page shows it again if it comes back. Returns false when no page was
    /// answered.
    fn reopen_last(&mut self) -> bool {
        let Some(last) = self.done.pop() else {
            return false;
        };
        for (id, picked) in std::mem::take(&mut self.chosen) {
            self.previous.insert(id, picked);
        }
        self.chosen = last.answers;
        if let Some(c) = self.collection.as_mut() {
            c.rules = c.rec.page(&last.questions);
        }
        self.questions = Some(FomodWizard::new(last.questions));
        self.page = Some(last.info);
        self.phase = Phase::Asking;
        self.refused = None;
        true
    }

    /// Back one page, its answers ticked again; on the first page the chooser is shown again. Returns whether the
    /// chooser is shown.
    pub fn back_page(&mut self) -> bool {
        self.refused = None;
        if self.reopen_last() {
            return false;
        }
        self.phase = Phase::Choosing;
        self.questions = None;
        self.page = None;
        self.chosen.clear();
        self.previous.clear();
        true
    }

    /// The plan, with or without answers, says what the install does.
    pub fn reviewing(&mut self, plan: Plan) {
        self.phase = Phase::Reviewing;
        self.plan = Some(plan);
    }

    /// Back from the review: to the last page of questions, or to the chooser when there were none.
    pub fn back_from_review(&mut self) {
        self.plan = None;
        self.plan_answers = None;
        self.refused = None;
        if !self.reopen_last() {
            self.phase = Phase::Choosing;
        }
    }

    /// The install starts.
    pub fn installing(&mut self) {
        self.phase = Phase::Installing;
        self.problem = None;
        self.failure = None;
    }

    /// Stop was asked.
    pub fn stopping(&mut self) {
        if matches!(self.phase, Phase::Planning | Phase::Installing) {
            self.phase = Phase::Stopping;
        }
    }

    /// The Mod is installed: the dialog goes away, and what was installed stays for the line that says so.
    pub fn done(&mut self, installed: Installed) {
        *self = State {
            installed: Some(installed),
            ..State::default()
        };
    }

    /// The install did not happen; the mod list is as it was.
    pub fn failed(&mut self, why: String, failure: Failure) {
        let why = match plain_reason(self.archive_path(), &why) {
            same if same == why => why,
            plain => plain,
        };
        self.phase = Phase::Failed;
        self.questions = None;
        self.page = None;
        self.done.clear();
        self.previous.clear();
        self.plan_answers = None;
        self.chosen.clear();
        self.plan = None;
        self.problem = Some(why);
        self.failure = Some(failure);
    }

    /// Whether a command of the install runs.
    pub fn busy(&self) -> bool {
        matches!(
            self.phase,
            Phase::Planning | Phase::Installing | Phase::Stopping
        )
    }

    /// The answers file's text: what the plan counted, when the archive has install options.
    pub fn answers_text(&self) -> Option<String> {
        self.plan_answers
            .as_ref()
            .and_then(|a| serde_json::to_string(a).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wizard::FomodOption;

    fn option(name: &str, kind: Option<OptionKind>) -> FomodOption {
        FomodOption {
            name: name.into(),
            description: String::new(),
            kind,
        }
    }

    fn question(step: &str, group: &str, rule: GroupRule, min: usize, max: usize) -> FomodQuestion {
        FomodQuestion {
            id: format!("{step}/{group}"),
            step: step.into(),
            group: group.into(),
            rule,
            min,
            max,
            options: vec![
                option("Plain", None),
                option("Fancy", Some(OptionKind::Recommended)),
            ],
        }
    }

    fn info(step: &str) -> PageInfo {
        PageInfo {
            step: step.into(),
            locked: Vec::new(),
        }
    }

    /// The page Main with two groups, as the engine shows it: nothing ticked yet.
    fn two_groups() -> State {
        let mut s = State::default();
        s.open(vec![]);
        s.asking(
            info("Main"),
            vec![
                question("Main", "Look", GroupRule::SelectExactlyOne, 1, 1),
                question("Main", "Extras", GroupRule::SelectAny, 0, 2),
            ],
            &BTreeMap::new(),
        );
        s
    }

    fn ticked(id: &str, names: &[&str]) -> BTreeMap<String, Vec<String>> {
        BTreeMap::from([(
            id.to_owned(),
            names.iter().map(|n| (*n).to_owned()).collect(),
        )])
    }

    fn archive(name: &str, installed: bool) -> Archive {
        Archive {
            path: format!("/d/{name}"),
            name: name.into(),
            size: 5,
            options: None,
            installed,
        }
    }

    #[test]
    fn the_command_names_the_archive_first_and_the_flags_after() {
        let c = install_command(
            "/i",
            "/d/a b.zip",
            Some("/t/answers.json"),
            &crate::mod_groups::Install::Top,
            true,
        );
        assert_eq!(
            c.words,
            [
                "install",
                "/d/a b.zip",
                "--instance",
                "/i",
                "--answers",
                "/t/answers.json",
                "--dry-run"
            ]
        );
        assert_eq!(c.rest()[0], "/d/a b.zip");
        assert!(c.writes);
        let plain = install_command(
            "/i",
            "/d/a.zip",
            None,
            &crate::mod_groups::Install::Top,
            false,
        );
        assert_eq!(plain.words, ["install", "/d/a.zip", "--instance", "/i"]);
        let placed = install_command(
            "/i",
            "/d/a.zip",
            None,
            &crate::mod_groups::Install::After("Fixes_separator".to_owned()),
            false,
        );
        assert_eq!(
            placed.words,
            [
                "install",
                "/d/a.zip",
                "--instance",
                "/i",
                "--after",
                "Fixes_separator"
            ],
            "installed in one change, first in the group under that separator"
        );
    }

    #[test]
    fn archives_are_told_by_their_extension() {
        assert!(is_archive("Mod.ZIP"));
        assert!(is_archive("a.7z"));
        assert!(!is_archive("notes.txt"));
        assert!(!is_archive("zip"));
    }

    #[test]
    fn an_archive_that_is_installed_cannot_be_started_and_an_unlisted_path_can() {
        let mut s = State::default();
        assert!(!s.can_start());
        s.open(vec![archive("a.zip", true), archive("b.zip", false)]);
        s.pick("/d/a.zip");
        assert!(!s.can_start());
        s.pick(" /d/b.zip ");
        assert!(s.can_start());
        assert_eq!(s.archive_entry().unwrap().name, "b.zip");
        s.pick("/elsewhere/typed.zip");
        assert!(s.can_start());
        assert!(s.archive_entry().is_none());
        s.pick("  ");
        assert!(!s.can_start());
    }

    #[test]
    fn opening_again_keeps_the_archive_and_clears_the_rest() {
        let mut s = State::default();
        s.open(vec![]);
        s.pick("/d/a.zip");
        s.failed("no".into(), Failure::Other);
        s.open(vec![archive("b.zip", false)]);
        assert_eq!(s.archive, "/d/a.zip");
        assert!(s.problem.is_none() && s.failure.is_none());
        assert_eq!(s.found.len(), 1);
    }

    #[test]
    fn a_page_shows_its_groups_ticked_as_the_engine_says_and_is_number_one() {
        let mut s = State::default();
        s.open(vec![]);
        s.asking(
            info("Main"),
            vec![question("Main", "Look", GroupRule::SelectExactlyOne, 1, 1)],
            &ticked("Main/Look", &["Fancy"]),
        );
        assert_eq!(s.page_number(), 1);
        assert_eq!(s.page_questions().len(), 1);
        assert!(s.is_chosen("Main/Look", "Fancy"));
        assert!(State::default().page_questions().is_empty());
    }

    #[test]
    fn a_choice_of_one_replaces_the_one_before_and_a_choice_of_any_adds() {
        let mut s = two_groups();
        s.choose("Main/Look", "Plain", true);
        s.choose("Main/Look", "Fancy", true);
        assert!(!s.is_chosen("Main/Look", "Plain"));
        assert!(s.is_chosen("Main/Look", "Fancy"));
        s.choose("Main/Extras", "Plain", true);
        s.choose("Main/Extras", "Fancy", true);
        assert!(s.is_chosen("Main/Extras", "Plain") && s.is_chosen("Main/Extras", "Fancy"));
        s.choose("Main/Extras", "Plain", false);
        assert!(!s.is_chosen("Main/Extras", "Plain"));
        s.choose("Main/Extras", "Fancy", true);
        assert_eq!(s.chosen["Main/Extras"], ["Fancy"]);
        s.choose("nothing", "Plain", true);
        s.choose("Main/Look", "Nope", true);
        assert!(!s.is_chosen("nothing", "Plain"));
    }

    #[test]
    fn an_option_that_has_to_stay_on_or_cannot_be_used_does_not_change() {
        let mut s = State::default();
        s.open(vec![]);
        let mut q = question("Main", "Core", GroupRule::SelectAny, 0, 3);
        q.options = vec![
            option("Base", Some(OptionKind::Required)),
            option("Broken", Some(OptionKind::NotUsable)),
            option("Extra", None),
        ];
        let mut all = question("Main", "All", GroupRule::SelectAll, 0, 3);
        all.options = vec![option("One", None), option("Two", None)];
        s.asking(info("Main"), vec![q, all], &ticked("Main/Core", &["Base"]));
        s.chosen
            .insert("Main/All".into(), vec!["One".into(), "Two".into()]);
        assert!(s.is_chosen("Main/Core", "Base"));
        assert!(s.is_chosen("Main/All", "One") && s.is_chosen("Main/All", "Two"));
        s.choose("Main/Core", "Base", false);
        s.choose("Main/Core", "Broken", true);
        s.choose("Main/All", "One", false);
        assert!(s.is_chosen("Main/Core", "Base"));
        assert!(!s.is_chosen("Main/Core", "Broken"));
        assert!(s.is_chosen("Main/All", "One"));
    }

    #[test]
    fn a_page_that_breaks_its_rule_is_not_answered() {
        let mut s = two_groups();
        let (group, why) = s.confirm_page().unwrap_err();
        assert_eq!(group, "Look");
        assert_eq!(why, AnswerError::TooFew { min: 1 });
        assert!(s.done.is_empty(), "nothing was answered");
        s.choose("Main/Look", "Plain", true);
        let answers = s.confirm_page().unwrap();
        assert_eq!(answers["Main/Look"], ["Plain"]);
        assert_eq!(
            answers["Main/Extras"],
            Vec::<String>::new(),
            "a group that was left empty is answered with an empty list"
        );
        assert_eq!((s.done.len(), s.page_number()), (1, 2));
    }

    #[test]
    fn the_answers_of_a_page_that_is_not_shown_any_more_are_never_sent() {
        let mut s = two_groups();
        s.choose("Main/Look", "Plain", true);
        s.confirm_page().unwrap();
        // Page 2 is shown and answered.
        s.asking(
            info("Second"),
            vec![question(
                "Second",
                "Pick",
                GroupRule::SelectExactlyOne,
                1,
                1,
            )],
            &BTreeMap::new(),
        );
        s.choose("Second/Pick", "Fancy", true);
        let both = s.confirm_page().unwrap();
        assert_eq!(both.len(), 3);
        // Back to page 2, back to page 1: page 2's pick is only remembered, the answers are page 1's.
        assert!(!s.back_page());
        assert!(!s.back_page());
        assert_eq!(
            s.answers(),
            BTreeMap::new(),
            "no page is answered while page 1 is on show"
        );
        assert_eq!(s.previous["Second/Pick"], ["Fancy"]);
        assert!(
            s.is_chosen("Main/Look", "Plain"),
            "page 1 is ticked as it was"
        );
        // A changed pick on page 1: the answers sent are page 1's alone.
        s.choose("Main/Look", "Fancy", true);
        let again = s.confirm_page().unwrap();
        assert_eq!(
            again.keys().map(String::as_str).collect::<Vec<_>>(),
            ["Main/Extras", "Main/Look"]
        );
        assert_eq!(again["Main/Look"], ["Fancy"]);
    }

    #[test]
    fn back_goes_a_page_and_then_to_the_chooser() {
        let mut s = two_groups();
        s.choose("Main/Look", "Plain", true);
        s.confirm_page().unwrap();
        s.asking(
            info("Second"),
            vec![question("Second", "Pick", GroupRule::SelectAny, 0, 1)],
            &BTreeMap::new(),
        );
        assert!(!s.back_page());
        assert_eq!(s.page.as_ref().map(|p| p.step.as_str()), Some("Main"));
        assert!(s.back_page());
        assert_eq!(s.phase, Phase::Choosing);
        assert!(s.questions.is_none() && s.chosen.is_empty() && s.previous.is_empty());
    }

    #[test]
    fn the_review_goes_back_to_the_last_page_or_the_chooser() {
        let mut s = two_groups();
        s.choose("Main/Look", "Plain", true);
        s.confirm_page().unwrap();
        s.reviewing(Plan::default());
        s.plan_answers = Some(BTreeMap::new());
        assert_eq!(s.phase, Phase::Reviewing);
        s.back_from_review();
        assert_eq!(s.phase, Phase::Asking);
        assert!(
            s.is_chosen("Main/Look", "Plain"),
            "the last page as it was answered"
        );
        assert!(s.plan_answers.is_none());
        let mut plain = State::default();
        plain.open(vec![]);
        plain.reviewing(Plan::default());
        plain.back_from_review();
        assert_eq!(plain.phase, Phase::Choosing);
        assert!(plain.plan.is_none());
    }

    #[test]
    fn the_install_is_given_the_answers_the_plan_counted() {
        let mut s = State::default();
        assert_eq!(s.answers_text(), None, "an archive with no install options");
        s.plan_answers = Some(ticked("Main/Look", &["Plain"]));
        assert_eq!(s.answers_text().unwrap(), r#"{"Main/Look":["Plain"]}"#);
    }

    #[test]
    fn the_steps_follow_each_other_and_a_stop_or_failure_keeps_the_archive() {
        let mut s = State::default();
        s.open(vec![]);
        s.pick("/d/a.zip");
        s.planning();
        assert!(s.busy() && !s.can_start());
        s.stopping();
        assert_eq!(s.phase, Phase::Stopping);
        assert!(s.busy());
        s.failed("stopped".into(), Failure::Stopped);
        assert!(s.can_start() && !s.busy());
        assert_eq!(s.archive_path(), "/d/a.zip");
        assert_eq!(s.failure, Some(Failure::Stopped));
        s.installing();
        assert!(s.failure.is_none());
        s.stopping();
        s.done(Installed {
            name: "A".into(),
            files: 1,
            plugins: vec![],
        });
        assert_eq!(s.phase, Phase::Closed);
        assert_eq!(s.installed.as_ref().unwrap().name, "A");
        s.stopping();
        assert_eq!(s.phase, Phase::Closed);
    }

    fn collection_page() -> State {
        use crate::pages::collection_fomod::parse_choices;
        let rec = parse_choices(
            r#"{"mods":[{"id":"a","fomod":{"message":"Keep.","choices":[
              {"step":"Main","group":"Size","options":[{"name":"2K","locked":true,"reason":"The LOD uses it."}]},
              {"step":"Main","group":"Extras","options":[{"name":"Patch"}]}]}}]}"#,
        )
        .remove("a")
        .unwrap();
        let mut s = State::default();
        s.prompt(rec);
        let size = FomodQuestion {
            id: "Main/Size".into(),
            step: "Main".into(),
            group: "Size".into(),
            rule: GroupRule::SelectExactlyOne,
            min: 1,
            max: 1,
            options: vec![option("4K", None), option("2K", None)],
        };
        let extras = FomodQuestion {
            id: "Main/Extras".into(),
            step: "Main".into(),
            group: "Extras".into(),
            rule: GroupRule::SelectAny,
            min: 0,
            max: 2,
            options: vec![option("Patch", None), option("Glow", None)],
        };
        let mut ticked = BTreeMap::new();
        ticked.insert("Main/Size".to_owned(), vec!["4K".to_owned()]);
        s.asking(PageInfo::default(), vec![size, extras], &ticked);
        s
    }

    #[test]
    fn a_collection_page_ticks_the_recommended_options_over_the_installers_own() {
        let s = collection_page();
        assert!(s.is_chosen("Main/Size", "2K"));
        assert!(!s.is_chosen("Main/Size", "4K"));
        assert!(s.is_chosen("Main/Extras", "Patch"));
        assert!(s.auto_ready(), "use recommended answers the page by itself");
        assert!(!s.is_custom());
    }

    #[test]
    fn a_locked_option_cannot_be_unset_and_its_rival_cannot_be_chosen() {
        let mut s = collection_page();
        s.using(crate::pages::collection_fomod::Use::Mine);
        assert!(!s.auto_ready(), "choose myself shows the page");
        s.choose("Main/Size", "2K", false);
        assert!(s.is_chosen("Main/Size", "2K"), "locked");
        s.choose("Main/Size", "4K", true);
        assert!(!s.is_chosen("Main/Size", "4K"), "ruled out");
        assert!(s.fixed("Main/Size", "4K").is_some_and(|f| f.conflict));
        s.choose("Main/Extras", "Glow", true);
        assert!(s.is_chosen("Main/Extras", "Glow"));
        s.confirm_page().unwrap();
        assert!(s.is_custom(), "an option the collection did not recommend");
    }

    #[test]
    fn a_rar_archive_and_options_that_pick_no_files_are_said_plainly() {
        let refused = "This RAR archive is encrypted, split into parts or of an old kind, which the Toolbox can't open.";
        assert_eq!(
            plain_reason("/d/Stars.RAR", "Stars.RAR is not an archive nvmod can read"),
            refused
        );
        assert_eq!(
            plain_reason(
                "/d/a.rar",
                "`x` is encrypted; password-protected archives are not supported"
            ),
            refused
        );
        assert_eq!(
            plain_reason("/d/a.rar", "the disk is full"),
            "the disk is full",
            "a RAR is read now"
        );
        assert!(
            plain_reason("/d/a.7z", "the archive holds no files to install")
                .starts_with("The options chosen")
        );
        assert_eq!(
            plain_reason("/d/a.7z", "the disk is full"),
            "the disk is full"
        );
        let mut state = State::default();
        state.failed(
            "the archive holds no files to install".to_owned(),
            Failure::Other,
        );
        assert!(
            state
                .problem
                .unwrap()
                .starts_with("The options chosen install no files")
        );
    }
}
