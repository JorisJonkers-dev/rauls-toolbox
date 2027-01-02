// SPDX-License-Identifier: GPL-3.0-only
//! What the report says for made-up Mods and tools, from what was seen alone and without a disk.

use super::*;
use crate::engine_signs::SeenMod;
use crate::testing::{catalog, entry};
use nvmod_core::Game;
use nvmod_core::games::values;

const WORD: &str = "source = \"https://example.org\"\ntag = \"documented\"\n";

/// A table with a way for each sign, a tool that is known by a file, one that is a changed program, and two Mods.
fn table() -> EngineMods {
    let way = |sign: &str, files: &str, verdict: &str| {
        format!(
            "[[way]]\nid = \"{sign}\"\nsign = \"{sign}\"\n{files}\n[way.nvengine]\nverdict = \"{verdict}\"\nreason = \"it is {sign}\"\n{WORD}"
        )
    };
    let row = |id: &str, more: &str, verdict: &str| {
        format!(
            "[[mod]]\nid = \"{id}\"\nname = \"The {id}\"\n{more}\n[mod.nvengine]\nverdict = \"{verdict}\"\nreason = \"it is {id}\"\n{WORD}"
        )
    };
    let text = [
        "schema = 1\n".to_owned(),
        way("extender", "", "only-original"),
        way("extender-plugin", "", "not-known"),
        way(
            "driver-library",
            "files = { names = [\"front.dll\", \"side.dll\"] }",
            "not-known",
        ),
        way(
            "shader-files",
            "files = { folder = \"shaders\", endings = [\"pso\"] }",
            "only-original",
        ),
        way(
            "menu-files",
            "files = { folder = \"menus\", endings = [\"xml\"] }",
            "only-original",
        ),
        row("glow", "files = [\"glow.ini\"]", "only-original"),
        row("patch", "changes_the_program = true", "not-needed"),
        row("rocks", "nexus = { newvegas = 7 }", "works-in-part"),
        row("sands", "nexus = { fallout3 = 7 }", "works-in-part"),
    ];
    EngineMods::parse(&text.concat()).unwrap()
}

/// Two plugins with a verdict, and one that the player added, which has none.
fn plugins() -> Catalog {
    let stand = |verdict: &str| {
        format!("[plugin.nvengine]\nverdict = \"{verdict}\"\nreason = \"it is made up\"\n{WORD}")
    };
    catalog(&[
        entry("clock", "clock.dll", &stand("not-needed")),
        entry("menus", "menus.dll", &stand("only-original")),
        entry("own", "own.dll", ""),
    ])
}

/// What was seen: the names beside the game, the Mods with their numbers, and the files as `Mod: path`.
fn seen(beside: &[&str], mods: &[(&str, Option<u64>)], files: &[(&str, &str)]) -> Seen {
    let place = |name: &str| match name {
        "game" => Place::Game,
        "overwrite" => Place::Overwrite,
        name => Place::Mod(name.to_owned()),
    };
    let own = values(Game::NewVegas).nexus;
    Seen {
        beside: beside.iter().map(ToString::to_string).collect(),
        more_memory: false,
        mods: mods
            .iter()
            .map(|(name, number)| SeenMod {
                name: (*name).to_owned(),
                number: number.map(|number| (own, number)),
            })
            .collect(),
        files: files
            .iter()
            .map(|(name, path)| SeenFile {
                place: place(name),
                path: (*path).to_owned(),
            })
            .collect(),
    }
}

fn judged(seen: &Seen, game: Game) -> OurEngineReport {
    judge(seen, values(game), &table(), &plugins())
}

/// The id, the name and the verdict of each line.
fn lines(report: &OurEngineReport) -> Vec<(&str, &str, Verdict)> {
    let mods = report.mods.iter();
    mods.map(|one| (one.id.as_str(), one.name.as_str(), one.verdict))
        .collect()
}

#[test]
fn a_library_in_front_of_the_driver_is_the_tool_whose_file_is_beside_it_and_else_not_known() {
    let report = judged(
        &seen(&["Front.dll", "Glow.INI", "a.txt"], &[], &[]),
        Game::NewVegas,
    );
    assert_eq!(
        lines(&report),
        [("glow", "The glow", Verdict::OnlyOriginal)]
    );
    assert_eq!(report.mods[0].files, ["Front.dll", "Glow.INI"]);
    assert_eq!(
        (report.mods[0].place, &report.mods[0].in_mod),
        ("game", &None)
    );
    let report = judged(&seen(&["front.dll", "side.dll"], &[], &[]), Game::NewVegas);
    assert_eq!(
        lines(&report),
        [("driver-library", "front.dll", Verdict::NotKnown)],
        "one line for all of them"
    );
    let inside = [("Lamps", "front.dll"), ("Lamps", "deep/glow.ini")];
    let report = judged(&seen(&[], &[("Lamps", None)], &inside), Game::Fallout3);
    assert_eq!(
        lines(&report),
        [("glow", "The glow", Verdict::OnlyOriginal)]
    );
    assert_eq!(report.mods[0].in_mod.as_deref(), Some("Lamps"));
    assert_eq!(report.mods[0].place, "mod");
}

