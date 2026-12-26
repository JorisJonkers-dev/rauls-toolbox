// SPDX-License-Identifier: GPL-3.0-only

//! The rows of the settings. They are made from the declarations, so a setting has its place as soon as a crate declares it.
//! [`nvengine_ui::screens::settings`] says on which page each one is and what else is there.

use std::time::Duration;

use nvengine_settings::{
    NotSet, Owner, SettingDef, SettingKind, SettingValue, Settings, TakesEffect,
};
use nvengine_ui::parts::{choice, field, slider, switch, text};
use nvengine_ui::screens::settings::{self as page, Setting, name_of_part, page_of};
use nvengine_ui::{Branch, Game, Look, Texts, UiAction, UiModel, Value};

use crate::keys::in_words;

/// Gives a setting the value that the part has.
const SET: &str = "settings.set";
/// Asks before every setting of a page gets its default.
const ASK_RESET: &str = "settings.ask-reset";
/// Gives every setting of a page its default.
pub const RESET: &str = "settings.reset";
/// The question goes, and nothing happens.
pub const STAY: &str = "settings.stay";
/// Closes the settings.
pub const BACK: &str = "settings.back";
/// The value of an action with the name of a setting, or of a page of them.
const NAME: &str = "name";

/// Why a setting did not take what the player gave it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    /// The name of the setting.
    pub name: String,
    /// What it takes instead.
    pub why: String,
}

/// The most letters of a text on the page.
const LETTERS: u16 = 900;

/// The menu with all settings, and with the options of the game that is played. Below the setting that did not take a value it
/// says why. One of a saved game can be changed when a game runs.
#[must_use]
pub fn menu(
    settings: &Settings,
    texts: &Texts,
    game: Game,
    refused: Option<&Refused>,
    game_runs: bool,
) -> UiModel {
    let all = settings.defs().iter().map(|def| Setting {
        name: def.name().to_owned(),
        parts: setting(settings, texts, def, refused, game_runs),
    });
    let reset = |page: &str| UiAction::new(ASK_RESET).with(NAME, page);
    page::menu(texts, game, all.collect(), (reset, UiAction::new(BACK)))
}

/// The page about which this action asks, when it does.
#[must_use]
pub fn asks_about(action: &UiAction) -> Option<&str> {
    let asks = action.target == ASK_RESET;
    asks.then(|| action.args.text(NAME)).flatten()
}

/// The question before every setting of this page gets its default. It is open for so long.
#[must_use]
pub fn question(texts: &Texts, page: &str, open_for: Duration) -> UiModel {
    let reset = UiAction::new(RESET).with(NAME, page);
    page::question(texts, [UiAction::new(STAY), reset], open_for)
}

/// The part for a setting, and below it why it did not take a value.
fn setting(
    settings: &Settings,
    texts: &Texts,
    def: &SettingDef,
    refused: Option<&Refused>,
    game_runs: bool,
) -> Vec<Branch> {
    let name = def.name();
    // The name of a setting of a mod can be longer than that of a part.
    let id = &name_of_part(name);
    let label = &short_text(&def.setting.label);
    let value = settings.chosen(name).unwrap_or(&def.setting.default);
    let part = match (&def.setting.kind, value) {
        (SettingKind::Bool, SettingValue::Bool(on)) => switch(id, label, *on),
        (&SettingKind::Integer { min, max }, &SettingValue::Integer(number)) if min < max => {
            slider(id, label, number, [min, max, step(min, max)])
        }
        // With one value there is nothing to move.
        (SettingKind::Integer { .. }, SettingValue::Integer(number)) => {
            text(id, Look::Plain, &format!("{label}: {number}"))
        }
        (SettingKind::Choice { options }, SettingValue::Text(chosen)) => {
            let words = words(options);
            let at = options.iter().position(|option| option == chosen);
            choice(id, label, &words, &words[at.unwrap_or_default()])
        }
        (_, SettingValue::Text(written)) => {
            let field = field(id, label, &short_text(written)).with("most", i64::from(LETTERS));
            match keys_of(def, written) {
                Some(keys) => field.noted(&keys),
                None => field,
            }
        }
        // No setting has a value of another type than its own.
        _ => return Vec::new(),
    };
    let mut about = def.about.clone();
    let mut add = |more: &str| {
        about.push(' ');
        about.push_str(more);
    };
    let is_open = def.owner == Owner::Player || game_runs;
    if !is_open {
        add(texts.of_a_saved_game);
    }
    // Whoever keeps a text that is cut here would lose the rest of it.
    let is_whole = match value {
        SettingValue::Text(written) => written.chars().count() <= LETTERS.into(),
        _ => true,
    };
    if !is_whole {
        add(texts.too_long);
    }
    match def.takes_effect {
        TakesEffect::AtOnce => {}
        TakesEffect::NextLoad => add(texts.next_load),
        TakesEffect::NextStart => add(texts.next_start),
    }
    let counts = match def.takes_effect {
        TakesEffect::AtOnce => texts.counts_at_once,
        TakesEffect::NextLoad => texts.counts_next_load,
        TakesEffect::NextStart => texts.counts_next_start,
    };
    let at_first = said(texts, def, &def.setting.default);
    // The part has what the player chose. While that waits, the value in force is another one.
    let in_force = settings.value(name).filter(|in_force| *in_force != value);
    let in_force = in_force.map(|in_force| said(texts, def, in_force));
    let in_force = in_force.iter().map(|is| [texts.fact_now, is]);
    let facts = in_force.chain([
        [texts.fact_at_first, &at_first],
        [texts.fact_counts, counts],
    ]);
    let facts: Vec<_> = facts.collect();
    let part = part.does(UiAction::new(SET).with(NAME, name)).known(&facts);
    let part = if *value == def.setting.default {
        part
    } else {
        part.changed()
    };
    let about = short_text(&about);
    let part = if is_open && is_whole {
        part.about(&about)
    } else {
        part.locked(&about)
    };
    let refused = refused.filter(|refused| refused.name == name);
    let why = refused.map(|Refused { why, .. }| {
        let why = format!("{}: {why}.", texts.does_not_fit);
        text("refused", Look::Warning, &short_text(&why))
    });
    [Some(part), why].into_iter().flatten().collect()
}

