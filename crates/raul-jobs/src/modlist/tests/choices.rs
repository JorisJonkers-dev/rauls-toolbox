// SPDX-License-Identifier: GPL-3.0-only

//! What the installers of a list are answered.

#[cfg(test)]
use nvmod_testkit::ZipBuilder;
use raul_job::Verdict;

use super::*;

/// An installer that asks for a look, and for more when the look is `Red`.
const ASKS: &str = r#"<config><moduleName>Paint</moduleName>
  <installSteps order="Explicit">
    <installStep name="Look"><optionalFileGroups order="Explicit">
      <group name="Style" type="SelectExactlyOne"><plugins order="Explicit">
        <plugin name="Red"><description>the red one</description>
          <files><file source="red.txt" destination="style.txt"/></files>
          <conditionFlags><flag name="style">red</flag></conditionFlags>
          <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
        <plugin name="Blue"><files><file source="blue.txt" destination="style.txt"/></files>
          <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
      </plugins></group>
    </optionalFileGroups></installStep>
    <installStep name="Extras"><visible><dependencies><flagDependency flag="style" value="red"/></dependencies></visible>
      <optionalFileGroups order="Explicit">
        <group name="Bits" type="SelectAny"><plugins order="Explicit">
          <plugin name="Glow"><files><file source="glow.txt" destination="glow.txt"/></files>
            <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
        </plugins></group>
      </optionalFileGroups></installStep>
  </installSteps></config>"#;

/// The archive of a Mod whose installer asks.
pub(super) fn paint() -> Vec<u8> {
    let files = ["red.txt", "blue.txt", "glow.txt"];
    let zip = ZipBuilder::new().file("fomod/ModuleConfig.xml", ASKS.as_bytes());
    let zip = files
        .iter()
        .fold(zip, |zip, name| zip.file(name, name.as_bytes()));
    zip.bytes()
}

/// A Mod whose installer the list answers with `option`, one that nobody answers, and one that asks nothing.
pub(super) fn painted(option: &str) -> String {
    format!(
        r#"
[[mods]]
id = "paint"
name = "Paint"
source = {{ type = "manual", file_name = "Paint.zip" }}
[mods.fomod]
message = "goes with the signs"
[[mods.fomod.choices]]
step = "Look"
group = "Style"
options = [{{ name = "{option}", why = "it is seen from far" }}]

[[mods]]
id = "poster"
name = "Poster"
source = {{ type = "manual", file_name = "Poster.zip" }}

[[mods]]
id = "plain"
name = "Plain"
source = {{ type = "manual", file_name = "Plain.zip" }}
"#
    )
}

const CHOICES: [&str; 2] = ["modlist", "choices"];

fn world(option: &str) -> World {
    let world = world_with(&painted(option));
    world.write("downloads/Paint.zip", &paint());
    world.write("downloads/Poster.zip", &paint());
    let plain = ZipBuilder::new().file("plain.txt", b"plain").bytes();
    world.write("downloads/Plain.zip", &plain);
    world
}

#[test]
fn the_questions_are_answered_while_the_game_runs_and_no_answer_is_kept() {
    let world = world("Red");
    let _game = world.env.lock(&world.folder(), "play").unwrap();
    let looked = world.ok(&CHOICES, json!({"list": "made-up", "mod": "paint"}));
    assert!(looked.text.contains("Look/Style"), "{}", looked.text);
    for more in [
        json!({"choose": ["Look/Style=Blue"]}),
        json!({"clear": true}),
    ] {
        let mut request = json!({"list": "made-up", "mod": "paint"});
        let fields = request.as_object_mut().unwrap();
        fields.extend(more.as_object().unwrap().clone());
        assert_eq!(world.refused(&CHOICES, request), "the Instance is in use");
    }
}

#[test]
fn the_mods_whose_installer_asks_are_shown_with_who_answers() {
    let done = world("Red").ok(&CHOICES, json!({"list": "made-up"}));
    assert_eq!(done.verdict, Verdict::Clean);
    assert_eq!(
        done.text,
        "Paint (paint): the list answers\n  goes with the signs\nPoster (poster): nobody answered yet"
    );
}

