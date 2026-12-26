// SPDX-License-Identifier: GPL-3.0-only
//! The rules of the table with made-up rows.

use super::*;

/// A verdict as a file has it, with `more` lines.
fn verdict(word: &str, more: &str) -> String {
    format!(
        "verdict = \"{word}\"\nreason = \"it is made up\"\nsource = \"https://example.org/page\"\ntag = \"documented\"\n{more}\n"
    )
}

/// A table with a way for each sign, and `more`.
fn table(more: &str) -> String {
    let unknown = "[way.nvengine]\nverdict = \"not-known\"\nreason = \"nobody knows it\"\n";
    let ways = [
        ("extender", ""),
        ("extender-plugin", ""),
        ("driver-library", "files = { names = [\"front.dll\"] }"),
        (
            "shader-files",
            "files = { folder = \"shaders\", endings = [\"pso\"] }",
        ),
        (
            "menu-files",
            "files = { folder = \"menus\", endings = [\"xml\"] }",
        ),
    ]
    .map(|(sign, files)| {
        format!("[[way]]\nid = \"{sign}\"\nsign = \"{sign}\"\n{files}\n{unknown}")
    });
    format!("schema = 1\n{}{more}", ways.concat())
}

fn refused(text: &str, want: &str) {
    let error = EngineMods::parse(text).unwrap_err().to_string();
    assert!(error.contains(want), "{error} should contain {want}");
}

fn one(verdict: &str) -> Stand {
    toml::from_str(verdict).unwrap()
}

#[test]
fn there_are_five_verdicts_and_not_known_and_each_has_its_words() {
    let words = Verdict::ALL.map(Verdict::words);
    assert_eq!(
        words,
        [
            "only with the original game",
            "not known",
            "works in part",
            "works",
            "built in",
            "not needed"
        ]
    );
    let mut sorted = Verdict::ALL;
    sorted.sort();
    assert_eq!(sorted, Verdict::ALL, "the report has them in this order");
    let sixth = table(&format!(
        "[[mod]]\nid = \"a\"\nname = \"A\"\n[mod.nvengine]\n{}",
        verdict("almost", "")
    ));
    refused(&sixth, "almost");
}

#[test]
fn a_verdict_that_promises_more_than_it_shows_is_refused() {
    let row = |text: &str| {
        table(&format!(
            "[[mod]]\nid = \"a\"\nname = \"A\"\n[mod.nvengine]\n{text}"
        ))
    };
    refused(&row(&verdict("works", "")), "needs a proof");
    refused(&row(&verdict("built-in", "")), "rows of the catalogue");
    refused(
        &row(&verdict("built-in", "rows = [\"a.b\"]")),
        "`a.b` is no row",
    );
    refused(
        &row("verdict = \"not-needed\"\nreason = \"it is made up\""),
        "its source and its tag",
    );
    let bad = verdict("not-needed", "").replace("https://example.org/page", "a book");
    refused(&row(&bad), "no public page");
    let bad = verdict("not-needed", "").replace("made up", "made up.");
    refused(&row(&bad), "without a full stop");
    assert!(EngineMods::parse(&row(&verdict("works", "proof = \"a/test.rs\""))).is_ok());
}

#[test]
fn each_mistake_of_a_table_is_refused() {
    refused("schema = 2\n", "schema 2");
    refused("schema = 1\n", "no way has the sign Extender");
    refused(
        &table("").replace("menus", "Menus"),
        "`Menus` is not in lower case",
    );
    let way = "way = \"menu-files\"\nsource = \"https://example.org\"\ntag = \"hypothesis\"\n";
    let twice = |more: &str| {
        table(&format!(
            "[[mod]]\nid = \"a\"\nname = \"Lamp Pack\"\nnexus = {{ newvegas = 5 }}\nfiles = [\"a.ini\"]\n{way}[[mod]]\n{more}{way}"
        ))
    };
    refused(&twice("id = \"a\"\nname = \"B\"\n"), "id a is repeated");
    refused(
        &twice("id = \"b\"\nname = \"B\"\nalso = [\"lamp-pack\"]\n"),
        "name lamppack is repeated",
    );
    refused(
        &twice("id = \"b\"\nname = \"B\"\nnexus = { newvegas = 5 }\n"),
        "number 5 of newvegas is repeated",
    );
    refused(
        &twice("id = \"b\"\nname = \"B\"\nfiles = [\"A.INI\"]\n"),
        "file a.ini is repeated",
    );
    assert!(
        EngineMods::parse(&twice(
            "id = \"b\"\nname = \"B\"\nnexus = { fallout3 = 5 }\n"
        ))
        .is_ok()
    );
    let gone = "[[mod]]\nid = \"a\"\nname = \"A\"\nway = \"gone\"\n";
    refused(&table(gone), "no way `gone`");
    refused(
        &table("[[mod]]\nid = \"a\"\nname = \"A\"\n"),
        "either a way",
    );
}