/// A value of a setting as the player reads it.
fn said(texts: &Texts, def: &SettingDef, value: &SettingValue) -> String {
    match (&def.setting.kind, value) {
        (_, SettingValue::Bool(on)) => if *on { texts.on } else { texts.off }.to_owned(),
        (_, SettingValue::Integer(number)) => number.to_string(),
        (SettingKind::Choice { options }, SettingValue::Text(chosen)) => {
            let at = options.iter().position(|option| option == chosen);
            words(options)[at.unwrap_or_default()].clone()
        }
        (_, SettingValue::Text(text)) if text.is_empty() => texts.empty.to_owned(),
        (_, SettingValue::Text(text)) => keys_of(def, text).unwrap_or_else(|| short_text(text)),
    }
}

/// The keys in words, when the setting has some.
fn keys_of(def: &SettingDef, keys: &str) -> Option<String> {
    let has_keys = def.name().starts_with("input.bind.");
    has_keys.then(|| in_words(keys)).flatten()
}

/// Gives the setting of this action its default.
pub fn put_back(settings: &mut Settings, action: &UiAction) {
    if let Some(name) = action.args.text(NAME) {
        // The name comes from a declaration.
        let _ = settings.reset(name);
    }
}

/// Does what the player did with a setting. It says why, when a setting does not take the value.
pub fn follow(
    settings: &mut Settings,
    action: &UiAction,
    value: Option<&Value>,
) -> Option<Refused> {
    let name = action.args.text(NAME)?;
    match action.target.as_str() {
        SET => {
            let value = match value? {
                Value::Bool(on) => SettingValue::Bool(*on),
                Value::Int(number) => SettingValue::Integer(*number),
                Value::Text(text) => SettingValue::Text(chosen(settings, name, text)),
                Value::Texts(_) => return None,
            };
            let why = match settings.set(name, value) {
                Ok(_) => return None,
                Err(NotSet::DoesNotFit { reason, .. }) => reason,
                Err(unknown) => unknown.to_string(),
            };
            let name = name.to_owned();
            Some(Refused { name, why })
        }
        RESET => {
            let of_it = settings
                .defs()
                .iter()
                .filter(|def| page_of(def.name()) == name && def.owner == Owner::Player);
            let of_it: Vec<_> = of_it.map(|def| def.name().to_owned()).collect();
            for name in of_it {
                // Every name comes from a declaration.
                let _ = settings.reset(&name);
            }
            None
        }
        _ => None,
    }
}

/// How far one step of a slider goes: such that at most some sixty of them lead from one end to the
/// other.
fn step(min: i64, max: i64) -> i64 {
    let range = max.saturating_sub(min);
    let tens = std::iter::successors(Some(1_i64), |ten| ten.checked_mul(10));
    let mut steps = tens.flat_map(|ten| [1, 2, 5].map(|by| ten.saturating_mul(by)));
    steps.find(|step| range / step <= 60).unwrap_or(i64::MAX)
}

/// The start of a text that somebody declared or wrote into the file. One that is too long for a part
/// would take the whole page away.
fn short_text(text: &str) -> String {
    text.chars().take(LETTERS.into()).collect()
}

/// The words of a choice as the player reads them: `very-easy` is "Very easy". When two would be the same, all stay as they
/// were declared.
fn words(options: &[String]) -> Vec<String> {
    let words: Vec<_> = options.iter().map(|option| word(option)).collect();
    let is_one = |(at, word): (usize, &String)| !words[..at].contains(word);
    if words.iter().enumerate().all(is_one) {
        words
    } else {
        options.to_vec()
    }
}

/// Words that are not written like others: abbreviations, and the names of the games.
const WRITTEN: [&str; 13] = [
    "FXAA", "SMAA", "TAA", "MSAA", "SSAO", "FSR", "HUD", "FPS", "FOV", "UI", "VSync", "New",
    "Vegas",
];

fn word(option: &str) -> String {
    let words = option.split(['-', '_']).filter(|word| !word.is_empty());
    let words = words.enumerate().map(|(at, word)| {
        let written = WRITTEN.iter().find(|one| one.eq_ignore_ascii_case(word));
        if let Some(written) = written {
            return (*written).to_owned();
        }
        let mut letters = word.chars();
        let first = letters.next().filter(|_| at == 0);
        let first = first.into_iter().flat_map(char::to_uppercase);
        let rest = if at == 0 { letters } else { word.chars() };
        first.chain(rest).collect::<String>()
    });
    let words: Vec<_> = words.collect();
    words.join(" ")
}

/// The option that a player means who chose this word, or the text as it is.
fn chosen(settings: &Settings, name: &str, text: &str) -> String {
    let of = settings.defs().get(name).map(|def| &def.setting.kind);
    let Some(SettingKind::Choice { options }) = of else {
        return text.to_owned();
    };
    let at = words(options).iter().position(|word| word == text);
    at.map_or(text, |at| &options[at]).to_owned()
}

#[cfg(test)]
mod tests;
