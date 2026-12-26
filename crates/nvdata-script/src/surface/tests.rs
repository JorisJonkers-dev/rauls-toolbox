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
fn the_overview_page_is_up_to_date_and_the_reference_with_it() {
    // The name lets the command that writes `FUNCTIONS.md` after a new row write the reference too.
    assert_golden(&reference().join("api.json"), &real().json());
}
