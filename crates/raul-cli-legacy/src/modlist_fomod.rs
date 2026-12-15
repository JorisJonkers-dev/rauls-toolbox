// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The FOMOD choices of a Mod list at install time (ADR-0034): nvmod's FOMOD session behind
//! [`raul_modlist::fomod::Installer`], the recommended answers a Mod of the list installs with, the answers a Mod was
//! installed with (nvmod keeps them in `.nvmod/fomod-answers.json`), and whether those leave the recommended set.

use std::path::{Path, PathBuf};

use nvmod_install::{ANSWERS_PATH, FomodEvent, GroupKind, LimitOverrides, Limits, Session};
use nvmod_instance::{NvmodInstance, find_ci};
use raul_modlist::fomod::{
    Answers, Choices, Event, InstallerGroup, InstallerOption, InstallerStep, Walk, walk,
};
use raul_modlist::{ModEntry, ModList};

/// How a list install treats the Mods whose installer asks questions: `--fomod recommended|ask`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Mode {
    /// The recommended choices are applied; a Mod they no longer match waits for the person.
    #[default]
    Recommended,
    /// Every Mod with an installer that asks waits for the person, the recommended choices ready to be ticked.
    Ask,
}

impl Mode {
    pub(crate) fn parse(word: &str) -> Result<Mode, String> {
        match word {
            "recommended" => Ok(Mode::Recommended),
            "ask" => Ok(Mode::Ask),
            other => Err(format!("--fomod is recommended or ask, not {other}")),
        }
    }
}

/// What a Mod installs with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Prepared {
    /// Install it; with these answers when it has an installer the list answers.
    Install(Option<Answers>),
    /// It waits for the person; why, in a sentence.
    Ask(String),
}

/// Why a Mod whose installer asks waits, when the list has no choices for it.
pub(crate) const NO_CHOICES: &str =
    "its installer asks questions and the collection stores no choices for it";
/// Why a Mod waits when the person asked to choose for each.
pub(crate) const ASK_EACH: &str = "its installer asks questions; you asked to choose for each mod";

/// nvmod's FOMOD session as the walk sees it.
pub(crate) struct SessionInstaller<'a>(pub(crate) &'a Session);

fn step_of(step: &nvmod_install::StepEvent) -> InstallerStep {
    InstallerStep {
        step: step.step.clone(),
        groups: step
            .groups
            .iter()
            .map(|g| InstallerGroup {
                id: g.id.clone(),
                name: g.name.clone(),
                one: matches!(
                    g.kind,
                    GroupKind::SelectExactlyOne | GroupKind::SelectAtMostOne
                ),
                decided: g.decided.as_ref().map(|d| d.selected.clone()),
                options: g
                    .options
                    .iter()
                    .map(|o| InstallerOption {
                        name: o.name.clone(),
                        usable: o.usable,
                        ticked: o.selected,
                        description: o.description.clone(),
                        image: o.image.clone(),
                    })
                    .collect(),
            })
            .collect(),
    }
}

impl raul_modlist::fomod::Installer for SessionInstaller<'_> {
    fn next(&mut self, answers: &Answers, every_choice: bool) -> Result<Event, String> {
        match self.0.next_with(answers, &Answers::new(), every_choice)? {
            FomodEvent::Step(step) => Ok(Event::Step(step_of(&step))),
            FomodEvent::Plan(_) => Ok(Event::Done),
        }
    }
}

