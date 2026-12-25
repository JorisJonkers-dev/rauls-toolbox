// SPDX-License-Identifier: GPL-3.0-only

use nvengine_settings::{SettingKey, TextCheck};
use nvengine_ui::{ENGLISH, Kind, Limits, Part, UiTree};

use super::*;

const LAMPS: SettingKey<bool> = SettingKey::new("example.lamps");
const COUNT: SettingKey<i64> = SettingKey::new("example.count");
const MIST: SettingKey<String> = SettingKey::new("example.mist");

/// A setting of every kind, one of a saved game and one with a name that is too long for a part.
fn settings() -> Settings {
    let short: TextCheck = |text| {
        if text.len() < 5 {
            Ok(())
        } else {
            Err("it is longer than four letters".to_owned())
        }
    };
    let mut settings = Settings::default();
    let defs = [
        SettingDef::switch(LAMPS, "Lamps", "Whether they burn.", false),
        SettingDef::number(COUNT, "Count", "How many.", 0..=1000, 40)
            .takes_effect(TakesEffect::NextStart),
        SettingDef::choice(
            MIST,
            "Mist",
            "How thick.",
            &["none", "thin", "thick"],
            "thin",
        ),
        SettingDef::text("other.word", "Word", "One word.", "bell", short),
        SettingDef::switch(
            SettingKey::new("example.hard"),
            "Hard",
            "More danger.",
            false,
        )
        .of_the_game(),
        SettingDef::text("mod.lamps.colour", "Colour", "Of the light.", "red", short),
        SettingDef::text("mod.bells.name", "Name", "Of the bell.", "Ada", short),
        SettingDef::text(
            &format!("example.{}", "long".repeat(50)),
            "Long",
            "A long name.",
            "",
            short,
        ),
    ];
    for def in defs {
        settings.declare(def).unwrap();
    }
    settings
}

fn tree(settings: &Settings, refused: Option<&Refused>, game_runs: bool) -> UiTree {
    let menu = menu(settings, &ENGLISH, refused, game_runs);
    // What the engine itself opens has more room than a mod gets, and the page needs none of it.
    UiTree::check(&menu, &Limits::OF_A_MOD).unwrap()
}

/// The action of the part with this name, as the player would use it.
fn action(tree: &UiTree, id: &str) -> UiAction {
    let part = tree.parts().iter().find(|part| part.id.as_str() == id);
    part.and_then(|part| part.action.clone()).unwrap()
}

#[test]
fn each_kind_of_setting_is_the_part_that_fits_it() {
    let tree = tree(&settings(), None, false);
    let find = |id: &str| {
        tree.parts()
            .iter()
            .find(|part| part.id.as_str() == id)
            .unwrap()
    };
    assert!(matches!(
        find("example.lamps").kind,
        Kind::Switch { on: false, .. }
    ));
    let Kind::Slider {
        value,
        least,
        most,
        step,
        ..
    } = find("example.count").kind
    else {
        panic!("a number is a slider");
    };
    assert_eq!([value, least, most, step], [40, 0, 1000, 20]);
    assert!(matches!(
        find("example.mist").kind,
        Kind::Choice { chosen: 1, .. }
    ));
    assert!(matches!(&find("other.word").kind, Kind::Field { value, .. } if value == "bell"));
    // What it is for, and when a new value counts.
    let about = find("example.count").about.as_deref();
    assert_eq!(about, Some("How many. Counts from the next start."));
    // Two groups that no table names have the first word as their title, and each mod has its own.
    let pages: Vec<_> = tree
        .parts()
        .iter()
        .filter(|part| matches!(part.kind, Kind::Page { .. }))
        .map(|part| part.kind.text())
        .collect();
    assert_eq!(pages, ["Example", "Other", "Mod: bells", "Mod: lamps"]);
}

#[test]
fn a_setting_of_a_saved_game_can_be_used_when_a_game_runs() {
    let settings = settings();
    for game_runs in [false, true] {
        let tree = tree(&settings, None, game_runs);
        let hard = tree
            .parts()
            .iter()
            .find(|part| part.id.as_str() == "example.hard");
        assert_eq!(hard.unwrap().off, !game_runs);
    }
}