#[test]
fn the_extender_and_its_plugins_have_their_verdict_in_both_games_and_an_unknown_one_is_not_known() {
    for game in Game::ALL {
        let own = &values(game).extender;
        let plugin = |name: &str| format!("{}/Plugins/{name}", own.folder.to_uppercase());
        let (clock, mine, new) = (plugin("Clock.dll"), plugin("own.dll"), plugin("New.dll"));
        let deeper = plugin("deep/no.dll");
        let files = [
            ("Lamps", clock.as_str()),
            ("Lamps", &mine),
            ("game", &new),
            ("Lamps", &deeper),
        ];
        let report = judged(&seen(&[own.library], &[("Lamps", None)], &files), game);
        assert_eq!(
            lines(&report),
            [
                ("extender", own.name, Verdict::OnlyOriginal),
                ("extender-plugin", "New.dll", Verdict::NotKnown),
                ("extender-plugin", "own mod", Verdict::NotKnown),
                ("clock", "clock mod", Verdict::NotNeeded),
            ],
            "{game:?}"
        );
    }
}

/// The ids of the lines, in their order.
fn ids(report: &OurEngineReport) -> Vec<&str> {
    report.mods.iter().map(|one| one.id.as_str()).collect()
}

#[test]
fn a_mod_with_a_row_is_known_by_its_number_or_its_name() {
    let of = |name: &str, number| judged(&seen(&[], &[(name, number)], &[]), Game::NewVegas);
    assert_eq!(ids(&of("Anything", Some(7))), ["rocks"]);
    assert_eq!(ids(&of("the ROCKS!", None)), ["rocks"]);
    // In Tale of Two Wastelands, which is New Vegas here, a Mod can be of Fallout 3.
    assert_eq!(ids(&of("The sands", None)), ["sands"]);
    assert_eq!(ids(&of("The stones", Some(8))), [""; 0]);
}

#[test]
fn a_row_for_the_whole_mod_speaks_for_all_in_it_unless_it_says_that_a_part_works() {
    let plugin = |name: &str| format!("{}/plugins/{name}", values(Game::NewVegas).extender.folder);
    let (new, clock) = (plugin("new.dll"), plugin("clock.dll"));
    let paths = ["Shaders/a.pso", "menus/b.xml", "front.dll", &new, &clock];
    let judged = |name: &str| {
        let files = paths.map(|path| (name, path));
        judged(&seen(&[], &[(name, None)], &files), Game::NewVegas)
    };
    assert_eq!(ids(&judged("The glow")), ["glow", "clock"]);
    assert_eq!(ids(&judged("The patch")), ["patch", "clock"]);
    let guesses = [
        "shader-files",
        "menu-files",
        "driver-library",
        "extender-plugin",
    ];
    let in_part = judged("The rocks");
    assert_eq!(ids(&in_part), [&guesses[..], &["rocks", "clock"]].concat());
    assert!(in_part.mods[4].expected && in_part.mods[4].files.is_empty());
    assert_eq!(ids(&judged("Lamps")), [&guesses[..], &["clock"]].concat());
}

#[test]
fn a_plugin_that_is_not_needed_hides_no_menu_files_and_one_that_works_only_with_the_original_does()
{
    let judged = |library: &str| {
        let folder = values(Game::NewVegas).extender.folder;
        let library = format!("{folder}/plugins/{library}");
        let files = [("Lamps", library.as_str()), ("Lamps", "menus/a.xml")];
        judged(&seen(&[], &[("Lamps", None)], &files), Game::NewVegas)
    };
    assert_eq!(ids(&judged("clock.dll")), ["menu-files", "clock"]);
    assert_eq!(ids(&judged("menus.dll")), ["menus"]);
}

