// SPDX-License-Identifier: GPL-3.0-only

//! The value of every setting.

use std::collections::BTreeMap;
use std::fmt;

use bevy::ecs::resource::Resource;
use nvplay_contract::describe::SettingValue;
use toml::{Table, Value};

use crate::{NotDeclared, Owner, SettingDef, SettingDefs, SettingKey, SettingType, TakesEffect};

/// Every setting with its value.
///
/// A setting has two values: the one that somebody chose, and the one in force. They differ as long
/// as a new value does not count yet ([`TakesEffect`]). Whoever uses a setting reads the one in
/// force with [`Settings::get`], at the moment it needs it.
///
/// Where nobody chose anything, a setting has its default, or the value that a preset gave it
/// ([`Settings::give`]).
///
/// A value can also be tried ([`Settings::try_out`]): it is in force and nobody chose it, until it is taken or dropped.
///
/// What a file has and what cannot count now is kept as it is ([`Settings::left_aside`]), so the
/// file loses nothing that the player did not change.
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct Settings {
    defs: SettingDefs,
    /// What somebody chose, by the name of the setting. Every value fits.
    chosen: BTreeMap<String, SettingValue>,
    /// What a preset gives in the place of a default. Every value fits, and none is in the file.
    given: BTreeMap<String, SettingValue>,
    /// What somebody only looks at. Every value fits, and none is in the file. Nothing in the place of a value: how it is without
    /// a choice.
    tried: BTreeMap<String, Option<SettingValue>>,
    /// The setting that has its value from before for a moment, although another one is tried.
    held: Option<String>,
    /// The value of every setting.
    in_force: BTreeMap<String, SettingValue>,
    /// What the file of the player has and what does not count.
    aside: BTreeMap<String, Value>,
    revision: u64,
    choices: u64,
}

/// Why a setting was not changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotSet {
    /// No setting has this name.
    Unknown(String),
    /// The value is none of the setting.
    DoesNotFit {
        /// The name of the setting.
        name: String,
        /// What it takes.
        reason: String,
    },
}

impl fmt::Display for NotSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(name) => write!(f, "there is no setting `{name}`"),
            Self::DoesNotFit { name, reason } => {
                write!(f, "the value does not fit the setting `{name}`: {reason}")
            }
        }
    }
}

impl std::error::Error for NotSet {}

/// Something in the file of the player that does not count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftAside {
    /// The name in the file.
    pub name: String,
    /// Why it does not count.
    pub why: WhyAside,
}

/// Why something in the file of the player does not count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhyAside {
    /// No setting has this name. It can be of a mod that is not there now.
    Unknown,
    /// The setting has its default, because it takes something else, as the text says.
    DoesNotFit(String),
    /// The setting is one of the game that is saved, and not of the player.
    OfTheGame,
}

impl fmt::Display for LeftAside {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = &self.name;
        match &self.why {
            WhyAside::Unknown => write!(f, "there is no setting `{name}`; it is kept"),
            WhyAside::DoesNotFit(reason) => {
                write!(f, "the setting `{name}` has its default, because {reason}")
            }
            WhyAside::OfTheGame => write!(
                f,
                "the setting `{name}` belongs to a game that is saved, so it does not count here"
            ),
        }
    }
}

impl Settings {
    /// Adds a setting. When the file that was read has a value for it, it has that one from now on.
    ///
    /// # Errors
    ///
    /// Returns [`NotDeclared`] like [`SettingDefs::add`].
    pub fn declare(&mut self, def: SettingDef) -> Result<(), NotDeclared> {
        let (name, default) = (def.name().to_owned(), def.setting.default.clone());
        self.defs.add(def)?;
        self.in_force.insert(name.clone(), default);
        self.take_from_aside(&name);
        self.revision += 1;
        Ok(())
    }

    /// The declarations.
    #[must_use]
    pub const fn defs(&self) -> &SettingDefs {
        &self.defs
    }

