// SPDX-License-Identifier: GPL-3.0-only
//! The rules of the table with made-up rows, and the shipped rows against the feature catalogue of the engine.

use super::*;
use crate::Catalog;
use std::path::{Path, PathBuf};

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

/// The root of the repository.
fn root() -> PathBuf {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    own.parent().and_then(Path::parent).unwrap().to_owned()
}

#[derive(Deserialize)]
struct RowsOfASet {
    group: Group,
    #[serde(default)]
    item: Vec<Item>,
}

#[derive(Deserialize)]
struct Group {
    id: String,
}

#[derive(Deserialize)]
struct Item {
    id: String,
    status: String,
}

/// Every row of the feature catalogue of the engine with its state.
fn rows() -> BTreeMap<String, String> {
    let mut rows = BTreeMap::new();
    let folders = std::fs::read_dir(root().join("catalogue").join("nvengine")).unwrap();
    for folder in folders.map(|entry| entry.unwrap().path()) {
        let Ok(files) = std::fs::read_dir(&folder) else {
            continue;
        };
        for file in files.map(|entry| entry.unwrap().path()) {
            if file.extension().is_none_or(|ending| ending != "toml") {
                continue;
            }
            let set: RowsOfASet = toml::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
            let rows_of_it = set.item.into_iter();
            rows.extend(rows_of_it.map(|row| (format!("{}.{}", set.group.id, row.id), row.status)));
        }
    }
    rows
}

/// What is wrong with `stand` beside the rows of the catalogue, whose states are `rows`.
fn wrong_with(stand: &Stand, rows: &BTreeMap<String, String>) -> Vec<String> {
    let done = matches!(stand.verdict, Verdict::BuiltIn | Verdict::Works);
    let wrong = |row: &String| match rows.get(row).map(String::as_str) {
        None => Some(format!("there is no row {row}")),
        Some(state) if done && state != "implemented" => Some(format!(
            "{} hangs on {row}, which is {state}",
            stand.verdict.words()
        )),
        Some("n/a") if stand.is_planned() => Some(format!("{row} is not planned")),
        Some(_) => None,
    };
    let mut found: Vec<String> = stand.rows.iter().filter_map(wrong).collect();
    let is_done = |row: &String| rows.get(row).is_some_and(|state| state == "implemented");
    if stand.is_planned() && stand.rows.iter().all(is_done) {
        found.push("it says that the engine has not finished it, and every row is done".to_owned());
    }
    found
}

/// Every verdict that is shipped, with the name of its row.
fn shipped() -> Vec<(String, Stand)> {
    let table = EngineMods::builtin();
    let ways = table.ways.into_iter().map(|way| (way.id, way.nvengine));
    let mods = table.mods.into_iter().map(|one| (one.id, one.stand));
    let plugins = Catalog::builtin().plugins.into_iter();
    let plugins = plugins.map(|plugin| {
        let stand = plugin
            .nvengine
            .unwrap_or_else(|| panic!("{}: a shipped plugin says how it stands", plugin.id));
        (plugin.id, stand)
    });
    ways.chain(mods).chain(plugins).collect()
}

#[test]
fn a_verdict_that_says_built_in_fails_while_its_row_is_not_done() {
    let rows: BTreeMap<String, String> = [
        ("a.b.done", "implemented"),
        ("a.b.half", "partial"),
        ("a.b.never", "n/a"),
    ]
    .map(|(row, state)| (row.to_owned(), state.to_owned()))
    .into();
    let with =
        |word: &str, row: &str| one(&verdict(word, &format!("rows = [\"a.b.done\", \"{row}\"]")));
    assert_eq!(wrong_with(&with("built-in", "a.b.done"), &rows), [""; 0]);
    assert_eq!(
        wrong_with(&with("built-in", "a.b.half"), &rows),
        ["built in hangs on a.b.half, which is partial"]
    );
    assert_eq!(wrong_with(&with("works", "a.b.half"), &rows).len(), 1);
    assert_eq!(
        wrong_with(&with("works-in-part", "a.b.half"), &rows),
        [""; 0]
    );
    assert_eq!(
        wrong_with(&with("only-original", "a.b.gone"), &rows),
        ["there is no row a.b.gone"]
    );
    assert_eq!(
        wrong_with(&with("only-original", "a.b.half"), &rows),
        [""; 0]
    );
    assert_eq!(
        wrong_with(&with("only-original", "a.b.done"), &rows),
        ["it says that the engine has not finished it, and every row is done"]
    );
    assert_eq!(
        wrong_with(&with("only-original", "a.b.never"), &rows),
        ["a.b.never is not planned"]
    );
}

#[test]
fn no_shipped_verdict_says_more_than_the_catalogue_and_each_proof_is_there() {
    let rows = rows();
    assert!(rows.len() > 500, "{}", rows.len());
    let mut wrong = Vec::new();
    for (id, stand) in shipped() {
        let about = wrong_with(&stand, &rows).into_iter();
        wrong.extend(about.map(|what| format!("{id}: {what}")));
        if let Some(proof) = &stand.proof {
            let file = proof.split('/').fold(root(), |path, part| path.join(part));
            assert!(file.is_file(), "{id}: {proof} is not there");
        }
    }
    assert!(
        wrong.is_empty(),
        "change the verdict in nvengine-mods.toml or nvse-plugins.toml, so that it says what is there: {wrong:#?}"
    );
}

#[test]
fn each_shipped_setting_is_one_that_the_engine_has() {
    let page = root()
        .join("docs")
        .join("features")
        .join("engine-settings.md");
    let page = std::fs::read_to_string(page).unwrap();
    for (id, stand) in shipped() {
        for setting in &stand.settings {
            assert!(page.contains(&format!("| `{setting}`")), "{id}: {setting}");
        }
    }
}

#[test]
fn the_packs_and_the_display_mods_that_people_ask_for_have_a_verdict() {
    let mods = EngineMods::builtin();
    for (name, words) in [
        ("SALVO 2", "works in part"),
        ("NMC's Texture Pack", "works in part"),
        ("JAM - Just Assorted Mods", "only with the original game"),
        ("Vanilla UI Plus", "only with the original game"),
        ("ENB", "only with the original game"),
        ("DXVK", "not needed"),
    ] {
        let found = mods.by_name(name).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(found.stand.verdict.words(), words, "{name}");
    }
    for (game, number) in [("newvegas", 43135), ("fallout3", 12056)] {
        assert_eq!(mods.by_number(game, number).unwrap().id, "nmc");
    }
}
