// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! The person's own FOMOD choices for the Mods of a list, per Profile (ADR-0034): the "Installer choices" view saves
//! them here, never into the list's own file (a bundled list cannot be written, and a list is shared). Each Mod named
//! here installs with these choices instead of the list's; every option carries the why [`OWNERS_CHOICE`].
//!
//! The file lives in the Instance: `.raul/choices/<profile>/<list id>.toml`. Nothing here reads or writes it; the
//! command does, through [`path`], [`Overrides::parse`] and [`Overrides::to_toml`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ModList;
use crate::fomod::{Answers, Choices};

/// The schema line of the file.
pub const SCHEMA: &str = "raul-choices/1";

/// The why every option of an override carries.
pub const OWNERS_CHOICE: &str = "Owner's choice";

/// The file of `list`'s overrides for `profile` in the Instance `root`.
#[must_use]
pub fn path(root: &Path, profile: &str, list: &str) -> PathBuf {
    root.join(".raul")
        .join("choices")
        .join(profile)
        .join(format!("{list}.toml"))
}

/// The overrides of one list for one Profile.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overrides {
    /// [`SCHEMA`].
    pub schema: String,
    /// The Mods, by id, with the choices they install with.
    #[serde(default)]
    pub mods: BTreeMap<String, Choices>,
}

impl Overrides {
    /// Reads the file's text.
    ///
    /// # Errors
    /// The text is not TOML of this schema.
    pub fn parse(text: &str) -> Result<Overrides, String> {
        let o: Overrides = toml::from_str(text).map_err(|e| e.to_string())?;
        if o.schema != SCHEMA {
            return Err(format!("the schema is `{}`, not `{SCHEMA}`", o.schema));
        }
        Ok(o)
    }

    /// The file's text.
    #[must_use]
    pub fn to_toml(&self) -> String {
        let mut o = self.clone();
        SCHEMA.clone_into(&mut o.schema);
        toml::to_string(&o).unwrap_or_default()
    }

    /// Sets Mod `id`'s choices from the person's `answers`. The list's own choices (`notes`) give the message and the
    /// locks of the options still chosen; every option's why is [`OWNERS_CHOICE`].
    pub fn set(&mut self, id: &str, answers: &Answers, notes: Option<&Choices>) {
        let mut choices = Choices::from_answers(answers, notes);
        for c in &mut choices.choices {
            for o in &mut c.options {
                o.why = Some(OWNERS_CHOICE.to_owned());
            }
        }
        SCHEMA.clone_into(&mut self.schema);
        self.mods.insert(id.to_owned(), choices);
    }

    /// Drops Mod `id`'s choices: it installs with the list's again. Whether it had any.
    pub fn clear(&mut self, id: &str) -> bool {
        self.mods.remove(id).is_some()
    }

    /// Gives the Mods of `list` named here these choices; the ids it changed. An id the list lacks is left out.
    pub fn apply(&self, list: &mut ModList) -> Vec<String> {
        let mut changed = Vec::new();
        for m in &mut list.mods {
            if let Some(c) = self.mods.get(&m.id) {
                m.fomod = Some(c.clone());
                changed.push(m.id.clone());
            }
        }
        changed
    }
}

/// Who answers the installer of a Mod.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AnsweredBy {
    /// The list does.
    List,
    /// The person did, for this list and Profile.
    Person,
    /// The Mod is there, installed with other answers than those of the list.
    Installed,
    /// Nobody did: the installer asks when the Mod goes in.
    Nobody,
}