    /// The value in force.
    ///
    /// # Panics
    ///
    /// Panics when no setting was declared with this name and type, which is a fault in the code.
    #[must_use]
    pub fn get<T: SettingType>(&self, key: SettingKey<T>) -> T {
        typed(self.value(key.name()), key)
    }

    /// The value that somebody chose, or else the given one or the default. It is in force already or counts later.
    ///
    /// # Panics
    ///
    /// Panics like [`Settings::get`].
    #[must_use]
    pub fn get_chosen<T: SettingType>(&self, key: SettingKey<T>) -> T {
        typed(self.chosen(key.name()), key)
    }

    /// The value in force, of a setting whose name is not known to the code that asks.
    #[must_use]
    pub fn value(&self, name: &str) -> Option<&SettingValue> {
        self.in_force.get(name)
    }

    /// The value that somebody chose, or else the given one or the default.
    #[must_use]
    pub fn chosen(&self, name: &str) -> Option<&SettingValue> {
        self.chosen.get(name).or_else(|| self.unchosen(name))
    }

    /// Whether somebody chose a value, also when it is that of the default. A given one is not chosen.
    #[must_use]
    pub fn is_chosen(&self, name: &str) -> bool {
        self.chosen.contains_key(name)
    }

    /// The value where nobody chose one: the given one or the default.
    fn unchosen(&self, name: &str) -> Option<&SettingValue> {
        let default = || self.defs.get(name).map(|def| &def.setting.default);
        self.given.get(name).or_else(default)
    }

    /// The value that a page shows: the one that is tried, or else the chosen one.
    #[must_use]
    pub fn shown(&self, name: &str) -> Option<&SettingValue> {
        match self.tried.get(name) {
            Some(Some(value)) => Some(value),
            Some(None) => self.unchosen(name),
            None => self.chosen(name),
        }
    }

    /// The names of the settings of which another value is tried now.
    pub fn tried(&self) -> impl ExactSizeIterator<Item = &str> {
        self.tried.keys().map(String::as_str)
    }

    /// Whether a value of this setting can be tried: it belongs to the player and counts at once.
    #[must_use]
    pub fn can_try(&self, name: &str) -> bool {
        self.defs.get(name).is_some_and(is_free)
    }

    /// Puts a value in force without choosing it, so the file of the player stays as it is. One that is the chosen value ends
    /// the trial.
    ///
    /// # Errors
    ///
    /// Returns [`NotSet`] like [`Settings::give`].
    pub fn try_out(&mut self, name: &str, value: SettingValue) -> Result<(), NotSet> {
        self.fits_now(name, Some(&value))?;
        if self.chosen(name) == Some(&value) {
            self.tried.remove(name);
        } else {
            self.tried.insert(name.to_owned(), Some(value));
        }
        self.renew(name);
        Ok(())
    }

    /// Tries how it is without a choice, with the given value or the default. Taking that is a [`Settings::reset`].
    ///
    /// # Errors
    ///
    /// Returns [`NotSet`] like [`Settings::give`].
    pub fn try_reset(&mut self, name: &str) -> Result<(), NotSet> {
        self.fits_now(name, None)?;
        if self.is_chosen(name) {
            self.tried.insert(name.to_owned(), None);
        } else {
            self.tried.remove(name);
        }
        self.renew(name);
        Ok(())
    }

    /// For as long as this names a setting, the value from before is in force for it, although another one is tried. So a
    /// picture of before can be drawn while a page shows the new value.
    pub fn hold_before(&mut self, name: Option<&str>) {
        if self.held.as_deref() == name {
            return;
        }
        if let Some(last) = std::mem::replace(&mut self.held, name.map(str::to_owned)) {
            self.renew(&last);
        }
        if let Some(name) = name {
            self.renew(name);
        }
    }

    /// Everything that is tried is chosen from now on.
    pub fn take_tried(&mut self) {
        self.hold_before(None);
        for (name, value) in std::mem::take(&mut self.tried) {
            self.aside.remove(&name);
            match value {
                Some(value) => self.chosen.insert(name, value),
                None => self.chosen.remove(&name),
            };
            self.choices += 1;
        }
    }

