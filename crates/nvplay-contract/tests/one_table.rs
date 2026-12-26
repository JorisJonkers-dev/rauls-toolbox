// SPDX-License-Identifier: GPL-3.0-only

//! What depends on the game is in `src/game.rs` and nowhere else.
//!
//! This reads the source of the simulation, the engine and the crates between a launcher and an
//! engine, and refuses a file that names one of the two games or a value that belongs to one of them.
//! Tests, testkits and comments can name what they like.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// What only the table may name: the two games as `Game` and as `nvdata_records::Game` call them, their
/// words in a plan, their files and folders, their years, and where they are set. The names that a player
/// reads, such as Fallout 3, are free: a text can name a game and depend on none.
const MARKS: [&str; 12] = [
    "NewVegas",
    "new-vegas",
    "FalloutNV",
    "Fallout3",
    "\"fallout3\"",
    "TaleOfTwo",
    "2277",
    "2281",
    "las-vegas",
    "LAS_VEGAS",
    "washington",
    "WASHINGTON",
];

/// The places of the almanac and the words of the setting for them.
const PLACES: &[&str] = &["las-vegas", "LAS_VEGAS", "washington", "WASHINGTON"];

/// The files that may name a game, each with why and with the marks that it may have. The first five stay.
/// The two others have a value of one game that has to come from the table; take a file out when it does.
const MAY: [(&str, &[&str]); 7] = [
    // The table, and the plan that means New Vegas when it does not say its game.
    ("crates/nvplay-contract/src/game.rs", &MARKS),
    ("crates/nvplay-contract/src/plan.rs", &["NewVegas"]),
    // Which layouts of `nvdata-records` a game has. `nvplay-contract` does not link that crate.
    (
        "engine/crates/nvengine-loop/src/plugins.rs",
        &["NewVegas", "Fallout3"],
    ),
    // The two places of the almanac, by their names.
    ("crates/nvsim-almanac/src/date.rs", PLACES),
    // The looks of the menus, and all else in them that depends on the game. A look is a choice of the player in
    // either game and is only named after one.
    (
        "engine/crates/nvengine-ui/src/looks.rs",
        &["NewVegas", "Fallout3", "new-vegas"],
    ),
    // The first day of the clock.
    ("crates/nvsim-time/src/moment.rs", &["2281"]),
    // The place of the real sky.
    ("engine/crates/nvengine-sky/src/lib.rs", PLACES),
];

/// Whether the crate with this name is read.
fn is_read(name: &str) -> bool {
    let families = ["nvsim-", "nvplay-", "raul-engine", "nvengine"];
    families.iter().any(|family| name.starts_with(family)) && !name.ends_with("-testkit")
}

/// The Rust files in `folder` that are no tests.
fn sources(folder: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for path in entries.map(|entry| entry.unwrap().path()) {
        let name = path.file_name().unwrap().to_str().unwrap();
        if path.is_dir() {
            if name != "tests" {
                sources(&path, files);
            }
        } else if path.extension().is_some_and(|end| end == "rs")
            && !["tests.rs", "testing.rs"].contains(&name)
            && !name.ends_with("_tests.rs")
        {
            files.push(path);
        }
    }
}

/// The lines of code, without comments and without the tests at the end, that have a mark which is not
/// in `may`.
fn marked(text: &str, may: &[&str]) -> Vec<String> {
    // A checkout on Windows can have the other ends of lines.
    let text = text.replace("\r\n", "\n");
    let code = text.split("#[cfg(test)]\nmod ").next().unwrap();
    let lines = code.lines().map(str::trim);
    let lines = lines.filter(|line| !line.starts_with("//"));
    let refused = || MARKS.iter().filter(|mark| !may.contains(mark));
    let lines = lines.filter(|line| refused().any(|mark| line.contains(mark)));
    lines.map(str::to_owned).collect()
}

#[test]
fn only_the_table_names_a_game() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut read, mut wrong, mut seen) = (0, Vec::new(), BTreeSet::new());
    for folder in ["crates", "engine/crates"] {
        for entry in std::fs::read_dir(root.join(folder)).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            if !is_read(&name) {
                continue;
            }
            let of_crate = format!("{folder}/{name}/src");
            let source = root.join(&of_crate);
            let mut files = Vec::new();
            sources(&source, &mut files);
            for file in files {
                read += 1;
                let below = file.strip_prefix(&source).unwrap();
                let below: Vec<_> = below.iter().map(|part| part.to_str().unwrap()).collect();
                let path = format!("{of_crate}/{}", below.join("/"));
                let text = std::fs::read_to_string(&file).unwrap();
                let may = MAY.iter().find(|(file, _)| *file == path);
                let lines = marked(&text, may.map_or(&[], |(_, marks)| marks));
                if !lines.is_empty() {
                    wrong.push(format!("{path}: {}", lines.join(" | ")));
                }
                if !marked(&text, &[]).is_empty() {
                    seen.insert(path);
                }
            }
        }
    }
    assert!(read > 300, "only {read} files were read");
    assert!(
        wrong.is_empty(),
        "a value that depends on the game belongs into crates/nvplay-contract/src/game.rs:\n{}",
        wrong.join("\n")
    );
    // No failure: whoever takes a value out of such a file works in another crate.
    for (path, _) in MAY.iter().filter(|(path, _)| !seen.contains(*path)) {
        println!("{path} names no game any more and can leave the list");
    }
}

#[test]
fn a_mark_counts_in_code_and_not_in_a_comment_or_a_test_or_where_it_may_be() {
    let text =
        "// Fallout3\nlet a = 2281;\r\n    /// 2277\n#[cfg(test)]\nmod tests {\n    2277\n}\n";
    assert_eq!(marked(text, &[]), ["let a = 2281;"]);
    assert_eq!(marked(text, &["2277"]), ["let a = 2281;"]);
    assert_eq!(marked(text, &["2281"]), [""; 0]);
}