/// Who answers the installer of a Mod: `own` says whether the person did, `listed` are the answers of the list, and
/// `installed` are those that the Mod in the Instance got. `asks` opens the archive, and is called only when nobody
/// answered. None for a Mod that asks nothing.
pub fn answered_by(
    own: bool,
    listed: Option<&Choices>,
    installed: Option<&Answers>,
    asks: impl FnOnce() -> bool,
) -> Option<AnsweredBy> {
    match (own, listed, installed) {
        (true, ..) => Some(AnsweredBy::Person),
        (_, Some(listed), Some(got)) if listed.is_custom(got) => Some(AnsweredBy::Installed),
        (_, Some(_), _) => Some(AnsweredBy::List),
        (_, None, Some(got)) if !got.is_empty() => Some(AnsweredBy::Installed),
        _ => asks().then_some(AnsweredBy::Nobody),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fomod::{GroupChoice, OptionChoice};

    fn notes() -> Choices {
        Choices {
            message: Some("The collection's look.".into()),
            choices: vec![GroupChoice {
                step: "Look".into(),
                group: "Style".into(),
                options: vec![OptionChoice {
                    name: "Fancy".into(),
                    why: Some("Matches.".into()),
                    locked: false,
                    reason: None,
                }],
            }],
        }
    }

    #[test]
    fn an_override_is_the_owners_choice_and_goes_through_toml_and_back() {
        let mut o = Overrides::default();
        let mut answers = Answers::new();
        answers.insert("Look/Style".into(), vec!["Plain".into()]);
        o.set("chooser", &answers, Some(&notes()));
        let set = &o.mods["chooser"];
        assert_eq!(set.message.as_deref(), Some("The collection's look."));
        assert_eq!(set.choices[0].options[0].name, "Plain");
        assert_eq!(
            set.choices[0].options[0].why.as_deref(),
            Some(OWNERS_CHOICE)
        );
        let text = o.to_toml();
        assert!(text.contains("schema = \"raul-choices/1\""), "{text}");
        assert_eq!(Overrides::parse(&text).unwrap(), o);
        assert!(Overrides::parse("schema = \"other/1\"").is_err());
    }

    #[test]
    fn apply_gives_the_listed_mods_the_override_and_clear_takes_it_back() {
        let mut list = crate::bundled("beautiful").unwrap().unwrap();
        let id = list.mods[0].id.clone();
        let mut o = Overrides::default();
        let mut answers = Answers::new();
        answers.insert("Look/Style".into(), vec!["Plain".into()]);
        o.set(&id, &answers, None);
        o.set("not-in-the-list", &answers, None);
        assert_eq!(o.apply(&mut list), std::slice::from_ref(&id));
        assert_eq!(
            list.mods[0].fomod.as_ref().unwrap().choices[0].options[0].name,
            "Plain"
        );
        assert!(o.clear(&id));
        assert!(!o.clear(&id));
        assert!(
            path(Path::new("/i"), "Beautiful", "beautiful")
                .ends_with(".raul/choices/Beautiful/beautiful.toml")
        );
    }

    #[test]
    fn who_answers_is_the_person_then_what_is_installed_then_the_list_then_nobody() {
        let answers =
            |option: &str| Answers::from([("Look/Style".to_owned(), vec![option.to_owned()])]);
        let (red, blue) = (answers("Red"), answers("Blue"));
        let listed = Choices::from_answers(&red, None);
        let who = |own, listed, installed| answered_by(own, listed, installed, || true);
        assert_eq!(
            who(true, Some(&listed), Some(&blue)),
            Some(AnsweredBy::Person)
        );
        assert_eq!(
            who(false, Some(&listed), Some(&blue)),
            Some(AnsweredBy::Installed)
        );
        assert_eq!(
            who(false, Some(&listed), Some(&red)),
            Some(AnsweredBy::List)
        );
        assert_eq!(who(false, Some(&listed), None), Some(AnsweredBy::List));
        assert_eq!(who(false, None, Some(&red)), Some(AnsweredBy::Installed));
        assert_eq!(who(false, None, None), Some(AnsweredBy::Nobody));
        // Nothing asks, so there is nothing to answer.
        assert_eq!(
            answered_by(false, None, Some(&Answers::new()), || false),
            None
        );
    }
}