    /// Nothing is tried any more, and every setting has the value from before.
    pub fn drop_tried(&mut self) {
        self.hold_before(None);
        for name in std::mem::take(&mut self.tried).into_keys() {
            self.renew(&name);
        }
    }

    /// Puts in force what counts now of a setting that can be tried: the value from before while it is held, or else what a page
    /// shows.
    fn renew(&mut self, name: &str) {
        let is_held = self.held.as_deref() == Some(name);
        let value = if is_held {
            self.chosen(name)
        } else {
            self.shown(name)
        };
        if let Some(value) = value.cloned().filter(|_| self.can_try(name)) {
            self.put_in_force(name, value);
        }
    }

    /// A number that rises whenever a value comes into force. Who has to do something for a new
    /// value compares it with the last one that it saw.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// How often somebody chose something since the start.
    pub(crate) const fn choices(&self) -> u64 {
        self.choices
    }

    /// Chooses a value, and says when it counts.
    ///
    /// # Errors
    ///
    /// Returns [`NotSet`] when there is no such setting or it does not take this value.
    pub fn set(&mut self, name: &str, value: SettingValue) -> Result<TakesEffect, NotSet> {
        let def = self.defs.get(name);
        let def = def.ok_or_else(|| NotSet::Unknown(name.to_owned()))?;
        def.accepts(&value).map_err(|reason| NotSet::DoesNotFit {
            name: name.to_owned(),
            reason,
        })?;
        let takes_effect = def.takes_effect;
        self.aside.remove(name);
        self.tried.remove(name);
        self.chosen.insert(name.to_owned(), value.clone());
        Ok(self.changed(name, value, takes_effect))
    }

    /// Gives a setting another value than its default, or takes that back with nothing. It is for presets, which set many
    /// settings at once.
    ///
    /// What somebody chose stays in force before and after. A given value is in no file, and it is not a choice, so
    /// the next start of the engine does not know it.
    ///
    /// # Errors
    ///
    /// Returns [`NotSet`] when there is no such setting, when it does not take this value, and when it is not one of the
    /// player that counts at once: nothing given may wait, or change a game.
    pub fn give(&mut self, name: &str, value: Option<SettingValue>) -> Result<(), NotSet> {
        self.fits_now(name, value.as_ref())?;
        match value {
            Some(value) => self.given.insert(name.to_owned(), value),
            None => self.given.remove(name),
        };
        self.renew(name);
        Ok(())
    }

    /// Whether a value can be put in force here and now without a choice.
    fn fits_now(&self, name: &str, value: Option<&SettingValue>) -> Result<(), NotSet> {
        let def = self.defs.get(name);
        let def = def.ok_or_else(|| NotSet::Unknown(name.to_owned()))?;
        let fits = if is_free(def) {
            value.map_or(Ok(()), |value| def.accepts(value))
        } else {
            let reason = "it is given only to a setting of the player that counts at once";
            Err(reason.to_owned())
        };
        fits.map_err(|reason| NotSet::DoesNotFit {
            name: name.to_owned(),
            reason,
        })
    }

    /// Goes back to the given value or the default, and says when it counts.
    ///
    /// # Errors
    ///
    /// Returns [`NotSet::Unknown`] when there is no such setting.
    pub fn reset(&mut self, name: &str) -> Result<TakesEffect, NotSet> {
        let def = self.defs.get(name);
        let def = def.ok_or_else(|| NotSet::Unknown(name.to_owned()))?;
        let takes_effect = def.takes_effect;
        let value = self.given.get(name).unwrap_or(&def.setting.default);
        let value = value.clone();
        self.aside.remove(name);
        self.tried.remove(name);
        self.chosen.remove(name);
        Ok(self.changed(name, value, takes_effect))
    }

    /// Says when a new value counts, and puts it into force when that is now.
    fn changed(&mut self, name: &str, value: SettingValue, when: TakesEffect) -> TakesEffect {
        self.choices += 1;
        if self.in_force.get(name) == Some(&value) {
            // It was set back before the other value counted.
            return TakesEffect::AtOnce;
        }
        if when == TakesEffect::AtOnce {
            self.put_in_force(name, value);
        }
        when
    }

