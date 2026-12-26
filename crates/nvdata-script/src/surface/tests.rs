// SPDX-License-Identifier: GPL-3.0-only

//! The description of made-up rows, and the files that are written from the real ones.

use std::path::{Path, PathBuf};

use nvdata_testkit::golden::assert_golden;

use super::*;
use crate::row::parse_group;
use crate::{Catalogue, FormKind};

/// Rows with everything that a row can say, and one that says next to nothing.
const ROWS: &str = r#"
origin = "made-up"

[[function]]
name = "MadeUpGetGlow"
alias = ["mugg", "MadeUpGlow"]
origins = ["older", { id = "made-up", since = "1.2 beta 3" }]
returns = "float"
source = "https://docs.example.org/MadeUpGetGlow"
summary = "Returns how a \"lamp\" glows: the given one, or the reference the function is called on."
on = { kind = "reference", or = "lampRef" }
params = [{ name = "lampRef", type = "form", kind = "light", optional = true }]
needs = ["light"]
effect = "reads"
built = true
since = 2

[[function]]
name = "MadeUpSetGlow"
returns = "nothing"
source = "https://docs.example.org/MadeUpSetGlow"
summary = "Lets somebody glow for the hours in a global."
on = "actor"
params = [
    { name = "global", type = "form", kind = "global" },
    { name = "how", type = "int", optional = true },
]
needs = ["light", "actors"]
effect = "writes"
built = true
since = 1

[[function]]
name = "madeUpCount"
returns = "int"
source = "https://docs.example.org/madeUpCount"
summary = "Returns how many values it was given."
rest = { name = "madeValue", type = "any", most = 15 }
effect = "reads"

[[function]]
name = "MadeUpTake"
returns = "form"
source = "observation:made-up-take"
summary = "Takes a thing out of a list and returns it."
params = [{ name = "from", type = "form", kind = "form_list" }]
needs = ["inventory"]
effect = "both"
built = true
since = 1

[[function]]
name = "MadeUpEnd"
returns = "nothing"
source = "https://docs.example.org/MadeUpEnd"
summary = "Ends what was made up."
"#;

const FAMILIES: &str = r#"
[[family]]
id = "glow"
title = "What glows"
wiki = []

[[family]]
id = "rest"
title = "What is left"
wiki = []
"#;

const LISTS: &[(&str, &str)] = &[
    (
        "made_up",
        r#"
origin = "made-up"
title = "The made-up extender"
pages = "https://docs.example.org/"
functions = [
    { name = "madeUpCount", family = "rest" },
    { name = "MadeUpEnd", family = "rest" },
    { name = "MadeUpGetGlow", family = "glow", also = ["older"] },
    { name = "MadeUpSetGlow", family = "glow" },
    { name = "MadeUpTake", family = "rest" },
    { name = "MadeUpZero", family = "glow", also = ["older"] },
]
"#,
    ),
    (
        "older",
        r#"
origin = "older"
title = "The older extender"
pages = "https://docs.example.org/"
functions = [
    { name = "MadeUpAsk", family = "glow", seen_on = "https://docs.example.org/all" },
]
"#,
    ),
];

fn made_up() -> Surface {
    let group = parse_group("made_up", ROWS).expect("a group");
    let names = Names::from_files(FAMILIES, LISTS).expect("lists of names");
    Surface::of(&group.functions, &names)
}

/// The description of the functions that exist. The made-up rows of the catalogue are none.
fn real() -> Surface {
    let catalogue = Catalogue::builtin().expect("every group file reads");
    let names = Names::builtin().expect("every list of names reads");
    let rows = catalogue.functions();
    Surface::of(rows.filter(|row| row.source != Source::Synthetic), &names)
}

fn golden(file: &str) -> PathBuf {
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    crate_folder.join("src/surface/golden").join(file)
}

/// Where the reference is.
fn reference() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference")
}

fn one<'a>(surface: &'a Surface, name: &str) -> &'a Described {
    let mut functions = surface.functions.iter();
    functions.find(|one| one.name == name).expect(name)
}

#[test]
fn made_up_rows_give_the_golden_description() {
    assert_golden(&golden("api.json"), &made_up().json());
}

