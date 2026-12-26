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
    let menu = menu(settings, &ENGLISH, Game::NewVegas, refused, game_runs);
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
    assert_eq!(about, Some("How many. Requires a restart."));
    // What has no page of its own is on that of the engine, and each mod has one.
    let pages: Vec<_> = tree
        .parts()
        .iter()
        .filter(|part| matches!(part.kind, Kind::Page { .. }))
        .map(|part| part.kind.text())
        .collect();
    let ours = ["Advanced", "Mod: bells", "Mod: lamps"];
    assert_eq!(
        pages[..5],
        ["Gameplay", "Display", "Audio", "Interface", "Controls"]
    );
    assert_eq!(pages[5..], ours);
}

#[test]
fn a_value_that_waits_for_a_restart_is_not_the_one_that_it_says_is_in_force() {
    let mut settings = settings();
    let facts = |settings: &Settings| {
        let tree = tree(settings, None, false);
        let part = tree
            .parts()
            .iter()
            .find(|part| part.id.as_str() == "example.count");
        let part = part.unwrap();
        let Kind::Slider { value, .. } = part.kind else {
            panic!("a number is a slider");
        };
        let facts = part.facts.iter().map(|[what, is]| format!("{what}: {is}"));
        (value, facts.collect::<Vec<_>>().join(", "))
    };
    let at_first = "Default: 40, Takes effect: After a restart";
    assert_eq!(facts(&settings), (40, at_first.to_owned()));
    settings
        .set("example.count", SettingValue::Integer(80))
        .unwrap();
    assert_eq!(facts(&settings), (80, format!("Current: 40, {at_first}")));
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
        let hard = hard.unwrap();
        assert_eq!(hard.locked, !game_runs);
        let about = hard.about.as_deref().unwrap();
        assert_eq!(about.contains(ENGLISH.of_a_saved_game), !game_runs);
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
        "Invalid value: it is longer than four letters."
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
        ("example.mist", Value::Text("Thick".to_owned())),
        (long.as_str(), Value::Text("new".to_owned())),
    ] {
        let set = action(&shown, &name_of_part(name));
        assert_eq!(follow(&mut settings, &set, Some(&value)), None);
        assert!(settings.is_chosen(name), "{name}");
    }
    assert_eq!(settings.get(MIST), "thick");
    let other = Value::Text("Bea".to_owned());
    let of_a_mod = action(&shown, "mod.bells.name");
    follow(&mut settings, &of_a_mod, Some(&other));
    // The button only asks, and the answer does it.
    let asks = action(&shown, "reset engine");
    assert_eq!(follow(&mut settings, &asks, None), None);
    assert!(settings.is_chosen("example.lamps"));
    assert_eq!(asks_about(&of_a_mod), None);
    let page = asks_about(&asks).unwrap();
    let question = question(&ENGLISH, page, nvengine_ui::screens::MOMENT);
    let question = UiTree::check(&question, &Limits::OF_A_MOD).unwrap();
    let reset = action(&question, "reset");
    assert_eq!(follow(&mut settings, &reset, None), None);
    let chosen: Vec<_> = names
        .iter()
        .filter(|name| settings.is_chosen(name))
        .collect();
    assert_eq!(chosen, ["mod.bells.name"]);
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
    assert!(cut[0].locked);
}

#[test]
fn the_words_of_a_choice_are_written_as_people_write_them() {
    let options = |all: &[&str]| all.iter().map(|&one| one.to_owned()).collect::<Vec<_>>();
    let looks = options(&["auto", "new-vegas", "fallout-3"]);
    assert_eq!(words(&looks), ["Auto", "New Vegas", "Fallout 3"]);
    let many = options(&["off", "fxaa", "msaa-4x", "very-easy", "16x"]);
    let written = ["Off", "FXAA", "MSAA 4x", "Very easy", "16x"];
    assert_eq!(words(&many), written);
    // Two that would be the same stay as they were declared.
    let same = options(&["a-b", "a_b", "c"]);
    assert_eq!(words(&same), same);
}