    fn put_in_force(&mut self, name: &str, value: SettingValue) {
        if self.in_force.insert(name.to_owned(), value.clone()) != Some(value) {
            self.revision += 1;
        }
    }

    /// A game was started or loaded. What the player chose for that moment counts now, and every
    /// setting of the game has the value that `of_the_game` names, or its default. Whatever the save
    /// says holds, so nothing looks here whether a value fits.
    pub fn game_started<'a>(
        &mut self,
        of_the_game: impl IntoIterator<Item = (&'a str, SettingValue)>,
    ) {
        let mut of_the_game: BTreeMap<_, _> = of_the_game.into_iter().collect();
        let mut news = Vec::new();
        for def in self.defs.iter() {
            let name = def.name();
            if def.owner == Owner::Game {
                self.chosen.remove(name);
                if let Some(value) = of_the_game.remove(name) {
                    self.chosen.insert(name.to_owned(), value);
                }
            }
            if def.owner == Owner::Game || def.takes_effect == TakesEffect::NextLoad {
                let value = self.chosen.get(name).unwrap_or(&def.setting.default);
                news.push((name.to_owned(), value.clone()));
            }
        }
        for (name, value) in news {
            self.put_in_force(&name, value);
        }
    }

    /// What the file of the player has and what does not count, each with the reason.
    #[must_use]
    pub fn left_aside(&self) -> Vec<LeftAside> {
        let why = |(name, value): (&String, &Value)| LeftAside {
            name: name.clone(),
            why: self.why_aside(name, value),
        };
        self.aside.iter().map(why).collect()
    }

    fn why_aside(&self, name: &str, value: &Value) -> WhyAside {
        let Some(def) = self.defs.get(name) else {
            return WhyAside::Unknown;
        };
        if def.owner == Owner::Game {
            return WhyAside::OfTheGame;
        }
        let refused = match setting_value(value) {
            Some(value) => def.accepts(&value).err(),
            None => Some(format!(
                "a setting has no value of the type {}",
                value.type_str()
            )),
        };
        WhyAside::DoesNotFit(refused.unwrap_or_default())
    }

    /// Takes what the file of the player has, in place of everything that the player chose before.
    /// Every value is in force from now on, because this is the start of the engine.
    pub(crate) fn take_in(&mut self, file: Table) {
        self.tried.clear();
        for def in self.defs.iter().filter(|def| def.owner == Owner::Player) {
            self.chosen.remove(def.name());
            let given = self.given.get(def.name());
            let value = given.unwrap_or(&def.setting.default).clone();
            self.in_force.insert(def.name().to_owned(), value);
        }
        self.aside = file.into_iter().collect();
        let names: Vec<_> = self.defs.iter().map(|def| def.name().to_owned()).collect();
        for name in names {
            self.take_from_aside(&name);
        }
        self.revision += 1;
    }

    /// Uses the value that the file has for this setting, when it is the player's and the value fits.
    fn take_from_aside(&mut self, name: &str) {
        let (Some(def), Some(value)) = (self.defs.get(name), self.aside.get(name)) else {
            return;
        };
        let value = setting_value(value).filter(|value| def.accepts(value).is_ok());
        if let (Owner::Player, Some(value)) = (def.owner, value) {
            self.aside.remove(name);
            self.chosen.insert(name.to_owned(), value.clone());
            self.in_force.insert(name.to_owned(), value);
        }
    }

    /// What the file of the player has to hold: what the player chose, and what was in it and does
    /// not count now. A setting of the game is never in it, except when it was there before.
    pub(crate) fn for_the_file(&self) -> Table {
        let of_the_player = |(name, _): &(&String, &SettingValue)| {
            let def = self.defs.get(name);
            def.is_some_and(|def| def.owner == Owner::Player)
        };
        let chosen = self.chosen.iter().filter(of_the_player);
        let chosen = chosen.map(|(name, value)| (name.clone(), file_value(value)));
        let aside = self.aside.iter();
        let aside = aside.map(|(name, value)| (name.clone(), value.clone()));
        aside.chain(chosen).collect()
    }
}

