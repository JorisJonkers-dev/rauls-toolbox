// SPDX-License-Identifier: GPL-3.0-only

//! The rows of the settings. They are made from the declarations, so a setting has its place as soon as a crate declares it.
//! [`nvengine_ui::screens::settings`] says on which page each one is and what else is there.

use std::time::Duration;

use nvengine_looks::Costs;
use nvengine_settings::{
    NotSet, Owner, SettingDef, SettingKind, SettingValue, Settings, TakesEffect,
};
use nvengine_ui::parts::{choice, field, slider, switch, text};
use nvengine_ui::screens::settings::{
    self as page, Preview, Setting, is_seen, name_of_part, page_of,
};
use nvengine_ui::{Branch, Game, Look, Texts, UiAction, UiModel, Value, filled};

use crate::OptionPreview;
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
/// Moves the line between the two pictures of the preview.
pub const SPLIT: &str = "settings.preview-split";
/// Shows the preview on the whole screen.
pub const WHOLE: &str = "settings.preview-whole";
/// Closes that again.
pub const NOT_WHOLE: &str = "settings.preview-close";
/// Keeps every value that is tried.
pub const APPLY: &str = "settings.apply";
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
/// says why. One of a saved game can be changed when a game runs. Beside the switch of each effect is the time that it costs on
/// the graphics card, or `not measured`, when the program has [`Costs`].
#[must_use]
pub fn menu(
    settings: &Settings,
    texts: &Texts,
    game: Game,
    refused: Option<&Refused>,
    game_runs: bool,
    costs: Option<&Costs>,
    preview: &OptionPreview,
) -> UiModel {
    let all = settings.defs().iter().map(|def| Setting {
        name: def.name().to_owned(),
        parts: setting(settings, texts, def, refused, game_runs, costs, preview),
    });
    let is_shown = preview.is_drawn && preview.option.is_some();
    let beside = is_shown.then(|| Preview {
        split: (preview.split, UiAction::new(SPLIT)),
        enlarged: preview.enlarged,
        whole: UiAction::new(WHOLE),
    });
    let is_tried = settings.tried().next().is_some();
    let apply = is_tried.then(|| UiAction::new(APPLY));
    let reset = |page: &str| UiAction::new(ASK_RESET).with(NAME, page);
    let actions = (reset, UiAction::new(BACK));
    page::menu_with_preview(texts, game, all.collect(), (beside, apply), actions)
}