#[test]
fn a_value_that_does_not_fit_is_refused_with_the_reason_under_its_setting() {
    let mut settings = settings();
    let shown = tree(&settings, None, false);
    let word = action(&shown, "other.word");
    let long = Value::Text("longer".to_owned());
    let refused = follow(&mut settings, &word, Some(&long)).unwrap();
    assert_eq!(refused.why, "it is longer than four letters");
    assert_eq!(
        settings.chosen("other.word"),
        Some(&SettingValue::Text("bell".to_owned()))
    );
    let shown = tree(&settings, Some(&refused), false);
    let parts = shown.parts();
    let at = parts
        .iter()
        .position(|part| part.id.as_str() == "other.word")
        .unwrap();
    assert_eq!(
        parts[at + 1].kind.text(),
        "This does not fit: it is longer than four letters."
    );
    // A part has another type than its setting only when somebody else sent the answer.
    let refused = follow(&mut settings, &word, Some(&Value::Bool(true)));
    assert!(refused.is_some());
    assert_eq!(follow(&mut settings, &word, None), None);
}

#[test]
fn every_setting_can_be_changed_and_its_group_set_back() {
    let mut settings = settings();
    let names: Vec<_> = settings
        .defs()
        .iter()
        .map(|def| def.name().to_owned())
        .collect();
    let shown = tree(&settings, None, false);
    let long = names.iter().find(|name| name.len() > 100).unwrap();
    for (name, value) in [
        ("example.lamps", Value::Bool(true)),
        ("example.count", Value::Int(60)),
        ("example.mist", Value::Text("thick".to_owned())),
        (long.as_str(), Value::Text("new".to_owned())),
    ] {
        let set = action(&shown, &short(name));
        assert_eq!(follow(&mut settings, &set, Some(&value)), None);
        assert!(settings.is_chosen(name), "{name}");
    }
    let other = Value::Text("bird".to_owned());
    follow(&mut settings, &action(&shown, "other.word"), Some(&other));
    let reset = action(&shown, "reset example");
    assert_eq!(follow(&mut settings, &reset, None), None);
    let chosen: Vec<_> = names
        .iter()
        .filter(|name| settings.is_chosen(name))
        .collect();
    assert_eq!(chosen, ["other.word"]);
}

#[test]
fn a_step_leads_through_the_range_in_some_sixty_at_most() {
    let steps = [
        (0, 1),
        (0, 10),
        (0, 60),
        (0, 61),
        (50, 200),
        (0, 1000),
        (-500, 500),
    ];
    let steps = steps.map(|(min, max)| step(min, max));
    assert_eq!(steps, [1, 1, 1, 2, 5, 20, 20]);
    // The largest range of all has a step too.
    assert!(step(i64::MIN, i64::MAX) > 0);
    assert_eq!(step(7, 7), 1);
}

#[test]
fn what_somebody_declares_or_writes_never_takes_the_page_away() {
    let mut settings = Settings::default();
    let long = "long ".repeat(1_000);
    let name = format!("mod.{}.word", "a".repeat(200));
    let any = |_: &str| Ok(());
    settings
        .declare(SettingDef::text(&name, &long, &long, &long, any))
        .unwrap();
    let only = SettingKey::new("example.only");
    let only = SettingDef::number(only, "Only", "It has one value.", 7..=7, 7);
    settings.declare(only).unwrap();
    let tree = tree(&settings, None, false);
    let texts: Vec<_> = tree.parts().iter().map(|part| part.kind.text()).collect();
    assert!(texts.contains(&"Only: 7"), "{texts:?}");
    let is_long = |part: &&Part| matches!(&part.kind, Kind::Field { value, .. } if value.len() == usize::from(LETTERS));
    let cut: Vec<_> = tree.parts().iter().filter(is_long).collect();
    // It is a setting of the player and open, but whoever kept it would lose the rest of the text.
    assert_eq!(cut.len(), 1);
    assert!(!cut[0].is_used());
}
