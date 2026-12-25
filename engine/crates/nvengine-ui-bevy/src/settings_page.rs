// SPDX-License-Identifier: GPL-3.0-only

//! The settings page of the engine. It is made from the declarations of the settings, so a setting has
//! its place here as soon as a crate declares it.

use nvengine_settings::{
    NotSet, Owner, SettingDef, SettingKind, SettingValue, Settings, TakesEffect,
};
use nvengine_ui::parts::{
    button, choice, column, field, list, page, row, slider, switch, tabs, text,
};
use nvengine_ui::{Branch, Look, MenuId, Texts, UiAction, UiModel, Value};

/// Gives a setting the value that the part has.
const SET: &str = "settings.set";
/// Gives every setting of a page its default.
const RESET: &str = "settings.reset";
/// Closes the page.
pub const BACK: &str = "settings.back";
/// The value of an action with the name of a setting, or of a group of them.
const NAME: &str = "name";

/// The name of the menu.
#[must_use]
pub fn id() -> MenuId {
    "settings".into()
}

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

/// What the names of the settings of a mod begin with, before the id of the mod.
const OF_A_MOD: &str = "mod.";

/// The group of a setting: the first word of its name, and for a mod the id of the mod too.
fn group(name: &str) -> &str {
    let before = name.strip_prefix(OF_A_MOD).map_or(0, |_| OF_A_MOD.len());
    let word = name[before..].split('.').next().unwrap_or_default();
    &name[..before + word.len()]
}

/// The page with all settings, a group on each page of it. Below the one that did not take a value it
/// says why. A setting of a saved game can be changed when a game runs.
#[must_use]
pub fn menu(
    settings: &Settings,
    texts: &Texts,
    refused: Option<&Refused>,
    game_runs: bool,
) -> UiModel {
    let known = [
        ("ui", texts.group_ui),
        ("sky", texts.group_sky),
        ("loop", texts.group_loop),
        ("input", texts.group_input),
    ];
    let mut groups: Vec<_> = known.map(|(group, _)| group).to_vec();
    let defs: Vec<_> = settings.defs().iter().collect();
    for def in &defs {
        if !groups.contains(&group(def.name())) {
            groups.push(group(def.name()));
        }
    }
    // The mods come after everything of the engine.
    groups.sort_by_key(|group| group.starts_with(OF_A_MOD));
    let pages = groups.iter().filter_map(|&name| {
        let of_it = defs.iter().filter(|def| group(def.name()) == name);
        let mut rows: Vec<_> = of_it
            .flat_map(|def| setting(settings, texts, def, refused, game_runs))
            .collect();
        if rows.is_empty() {
            return None;
        }
        let reset = UiAction::new(RESET).with(NAME, name);
        // The id of a mod can be longer than the name of a part.
        let id = short(name);
        let reset = button(&format!("reset {id}"), texts.use_defaults, reset);
        rows.push(reset.about(texts.use_defaults_about));
        let title = known.iter().find(|(group, _)| *group == name);
        let title = match (title, name.strip_prefix(OF_A_MOD)) {
            (Some((_, title)), _) => (*title).to_owned(),
            (None, Some(of_mod)) => format!("{}: {of_mod}", texts.of_mod),
            (None, None) => capital(name),
        };
        let rows = list(&format!("list {id}"), rows);
        Some(page(&format!("page {id}"), &title, [rows]))
    });
    let all = [
        text("title", Look::Title, texts.settings),
        tabs("groups", pages),
        row("last", [button(BACK, texts.back, UiAction::new(BACK))]),
    ];
    UiModel::new(id(), column("all", all).with("wide", true))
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
    let id = &short(name);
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
            choice(id, label, options, chosen)
        }
        (_, SettingValue::Text(written)) => {
            field(id, label, &short_text(written)).with("most", i64::from(LETTERS))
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
    let part = part
        .about(&short_text(&about))
        .does(UiAction::new(SET).with(NAME, name));
    let part = if is_open && is_whole {
        part
    } else {
        part.off()
    };
    let refused = refused.filter(|refused| refused.name == name);
    let why = refused.map(|Refused { why, .. }| {
        let why = format!("{}: {why}.", texts.does_not_fit);
        text("refused", Look::Warning, &short_text(&why))
    });
    [Some(part), why].into_iter().flatten().collect()
}

/// Does what the player did on the page. It says why, when a setting does not take the value.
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
                Value::Text(text) => SettingValue::Text(text.clone()),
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
                .filter(|def| group(def.name()) == name && def.owner == Owner::Player);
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

/// The name of a part for a setting.
fn short(name: &str) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    if name.len() <= 60 {
        return name.to_owned();
    }
    let mut hash = DefaultHasher::new();
    name.hash(&mut hash);
    let start: String = name.chars().take(20).collect();
    format!("{start} {:x}", hash.finish())
}

/// A word with a capital letter in front.
fn capital(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

#[cfg(test)]
mod tests;