#[test]
fn a_mod_without_a_row_is_known_by_its_shader_and_menu_files_and_the_games_own_are_none() {
    let mut files: Vec<(&str, String)> = (0..5)
        .map(|n| ("Lamps", format!("Shaders/{n}.pso")))
        .collect();
    files.push(("game", "shaders/own.pso".to_owned()));
    files.push(("game", "menus/own.xml".to_owned()));
    files.push(("overwrite", "Menus/new.xml".to_owned()));
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(at, path)| (*at, path.as_str()))
        .collect();
    let report = judged(
        &seen(&[], &[("Lamps", None), ("Rugs", None)], &files),
        Game::NewVegas,
    );
    assert_eq!(
        lines(&report),
        [
            ("shader-files", "Lamps", Verdict::OnlyOriginal),
            ("menu-files", crate::OVERWRITE, Verdict::OnlyOriginal)
        ]
    );
    assert_eq!(
        (report.mods[0].files.len(), report.mods[0].more_files),
        (3, 2)
    );
    assert_eq!(report.mods[1].place, "overwrite");
}

#[test]
fn a_program_that_may_use_more_memory_is_a_tool_that_is_not_needed() {
    let mut seen = seen(&[], &[], &[]);
    assert_eq!(judged(&seen, Game::NewVegas).mods, []);
    seen.more_memory = true;
    let report = judged(&seen, Game::NewVegas);
    assert_eq!(lines(&report), [("patch", "The patch", Verdict::NotNeeded)]);
    assert_eq!(report.counts.values().sum::<usize>(), 1);
    assert_eq!(
        report.counts.len(),
        Verdict::ALL.len(),
        "each verdict has a count"
    );
}

#[test]
fn a_profile_has_one_finding_and_none_when_nothing_is_missing() {
    let nothing = judged(&seen(&[], &[], &[]), Game::NewVegas);
    assert_eq!(nothing.finding("Main"), None);
    assert_eq!(nothing.to_lines(), [""; 0]);
    let fine = judged(&seen(&[], &[("The rocks", None)], &[]), Game::NewVegas);
    assert_eq!(fine.finding("Main"), None);

    let unknown = judged(&seen(&["front.dll"], &[], &[]), Game::NewVegas);
    let finding = unknown.finding("Main").unwrap();
    assert_eq!(
        (finding.code, finding.severity, finding.subject.as_str()),
        ("nvengine.mods", Severity::Info, "Main")
    );
    assert_eq!(
        finding.message,
        "Raul does not know how this stands: front.dll. This does not stop a start with `nvengine`. The report says of each what is missing"
    );

    let names = ["A", "B", "C", "D", "E", "F", "G"];
    let files = names.map(|name| (name, "shaders/a.pso"));
    let many = judged(
        &seen(&["front.dll"], &names.map(|name| (name, None)), &files),
        Game::NewVegas,
    );
    let finding = many.finding("Main").unwrap();
    assert_eq!(finding.severity, Severity::Warning);
    assert!(
        finding.message.starts_with(
            "7 mods and tools of this Profile work only with the original game: A, B, C, D, E and 2 more. Raul does not know"
        ),
        "{}",
        finding.message
    );
}

#[test]
fn a_tool_that_is_there_twice_is_one_name_in_the_finding() {
    let mods = [("Lamps", None), ("Preset", None)];
    let files = [("Lamps", "shaders/a.pso"), ("Preset", "glow.ini")];
    let report = judged(&seen(&["glow.ini"], &mods, &files), Game::NewVegas);
    assert_eq!(report.counts[&Verdict::OnlyOriginal], 3);
    let said = report.finding("Main").unwrap().message;
    let start =
        "2 mods and tools of this Profile work only with the original game: The glow, Lamps. ";
    assert!(said.starts_with(start), "{said}");
}

#[test]
fn the_text_has_a_line_for_each_and_says_once_how_to_play_with_the_original_game() {
    let files = [("Lamps", "shaders/a.pso"), ("Rugs", "menus/a.xml")];
    let mods = [("Lamps", None), ("Rugs", None), ("Rocks 2", Some(7))];
    let report = judged(&seen(&["glow.ini"], &mods, &files), Game::NewVegas);
    assert_eq!(
        report.to_lines().join("\n"),
        "Mods and tools with `nvengine`, the engine of this Instance: 3 only with the original game, 1 works in part\n  \
         [only with the original game] The glow (in the copy of the game): it is glow\n  \
         [only with the original game] Lamps: it is shader-files\n  \
         [only with the original game] Rugs: it is menu-files\n  \
         [works in part] The rocks (in the mod Rocks 2): it is rocks. This is expected: nobody has tried it with this engine yet\n  \
         to have what only the original game gives, play this Profile with it: `raul play --engine original`"
    );
}