fn typed<T: SettingType>(value: Option<&SettingValue>, key: SettingKey<T>) -> T {
    let value = value.unwrap_or_else(|| panic!("no crate declared `{}`", key.name()));
    T::of(value).unwrap_or_else(|| panic!("`{}` was declared with another type", key.name()))
}

fn setting_value(value: &Value) -> Option<SettingValue> {
    match value {
        Value::Boolean(on) => Some(SettingValue::Bool(*on)),
        Value::Integer(number) => Some(SettingValue::Integer(*number)),
        Value::String(text) => Some(SettingValue::Text(text.clone())),
        _ => None,
    }
}

fn file_value(value: &SettingValue) -> Value {
    match value {
        SettingValue::Bool(on) => Value::Boolean(*on),
        SettingValue::Integer(number) => Value::Integer(*number),
        SettingValue::Text(text) => Value::String(text.clone()),
    }
}

/// Whether a value can count here and now without a choice of the player.
fn is_free(def: &SettingDef) -> bool {
    def.owner == Owner::Player && def.takes_effect == TakesEffect::AtOnce
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{LAMPS, MIST, PACE, RATE, settings};

    fn number(value: i64) -> SettingValue {
        SettingValue::Integer(value)
    }

    #[test]
    fn a_new_value_counts_when_the_declaration_says() {
        let mut settings = settings();
        let seen = settings.revision();
        // At once.
        let on = SettingValue::Bool(true);
        assert_eq!(settings.set("test.lamps", on), Ok(TakesEffect::AtOnce));
        assert!(settings.get(LAMPS));
        assert_eq!(settings.revision(), seen + 1);

        // From the next load, for one of the player and one of the game.
        assert_eq!(
            settings.set("test.pace", number(7)),
            Ok(TakesEffect::NextLoad)
        );
        assert_eq!(
            settings.set("test.rate", number(30)),
            Ok(TakesEffect::NextLoad)
        );
        assert_eq!((settings.get(PACE), settings.get_chosen(PACE)), (4, 7));
        assert_eq!((settings.get(RATE), settings.get_chosen(RATE)), (60, 30));

        // From the next start.
        let mist = SettingValue::Text("thin".to_owned());
        assert_eq!(settings.set("test.mist", mist), Ok(TakesEffect::NextStart));
        assert_eq!(settings.revision(), seen + 1);

        settings.game_started([("test.rate", number(30))]);
        assert_eq!((settings.get(PACE), settings.get(RATE)), (7, 30));
        assert_eq!(
            (settings.get(MIST), settings.get_chosen(MIST)),
            ("off".to_owned(), "thin".to_owned())
        );
        assert_eq!(settings.revision(), seen + 3);
        // The same game again brings nothing new.
        settings.game_started([("test.rate", number(30))]);
        assert_eq!(settings.revision(), seen + 3);
    }

    #[test]
    fn a_setting_of_the_game_has_the_value_of_the_game_that_runs() {
        let mut settings = settings();
        settings.set("test.rate", number(30)).unwrap();
        // The save has another one, which no player could choose.
        settings.game_started([("test.rate", number(1000))]);
        assert_eq!(
            (settings.get(RATE), settings.get_chosen(RATE)),
            (1000, 1000)
        );
        // A game that says nothing about it.
        settings.game_started([]);
        assert_eq!((settings.get(RATE), settings.get_chosen(RATE)), (60, 60));
    }

    #[test]
    fn a_value_that_is_set_back_counts_at_once() {
        let mut settings = settings();
        assert_eq!(
            settings.set("test.pace", number(7)),
            Ok(TakesEffect::NextLoad)
        );
        assert_eq!(settings.reset("test.pace"), Ok(TakesEffect::AtOnce));
        assert_eq!((settings.get(PACE), settings.get_chosen(PACE)), (4, 4));
        let on = SettingValue::Bool(true);
        settings.set("test.lamps", on).unwrap();
        assert_eq!(settings.reset("test.lamps"), Ok(TakesEffect::AtOnce));
        assert!(!settings.get(LAMPS));
    }

    #[test]
    fn a_tried_value_is_in_force_and_nobody_chose_it() {
        let (on, off) = (SettingValue::Bool(true), SettingValue::Bool(false));
        let mut settings = settings();
        let (seen, choices, file) = (
            settings.revision(),
            settings.choices(),
            settings.for_the_file(),
        );
        settings.try_out("test.lamps", on.clone()).unwrap();
        assert!(settings.get(LAMPS) && !settings.get_chosen(LAMPS));
        assert_eq!(settings.shown("test.lamps"), Some(&on));
        // A preset that gives another value meanwhile does not end the trial.
        settings.give("test.lamps", Some(off.clone())).unwrap();
        assert!(settings.get(LAMPS));
        assert_eq!(settings.revision(), seen + 1);
        settings.drop_tried();
        assert!(!settings.get(LAMPS) && settings.tried().len() == 0);
        assert_eq!(
            (settings.choices(), settings.for_the_file()),
            (choices, file)
        );
        // Back to the value from before is no trial any more.
        settings.try_out("test.lamps", on.clone()).unwrap();
        settings.try_out("test.lamps", off).unwrap();
        assert_eq!(settings.tried().len(), 0);

        settings.try_out("test.lamps", on).unwrap();
        settings.take_tried();
        assert!(settings.get_chosen(LAMPS) && settings.is_chosen("test.lamps"));
        assert_eq!(settings.choices(), choices + 1);
        settings.drop_tried();
        assert!(settings.get(LAMPS));
    }

    #[test]
    fn going_back_to_the_default_can_be_tried_too() {
        let (on, off) = (SettingValue::Bool(true), SettingValue::Bool(false));
        let mut settings = settings();
        settings.set("test.lamps", on.clone()).unwrap();
        settings.try_reset("test.lamps").unwrap();
        assert_eq!(settings.shown("test.lamps"), Some(&off));
        assert!(!settings.get(LAMPS) && settings.get_chosen(LAMPS));
        settings.drop_tried();
        assert!(settings.get(LAMPS));

        // What a preset gives meanwhile is seen, and is in force once the trial is taken.
        settings.try_reset("test.lamps").unwrap();
        settings.hold_before(Some("test.lamps"));
        settings.give("test.lamps", Some(off.clone())).unwrap();
        assert!(settings.get(LAMPS));
        settings.take_tried();
        assert!(!settings.get(LAMPS) && !settings.is_chosen("test.lamps"));
        settings.give("test.lamps", Some(on)).unwrap();
        assert!(settings.get(LAMPS));

        // Where nobody chose anything there is nothing to try.
        settings.try_out("test.lamps", off).unwrap();
        settings.try_reset("test.lamps").unwrap();
        assert_eq!(settings.tried().len(), 0);
        assert!(settings.get(LAMPS));
        assert!(settings.try_reset("test.pace").is_err());
    }

    #[test]
    fn what_waits_for_later_does_not_count_because_it_is_held() {
        let mut settings = settings();
        let before = settings.value("test.pace").cloned();
        settings.set("test.pace", number(7)).unwrap();
        settings.hold_before(Some("test.pace"));
        settings.hold_before(None);
        assert_eq!(settings.value("test.pace").cloned(), before);
    }

    #[test]
    fn the_value_from_before_can_be_in_force_for_a_moment() {
        let on = SettingValue::Bool(true);
        let mut settings = settings();
        settings.try_out("test.lamps", on.clone()).unwrap();
        settings.hold_before(Some("test.lamps"));
        assert!(!settings.get(LAMPS));
        assert_eq!(settings.shown("test.lamps"), Some(&on));
        settings.hold_before(None);
        assert!(settings.get(LAMPS));
        // Whoever takes the new value meanwhile has it.
        settings.hold_before(Some("test.lamps"));
        settings.take_tried();
        assert!(settings.get(LAMPS) && settings.get_chosen(LAMPS));
    }

    #[test]
    fn what_counts_later_or_belongs_to_the_game_cannot_be_tried() {
        let mut settings = settings();
        let names = ["test.lamps", "test.pace", "test.rate", "test.none"];
        let can = names.map(|name| settings.can_try(name));
        assert_eq!(can, [true, false, false, false]);
        assert!(settings.try_out("test.pace", number(7)).is_err());
        assert!(settings.try_out("test.lamps", number(7)).is_err());
        assert_eq!(settings.tried().len(), 0);
    }

    #[test]
    fn a_given_value_counts_where_nobody_chose_one_and_is_in_no_file() {
        let (on, off) = (SettingValue::Bool(true), SettingValue::Bool(false));
        let mut settings = settings();
        let (seen, choices) = (settings.revision(), settings.choices());
        settings.give("test.lamps", Some(on.clone())).unwrap();
        assert!(settings.get(LAMPS) && settings.get_chosen(LAMPS));
        assert_eq!(settings.revision(), seen + 1);
        // The same once more brings nothing new, and none of it is a choice.
        settings.give("test.lamps", Some(on.clone())).unwrap();
        assert_eq!(
            (settings.revision(), settings.choices()),
            (seen + 1, choices)
        );
        assert!(!settings.is_chosen("test.lamps"));
        assert!(settings.for_the_file().is_empty());

        // The choice of the player counts before it, and stays when it is taken back or another one is given.
        settings.set("test.lamps", off).unwrap();
        settings.give("test.lamps", None).unwrap();
        settings.give("test.lamps", Some(on)).unwrap();
        assert!(!settings.get(LAMPS));
        // Without the choice the given one counts again, and without that one the default.
        settings.reset("test.lamps").unwrap();
        assert!(settings.get(LAMPS));
        settings.take_in(Table::new());
        assert!(settings.get(LAMPS));
        settings.give("test.lamps", None).unwrap();
        assert!(!settings.get(LAMPS));
    }

    #[test]
    fn nothing_is_given_that_waits_or_changes_a_game_or_does_not_fit() {
        let mut settings = settings();
        for (name, value) in [("test.pace", 7), ("test.rate", 30), ("test.lamps", 1)] {
            let refused = settings.give(name, Some(number(value)));
            assert!(
                matches!(refused, Err(NotSet::DoesNotFit { .. })),
                "{name}: {refused:?}"
            );
        }
        let unknown = NotSet::Unknown("test.paces".to_owned());
        assert_eq!(settings.give("test.paces", None), Err(unknown));
        assert_eq!((settings.get(PACE), settings.get_chosen(PACE)), (4, 4));
        assert_eq!(settings.get_chosen(RATE), 60);
    }

    #[test]
    fn a_wrong_name_and_a_wrong_value_change_nothing() {
        let mut settings = settings();
        let refused = settings.set("test.pace", number(10)).unwrap_err();
        assert_eq!(
            refused.to_string(),
            "the value does not fit the setting `test.pace`: it is a whole number from 1 to 9"
        );
        let refused = settings.set("test.paces", number(1)).unwrap_err();
        assert_eq!(refused.to_string(), "there is no setting `test.paces`");
        assert_eq!(settings.reset("test.paces"), Err(refused));
        assert_eq!(settings.get_chosen(PACE), 4);
    }

    #[test]
    #[should_panic(expected = "`test.pace` was declared with another type")]
    fn a_key_of_another_type_is_a_fault_in_the_code() {
        let _ = settings().get::<bool>(SettingKey::new("test.pace"));
    }

    #[test]
    fn a_setting_that_is_declared_later_gets_its_value_from_the_file() {
        let mut settings = Settings::default();
        settings.take_in(r#""test.pace" = 6"#.parse().unwrap());
        assert_eq!(settings.left_aside()[0].why, WhyAside::Unknown);
        for def in crate::testing::defs() {
            settings.declare(def).unwrap();
        }
        assert_eq!((settings.get(PACE), settings.left_aside()), (6, Vec::new()));
    }
}