#[test]
fn the_sentence_says_what_is_planned_what_is_only_expected_and_which_setting_does_the_same() {
    let planned = one(&verdict("only-original", "rows = [\"a.b.c\"]"));
    assert_eq!(
        planned.says(),
        "it is made up. It is planned for this engine and not finished"
    );
    assert!(
        planned
            .to_do()
            .unwrap()
            .contains("raul play --engine original")
    );
    let never = one(&verdict("only-original", ""));
    assert_eq!(never.says(), "it is made up");
    let part = one(&verdict("works-in-part", ""));
    assert!(part.is_expected() && part.says().contains("nobody has tried it"));
    assert_eq!(part.to_do(), None);
    let tried = one(&verdict("works-in-part", "proof = \"a/test.rs\""));
    assert_eq!(tried.says(), "it is made up");
    let set = one(&verdict("not-needed", "settings = [\"a.b\", \"c.d\"]"));
    assert!(
        set.says()
            .ends_with(". Where to set it in the engine: `a.b` and `c.d`")
    );
    let own = one(&verdict("not-needed", "todo = \"take it out\""));
    assert_eq!(own.to_do(), Some("take it out"));
}

#[test]
fn a_mod_is_found_by_its_number_in_its_game_by_its_name_or_by_its_file() {
    let way = "way = \"menu-files\"\nsource = \"https://example.org\"\ntag = \"hypothesis\"\n";
    let mods = EngineMods::parse(&table(&format!(
        "[[mod]]\nid = \"lamps\"\nname = \"Lamp Pack\"\nalso = [\"LP\"]\nnexus = {{ newvegas = 5 }}\nfiles = [\"lamps.ini\"]\n{way}\
         [[mod]]\nid = \"rugs\"\nname = \"Rugs\"\n{way}"
    )))
    .unwrap();
    let id = |found: Option<&EngineMod>| found.map(|one| one.id.clone());
    assert_eq!(id(mods.by_number("newvegas", 5)).unwrap(), "lamps");
    assert_eq!(mods.by_number("fallout3", 5), None);
    assert_eq!(id(mods.by_name("lamp-pack!")).unwrap(), "lamps");
    assert_eq!(id(mods.by_name("lp")).unwrap(), "lamps");
    assert_eq!(mods.by_name("Lamp Pack 2"), None);
    assert_eq!(id(mods.by_name("Rugs")).unwrap(), "rugs");
    assert_eq!(id(mods.by_file("Some/Folder/Lamps.INI")).unwrap(), "lamps");
    for (path, sign) in [
        ("Front.dll", Some(Sign::DriverLibrary)),
        ("deep/er/front.dll", Some(Sign::DriverLibrary)),
        ("Shaders/Loose/a.PSO", Some(Sign::ShaderFiles)),
        ("Menus/Main/hud.xml", Some(Sign::MenuFiles)),
        ("shaders/readme.txt", None),
        ("shadersold/a.pso", None),
        ("textures/menus/a.xml", None),
    ] {
        assert_eq!(mods.sign_of(path), sign, "{path}");
    }
    assert_eq!(
        mods.way_of(Sign::MenuFiles).unwrap().nvengine.verdict,
        Verdict::NotKnown
    );
}

#[test]
fn the_shipped_table_is_valid_and_knows_the_tools_beside_the_game_by_their_files() {
    let table = EngineMods::builtin();
    for (file, id) in [
        ("ENBSeries.ini", "enb"),
        ("enblocal.ini", "enb"),
        ("ReShade.ini", "reshade"),
        ("dxvk.conf", "dxvk"),
    ] {
        assert_eq!(table.by_file(file).unwrap().id, id);
    }
    for library in ["d3d9.dll", "DXGI.dll", "opengl32.dll"] {
        assert_eq!(table.sign_of(library), Some(Sign::DriverLibrary));
        assert_eq!(
            table.by_file(library),
            None,
            "its name does not say whose it is"
        );
    }
    assert_eq!(
        table.sign_of("Shaders/Loose/a.pso"),
        Some(Sign::ShaderFiles)
    );
    assert_eq!(
        table.sign_of("menus/main/hud_main_menu.xml"),
        Some(Sign::MenuFiles)
    );
}