/// The preview on the whole screen, about the option that it shows.
#[must_use]
pub fn whole_preview(settings: &Settings, texts: &Texts, preview: &OptionPreview) -> UiModel {
    let option = preview.option.as_deref().unwrap_or_default();
    let def = settings.defs().get(option);
    let name = def.map_or("", |def| def.setting.label.as_str());
    let actions = [SPLIT, NOT_WHOLE].map(UiAction::new);
    page::whole_preview(texts, &short_text(name), preview.split, actions)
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
    costs: Option<&Costs>,
    preview: &OptionPreview,
) -> Vec<Branch> {
    let name = def.name();
    // The name of a setting of a mod can be longer than that of a part.
    let id = &name_of_part(name);
    let label = &short_text(&def.setting.label);
    let value = settings.shown(name).unwrap_or(&def.setting.default);
    let is_tried = settings.chosen(name) != Some(value);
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
    let is_it = preview.is_drawn && preview.option.as_deref() == Some(name);
    let cost = cost(texts, preview, is_tried).filter(|_| is_it);
    let memory = memory(texts, preview).filter(|_| is_it && is_tried);
    let needs = needs(settings, texts, preview).filter(|_| is_it);
    let before = if is_tried {
        settings.chosen(name)
    } else {
        settings.value(name)
    };
    let in_force = before.filter(|in_force| *in_force != value);
    let in_force = in_force.map(|in_force| said(texts, def, in_force));
    let in_force = in_force.iter().map(|is| [texts.fact_now, is]);
    let facts = in_force.chain([[texts.fact_at_first, &at_first]]);
    // What is only tried until the player applies it does not take effect at once.
    let counts =
        (!is_only_tried(settings, name, preview.is_drawn)).then_some([texts.fact_counts, counts]);
    let facts = facts.chain(counts);
    let cost = cost.iter().map(|is| [texts.gpu_time, is]);
    let memory = memory.iter().map(|is| [texts.gpu_memory, is]);
    let needs = needs.iter().map(|is| [texts.requires, is]);
    let facts: Vec<_> = facts.chain(needs).chain(cost).chain(memory).collect();
    let mut part = part.does(UiAction::new(SET).with(NAME, name)).known(&facts);
    // What the effect costs that this switch turns on, when the program measured it, stands beside it.
    if let Some(cost) = costs.and_then(|costs| costs.beside(name)) {
        let of_the_effect = cost.to_string();
        part = part.known(&[[texts.effect_time, of_the_effect.as_str()]]);
    }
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

/// The option without which this one does nothing, with the value that it has to have. Nothing when it has that already.
fn needs(settings: &Settings, texts: &Texts, preview: &OptionPreview) -> Option<String> {
    let (other, value) = preview.needs.as_ref()?;
    let def = settings.defs().get(other)?;
    let value = said(texts, def, value);
    Some(short_text(&format!("{}: {value}", def.setting.label)))
}

/// How long the graphics card takes for the preview: with the value that counts, and with the one that is tried.
fn cost(texts: &Texts, preview: &OptionPreview, is_tried: bool) -> Option<String> {
    let [before, after] = preview.costs;
    let said = |time: Duration| {
        let time = format!("{:.2}", time.as_secs_f64() * 1000.0);
        filled(texts.milliseconds, &[("time", &time)])
    };
    let before = said(before?);
    if !is_tried {
        return Some(before);
    }
    let after = said(after?);
    let both = [("before", before.as_str()), ("after", after.as_str())];
    Some(filled(texts.from_to, &both))
}

/// How much memory of the graphics card the program has with the value that counts and with the one that is tried. Nothing where
/// that is the same, but for the megabyte by which it goes up and down by itself.
fn memory(texts: &Texts, preview: &OptionPreview) -> Option<String> {
    let whole = |bytes: u64| (bytes + 500_000) / 1_000_000;
    let [before, after] = preview.memory;
    let [before, after] = [whole(before?), whole(after?)];
    let is_other = before.abs_diff(after) > 1;
    let [before, after] =
        [before, after].map(|size| filled(texts.megabytes, &[("size", &size.to_string())]));
    let words = [("before", before.as_str()), ("after", after.as_str())];
    is_other.then(|| filled(texts.from_to, &words))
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

/// Whether a new value of this setting is only tried until the player applies it: with a preview, an option of the picture.
fn is_only_tried(settings: &Settings, name: &str, has_preview: bool) -> bool {
    has_preview && is_seen(name) && settings.can_try(name)
}

/// Gives the setting of this action its default. With a preview an option of the picture only tries that, as [`follow`] does.
pub fn put_back(settings: &mut Settings, action: &UiAction, has_preview: bool) {
    if let Some(name) = action.args.text(NAME) {
        // The name comes from a declaration.
        let _ = if is_only_tried(settings, name, has_preview) {
            settings.try_reset(name)
        } else {
            settings.reset(name).map(drop)
        };
    }
}

/// Does what the player did with a setting. It says why, when a setting does not take the value. With a preview an option of the
/// picture is only tried, until the player applies it.
pub fn follow(
    settings: &mut Settings,
    action: &UiAction,
    value: Option<&Value>,
    has_preview: bool,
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
            let set = if is_only_tried(settings, name, has_preview) {
                settings.try_out(name, value)
            } else {
                settings.set(name, value).map(drop)
            };
            let why = match set {
                Ok(()) => return None,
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