/// What the Mod `entry` of a list installs with from `archive` into `profile`: its recommended answers when the list
/// has choices for it and they still match, else it waits (with why). A Mod with no choices installs as before, and its
/// installer's own questions are found by the install.
pub(crate) fn prepare(
    root: &Path,
    profile: &str,
    archive: &Path,
    entry: &ModEntry,
    mode: Mode,
) -> Prepared {
    let Some(choices) = &entry.fomod else {
        return Prepared::Install(None);
    };
    let session = NvmodInstance::open_read_only(root)
        .map_err(|e| e.to_string())
        .and_then(|instance| {
            Session::open(
                &instance,
                profile,
                archive,
                Limits::with_overrides(&LimitOverrides::default()),
            )
        });
    // The install reads the archive again and says what is wrong with it.
    let Ok(session) = session else {
        return Prepared::Install(None);
    };
    if !session.is_fomod() {
        return Prepared::Install(None);
    }
    if mode == Mode::Ask {
        return Prepared::Ask(ASK_EACH.to_owned());
    }
    match walk(choices, &mut SessionInstaller(&session)) {
        Ok(Walk::Answers(answers)) => Prepared::Install(Some(answers)),
        Ok(Walk::Ask(mismatches)) => Prepared::Ask(format!(
            "its recommended choices no longer match: {}",
            mismatches
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        )),
        Err(why) => Prepared::Ask(format!("its installer could not be read: {why}")),
    }
}

/// The answers the Mod `name` was installed with, from nvmod's saved file; `None` when it has none.
pub(crate) fn saved_answers(root: &Path, name: &str) -> Option<Answers> {
    let folder = find_ci(&root.join("mods"), name).filter(|p| p.is_dir())?;
    let text = std::fs::read_to_string(folder.join(ANSWERS_PATH)).ok()?;
    let doc: serde_json::Value = serde_json::from_str(&text).ok()?;
    serde_json::from_value(doc.get("answers")?.clone()).ok()
}

/// The ids of the Mods of `list` the Instance has, installed with choices the list does not recommend.
pub(crate) fn custom_mods(root: &Path, list: &ModList) -> Vec<String> {
    list.mods
        .iter()
        .filter(|m| {
            m.fomod
                .as_ref()
                .zip(saved_answers(root, &m.name))
                .is_some_and(|(c, a)| c.is_custom(&a))
        })
        .map(|m| m.id.clone())
        .collect()
}

/// Gives each Mod of an exported `list` the choices its installer was answered with. A Mod that `notes` (a list the
/// Profile was installed from) also has keeps that list's message, `why`s and locks.
pub(crate) fn add_choices(list: &mut ModList, root: &Path, notes: Option<&ModList>) {
    for m in &mut list.mods {
        let Some(answers) = saved_answers(root, &m.name).filter(|a| !a.is_empty()) else {
            continue;
        };
        let from_notes = notes
            .and_then(|n| n.mods.iter().find(|x| x.name.eq_ignore_ascii_case(&m.name)))
            .and_then(|x| x.fomod.as_ref());
        m.fomod = Some(Choices::from_answers(&answers, from_notes));
    }
}

/// A scratch answers file the install reads, removed when dropped.
pub(crate) struct AnswersFile(pub(crate) PathBuf);

impl AnswersFile {
    pub(crate) fn write(answers: &Answers) -> Result<AnswersFile, String> {
        static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "raul-modlist-answers-{}-{n}.json",
            std::process::id()
        ));
        let text = serde_json::to_string(&serde_json::json!({ "answers": answers }))
            .map_err(|e| e.to_string())?;
        std::fs::write(&path, text).map_err(|e| e.to_string())?;
        Ok(AnswersFile(path))
    }
}

impl Drop for AnswersFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_is_recommended_or_ask() {
        assert_eq!(Mode::parse("ask"), Ok(Mode::Ask));
        assert_eq!(Mode::parse("recommended"), Ok(Mode::Recommended));
        assert!(Mode::parse("guess").is_err());
        assert_eq!(Mode::default(), Mode::Recommended);
    }

    #[test]
    fn an_answers_file_is_removed_when_dropped() {
        let mut a = Answers::new();
        a.insert("Look/Style".into(), vec!["Fancy".into()]);
        let file = AnswersFile::write(&a).unwrap();
        let path = file.0.clone();
        let back = nvmod_install::read_answers(&path).unwrap();
        assert_eq!(back, a);
        drop(file);
        assert!(!path.exists());
    }
}
