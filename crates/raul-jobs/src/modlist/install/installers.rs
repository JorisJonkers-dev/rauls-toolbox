// SPDX-License-Identifier: GPL-3.0-only

//! What the installer of a Mod is answered: with the answers of the person, or with those of the list. Nothing is
//! guessed, so a Mod whose installer asks something else waits.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use raul_modlist::ModEntry;
use raul_modlist::fomod::{Answers, Choices, Walk, walk};
use raul_modlist::progress::{Plugins, Seen};
use serde::{Deserialize, Serialize};

use super::super::scope::Scope;

/// What a Mod goes in with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Answer {
    /// Its archive asks nothing.
    Nothing,
    /// Its installer gets these answers.
    With(Answers),
    /// Its installer asks something that nobody answered: what.
    Waits(String),
    /// Its archive cannot be read: why.
    Unread(String),
}

/// What an installer was asked with. Another plugin that is active can change what it asks.
#[derive(Debug, Clone, PartialEq, Eq)]
struct With {
    choices: Choices,
    plugins: Plugins,
}

/// What an archive said. None for the second when it asks nothing, whatever it is asked with.
type Said = (Seen, Option<(With, Answer)>);

/// The answers of the archives that were read. An archive is unpacked to ask it, and a person looks at a plan before a
/// yes, so without this each one would be unpacked again for the yes.
#[derive(Debug, Default)]
pub struct Installers(Mutex<Vec<Said>>);

impl Installers {
    /// What the Mod `entry` goes in with from `archive`. With `ask`, the answers of the list do not count.
    pub fn answer(&self, scope: &Scope, entry: &ModEntry, archive: &Path, ask: bool) -> Answer {
        let own = scope.own.mods.get(&entry.id);
        let choices = own.or(entry.fomod.as_ref());
        let with = With {
            choices: choices.cloned().unwrap_or_default(),
            plugins: Plugins::of(&scope.root, &scope.profile),
        };
        match self.said(scope, archive, with) {
            Answer::With(_) if ask && own.is_none() && entry.fomod.is_some() => Answer::Waits(
                "its installer asks something, and you want to answer for yourself".to_owned(),
            ),
            said => said,
        }
    }

    fn said(&self, scope: &Scope, archive: &Path, with: With) -> Answer {
        let seen = Seen::of(archive);
        let known = |said: &Said| {
            (Some(&said.0) == seen.as_ref()).then(|| match &said.1 {
                None => Some(Answer::Nothing),
                Some((then, answer)) => (*then == with).then(|| answer.clone()),
            })?
        };
        let kept = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(answer) = kept().iter().find_map(known) {
            return answer;
        }
        let answer = ask(scope, archive, &with.choices);
        if let (Some(seen), false) = (seen, matches!(answer, Answer::Unread(_))) {
            let with = (answer != Answer::Nothing).then(|| (with, answer.clone()));
            let mut kept = kept();
            kept.retain(|said| !said.0.is_of(archive));
            kept.push((seen, with));
        }
        answer
    }
}

fn ask(scope: &Scope, archive: &Path, choices: &Choices) -> Answer {
    let mut asked = match scope.ask(archive) {
        Ok(asked) if asked.asks() => asked,
        Ok(_) => return Answer::Nothing,
        Err(why) => return Answer::Unread(why),
    };
    match walk(choices, &mut asked) {
        Ok(Walk::Answers(answers)) => Answer::With(answers),
        Ok(Walk::Ask(open)) => {
            let open: Vec<String> = open.iter().map(ToString::to_string).collect();
            Answer::Waits(open.join("; "))
        }
        Err(why) => Answer::Unread(format!("its installer cannot be read: {why}")),
    }
}