#[test]
fn the_functions_stand_by_their_names_and_those_without_a_row_apart() {
    let surface = made_up();
    let functions: Vec<&str> = surface.functions.iter().map(|one| &*one.name).collect();
    assert_eq!(
        functions,
        [
            "madeUpCount",
            "MadeUpEnd",
            "MadeUpGetGlow",
            "MadeUpSetGlow",
            "MadeUpTake"
        ]
    );
    let others: Vec<&str> = surface.undescribed.iter().map(|one| &*one.name).collect();
    assert_eq!(others, ["MadeUpAsk", "MadeUpZero"]);
    // The table is as new as its newest body.
    assert_eq!(surface.table, 2);
}

#[test]
fn a_permission_is_what_the_row_needs_and_whether_it_reads_or_writes() {
    let surface = made_up();
    let permissions = |name| one(&surface, name).permissions.clone();
    let list = |words: &[&str]| Ok(words.iter().map(|&word| word.to_owned()).collect());
    assert_eq!(permissions("MadeUpGetGlow"), list(&["light.read"]));
    let both = &["light.write", "actors.write"];
    assert_eq!(permissions("MadeUpSetGlow"), list(both));
    // It needs nothing, and that is not the same as that no mod can call it.
    assert_eq!(permissions("madeUpCount"), list(&[]));
    assert_eq!(permissions("MadeUpTake"), Err(Refused::Both));
    assert_eq!(permissions("MadeUpEnd"), Err(Refused::Unsorted));
}

#[test]
fn the_screen_is_shown_a_sound_is_run_and_files_are_for_no_mod() {
    let of = |needs: &str, effect: &str| {
        let row = format!(
            "origin = \"made-up\"\n[[function]]\nname = \"MadeUp\"\nreturns = \"int\"\n\
             source = \"https://docs.example.org/MadeUp\"\nsummary = \"Made up.\"\n\
             needs = [{needs}]\neffect = \"{effect}\"\n"
        );
        let group = parse_group("made_up", &row).expect("a group");
        let surface = Surface::of(&group.functions, &Names::default());
        let permissions = surface.functions[0].permissions.clone();
        permissions.map(|words| words.join(" "))
    };
    let all = "\"ui\", \"sound\", \"mod_data\"";
    assert_eq!(
        of(all, "writes").as_deref(),
        Ok("ui.show sound.run mod_data.write")
    );
    assert_eq!(
        of(all, "reads").as_deref(),
        Ok("ui.read sound.read mod_data.read")
    );
    // Whatever such a row does, the host never gives a mod the permission.
    for effect in ["reads", "writes", "both", "unsorted"] {
        assert_eq!(of("\"time\", \"files\"", effect), Err(Refused::Files));
    }
}

#[test]
fn a_row_that_is_on_no_list_is_described_without_a_family() {
    let group = parse_group("made_up", ROWS).expect("a group");
    let surface = Surface::of(&group.functions, &Names::default());
    let glow = one(&surface, "MadeUpGetGlow");
    assert_eq!(glow.family, None);
    let lamp = &glow.params[0];
    assert_eq!((lamp.kind, lamp.optional), (Some(FormKind::Light), true));
    assert_eq!(surface.undescribed, []);
}

#[test]
fn made_up_rows_give_the_golden_pages() {
    let files = files(&made_up());
    let names: Vec<&str> = files.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        ["README.md", "api.json", "glow.md", "names.md", "rest.md"]
    );
    for name in ["glow.md", "names.md", "rest.md"] {
        assert_golden(&golden(name), &files[name]);
    }
}

#[test]
fn a_function_without_a_body_or_without_a_row_says_that_it_does_not_work() {
    let files = files(&made_up());
    let entry = |file: &str, name: &str| {
        let (_, entry) = files[file]
            .split_once(&format!("### {name}\n"))
            .expect(name);
        let entry = entry.split("\n### ").next().expect("its text");
        entry.split("\n## ").next().expect("its text").to_owned()
    };
    assert!(entry("rest.md", "MadeUpEnd").contains("- **Works:** **no**. "));
    assert!(entry("glow.md", "MadeUpSetGlow").contains("- **Works:** yes, since version 1 "));
    let (_, others) = files["glow.md"]
        .split_once("\n## Not described yet\n")
        .expect("the part");
    assert!(others.contains("None of them works yet."));
    assert!(others.contains("`MadeUpZero`"));
}