#[test]
fn a_check_finds_an_option_that_is_gone_and_a_question_that_nobody_answers() {
    let done = world("Green").ok(&CHOICES, json!({"list": "made-up", "check": true}));
    assert_eq!(done.verdict, Verdict::Problem);
    let problems = |at: usize| &done.value["mods"][at]["problems"][0];
    assert_eq!(problems(0)["kind"], "missing-option");
    assert_eq!(problems(0)["detail"], "`Look/Style` has no option `Green`");
    assert_eq!(problems(1)["kind"], "unanswered");
    assert_eq!(problems(1)["question"], "Look/Style");
}

#[test]
fn the_questions_of_a_mod_are_shown_as_they_follow_from_the_answers() {
    let world = world("Red");
    let done = world.ok(&CHOICES, json!({"list": "made-up", "mod": "paint"}));
    assert_eq!(
        done.text,
        "Paint (paint): the list answers\n  goes with the signs\n\
         \x20 problem: the installer asks `Extras/Bits`, and nobody answered it\n  Look/Style (choose one)\n\
         \x20   [x] Red: the red one (chosen because: it is seen from far)\n    [ ] Blue\n\
         \x20 Extras/Bits (choose any)\n    [ ] Glow"
    );
    let why = world.refused(&CHOICES, json!({"list": "made-up", "mod": "plain"}));
    assert!(why.contains("no installer"), "{why}");
    let why = world.refused(&CHOICES, json!({"list": "made-up", "mod": "nothing"}));
    assert!(why.contains("has no Mod `nothing`"), "{why}");
    std::fs::remove_file(world.folder().join("downloads/Paint.zip")).unwrap();
    let why = world.refused(&CHOICES, json!({"list": "made-up", "mod": "paint"}));
    assert!(why.contains("raul modlist fetch made-up"), "{why}");
}

#[test]
fn an_own_answer_wins_over_the_one_of_the_list_until_it_is_cleared() {
    let world = world("Red");
    let mine = json!({"list": "made-up", "mod": "paint", "choose": ["Look/Style=Blue"]});
    let plan = world.plan(&CHOICES, mine.clone());
    assert!(plan.changes[0].contains("your answers for `Paint` in the Profile `Default`"));
    let done = world.ok(&CHOICES, mine);
    assert!(
        done.text.contains("Paint (paint): you answered"),
        "{}",
        done.text
    );
    // The blue one asks nothing more.
    assert_eq!(done.value["steps"].as_array().unwrap().len(), 1);
    assert!(done.text.contains("[x] Blue"), "{}", done.text);

    let clear = json!({"list": "made-up", "mod": "paint", "clear": true});
    world.ok(&CHOICES, clear.clone());
    let text = world.said(&CHOICES, json!({"list": "made-up"}));
    assert!(text.contains("Paint (paint): the list answers"), "{text}");
    assert!(world.refused(&CHOICES, clear).contains("nothing to clear"));
}

#[test]
fn an_answer_that_the_installer_does_not_take_is_refused() {
    let world = world("Red");
    let refused = |choose: &str| {
        let request = json!({"list": "made-up", "mod": "paint", "choose": [choose]});
        world.refused(&CHOICES, request)
    };
    let why = refused("Look/Style=Green");
    assert!(
        why.contains("no option `Green`") && why.contains("`Red`, `Blue`"),
        "{why}"
    );
    let why = refused("Look/Colour=Red");
    assert!(
        why.contains("does not ask `Look/Colour`") && why.contains("`Look/Style`"),
        "{why}"
    );
    let why = world.refused(
        &CHOICES,
        json!({"list": "made-up", "choose": ["Look/Style=Red"]}),
    );
    assert!(why.contains("--mod"), "{why}");
}

#[test]
fn a_damaged_file_with_own_answers_is_named_and_never_passed_over() {
    let world = world("Red");
    world.write(".raul/choices/Default/made-up.toml", b"schema = 7");
    let why = world.refused(&CHOICES, json!({"list": "made-up"}));
    assert!(why.contains("made-up.toml"), "{why}");
}