#[test]
fn the_first_page_counts_what_the_pages_hold() {
    let page = &files(&made_up())["README.md"];
    for line in [
        "| [What glows](glow.md) | 4 | 2 | 2 |",
        "| [What is left](rest.md) | 3 | 3 | 1 |",
        "| **All** | 7 | 5 | 3 |",
    ] {
        assert!(page.contains(line), "{line}: {page}");
    }
    assert!(page.contains("This is version 2. "));
}

#[test]
fn a_page_that_would_be_too_long_goes_on_in_another_one() {
    let surface = made_up();
    let limit = 2 * 1024 + 900;
    let files = page::files_up_to(&surface, limit);
    let glow = ["glow.md", "glow-2.md"].map(|name| &files[name]);
    assert!(!files.contains_key("glow-3.md"));
    assert!(glow[0].starts_with("# What glows, page 1 of 2\n\npage 1, [page 2](glow-2.md)\n"));
    assert!(glow[1].starts_with("# What glows, page 2 of 2\n\n[page 1](glow.md), page 2\n"));
    assert!(glow.iter().all(|page| page.len() <= limit));
    // Every function is on one of them, under its heading, and the page of the names leads to the right one.
    assert!(glow[0].contains("## Functions\n\n### MadeUpGetGlow\n"));
    assert!(glow[1].contains("## Functions\n\n### MadeUpSetGlow\n"));
    let names = &files["names.md"];
    assert!(names.contains("- [MadeUpGetGlow](glow.md#madeupgetglow)\n"));
    assert!(names.contains("- [MadeUpSetGlow](glow-2.md#madeupsetglow)\n"));
    assert!(files["README.md"].contains("| [What glows](glow.md), [page 2](glow-2.md) | 4 |"));
}

#[test]
fn every_name_leads_to_a_page_that_has_it() {
    let surface = real();
    let files = files(&surface);
    let names = files.iter().filter(|(file, _)| file.starts_with("names"));
    let names: String = names.map(|(_, text)| text.as_str()).collect();
    for function in &surface.functions {
        let name = &function.name;
        let link = format!("- [{name}](");
        let (_, link) = names.split_once(&link).expect(name);
        let (file, place) = link
            .split_once(')')
            .and_then(|(link, _)| link.split_once('#'))
            .expect(name);
        assert_eq!(place, name.to_ascii_lowercase());
        assert!(files[file].contains(&format!("\n### {name}\n")), "{name}");
        for also in &function.also {
            assert!(names.contains(&format!("- {also}: see [{name}]")), "{also}");
        }
    }
    for function in &surface.undescribed {
        let name = &function.name;
        let link = format!("- [{name}][");
        let (_, link) = names.split_once(&link).expect(name);
        let (at, _) = link.split_once(']').expect(name);
        let end = format!("\n[{at}]: ");
        let (_, file) = names.split_once(&end).expect(name);
        let file = file.lines().next().expect("a file");
        assert!(files[file].contains(&format!("`{name}`")), "{name}: {file}");
    }
}

#[test]
fn no_page_is_longer_than_a_reader_wants() {
    for (file, text) in files(&real()) {
        let page = file != "api.json";
        assert!(!page || text.len() <= LIMIT, "{file}: {}", text.len());
        // guard.toml refuses a larger file.
        assert!(text.len() < 1024 * 1024, "{file}: {}", text.len());
    }
}

#[test]
fn the_overview_page_is_up_to_date_and_the_reference_with_it() {
    // The name lets the command that writes `FUNCTIONS.md` after a new row write the reference too.
    let files = files(&real());
    for (file, text) in &files {
        assert_golden(&reference().join(file), text);
    }
    // A page that is written no more is not left behind.
    for file in std::fs::read_dir(reference()).expect("the reference") {
        let path = file.expect("a file").path();
        let name = path.file_name().and_then(|name| name.to_str());
        if name.is_some_and(|name| files.contains_key(name)) {
            continue;
        }
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::remove_file(&path).expect("an old page goes");
        } else {
            panic!("{}: nothing writes this file, delete it", path.display());
        }
    }
}
