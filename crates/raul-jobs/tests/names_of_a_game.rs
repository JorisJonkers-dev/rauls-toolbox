// SPDX-License-Identifier: GPL-3.0-only
//! One place says what differs between New Vegas and Fallout 3: the table `nvmod_core::games`. A text in the code of the
//! mod manager that names a file, a folder or a number of one game belongs there, or to one game alone. The list below
//! says which files name one and why. A new one fails here, and so does a line of the list that is not needed any more.

use std::path::{Path, PathBuf};

use nvmod_instance::{Game, values};

/// The files that name one game, relative to `crates`, each with the reason.
const NAMED: &[(&str, &str)] = &[
    (
        "loot-api/src/api.rs",
        "what a caller of the sorter gets that names no game, as before Raul knew two",
    ),
    (
        "nvmod-api/src/sort_requirements.rs",
        "what masterlist rules call xNVSE; no rule for Fallout 3 asks for FOSE by a name that was seen",
    ),
    ("nvmod-catalog/src/lib.rs", CATALOGUE),
    ("nvmod-core/src/games.rs", "the table itself"),
    ("nvmod-doctor/src/game.rs", CODES),
    ("nvmod-doctor/src/order.rs", CATALOGUE),
    ("nvmod-doctor/src/plugins.rs", CATALOGUE),
    ("nvmod-doctor/src/ttw_ini.rs", TTW),
    (
        "nvmod-install/src/fomod.rs",
        "a word of the FOMOD format, which every installer may have",
    ),
    (
        "nvmod-plan/src/plan.rs",
        "nv-rs, which plays New Vegas alone",
    ),
    ("nvmod-sort/src/lib.rs", TTW),
    ("nvmod-tools/src/usage.rs", CATALOGUE),
    ("raul-core/src/config.rs", SETTINGS),
    (
        "raul-core/src/nexus/client.rs",
        "an example of a name on Nexus Mods",
    ),
    ("raul-core/src/nexus/collection.rs", COLLECTIONS),
    ("raul-core/src/setup/args.rs", TTW),
    (
        "raul-drivers/src/lod/settings.rs",
        "the main file of either game, as an example in a help text",
    ),
    ("raul-jobs/src/config_file.rs", SETTINGS),
    (
        "raul-jobs/src/game.rs",
        "a help text that names the programs of both games",
    ),
    ("raul-jobs/src/inspect.rs", CATALOGUE),
    ("raul-jobs/src/modlist/nexus.rs", COLLECTIONS),
    ("raul-jobs/src/settings/config.rs", SETTINGS),
    ("raul-jobs/src/setup.rs", TTW),
    ("raul-jobs/src/ttw/install.rs", TTW),
    ("raul-jobs/src/ttw/verify.rs", TTW),
];

const CATALOGUE: &str = "the catalogue of plugins of xNVSE, which is of New Vegas alone";
const CODES: &str =
    "codes of findings, which stay the same for scripts; the texts name the extender";
const COLLECTIONS: &str = "collections of Nexus Mods, which Raul takes for New Vegas alone";
const SETTINGS: &str = "the settings of both games";
const TTW: &str = "Tale of Two Wastelands, which has both games and is played in New Vegas";

/// What names one game: the names and numbers of the table, in lower case.
fn names() -> Vec<String> {
    let mut names = Vec::new();
    for game in Game::ALL {
        let own = values(game);
        let main_file = own.main_file.trim_end_matches(".esm");
        names.extend([main_file, own.nexus, own.gog, own.extender.folder].map(str::to_lowercase));
        names.extend(own.steam.iter().map(u32::to_string));
    }
    names.sort();
    names.dedup();
    names
}

/// Whether the mod manager is in the crate `name`, or the program itself. The old program and the testkits are not looked at.
fn is_looked_at(name: &str) -> bool {
    ["nvmod-", "loot-", "raul-"]
        .iter()
        .any(|start| format!("{name}-").starts_with(start))
        && !name.ends_with("-testkit")
        && name != "raul-cli-legacy"
}

/// The sources below `folder`, without files of tests.
fn sources(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let stem = path.file_stem().unwrap().to_str().unwrap();
        if stem == "tests" || stem.ends_with("_tests") || stem == "testing" {
            continue;
        }
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|end| end == "rs") {
            out.push(path);
        }
    }
}

/// `text` up to its module of tests, which is at the end of a file.
fn shipped(text: &str) -> &str {
    let is_module = |rest: &str| {
        let line = rest.lines().nth(1).unwrap_or_default();
        line.ends_with('{') && line.contains("mod ")
    };
    text.match_indices("\n#[cfg(test)]\n")
        .find(|(at, _)| is_module(&text[at + 1..]))
        .map_or(text, |(at, _)| &text[..at])
}

/// Whether `file` is only built for tests: a file beside it declares it so.
fn is_of_tests(file: &Path, all: &[(PathBuf, String)]) -> bool {
    let stem = file.file_stem().unwrap().to_str().unwrap();
    let declared = format!("#[cfg(test)]\nmod {stem};");
    all.iter()
        .any(|(other, text)| other.parent() == file.parent() && text.contains(&declared))
}

/// The texts between quotes in the code of `source`, without comments.
fn texts(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let (mut found, mut at) = (Vec::new(), 0);
    while at < bytes.len() {
        let rest = &source[at..];
        if rest.starts_with("//") {
            at += rest.find('\n').unwrap_or(rest.len());
        } else if rest.starts_with("'\"'") || rest.starts_with("'\\\"'") {
            at += rest[1..].find('\'').unwrap() + 2;
        } else if let Some((opening, closing)) = raw(rest) {
            let end = rest[opening..].find(&closing).unwrap() + opening;
            found.push(rest[opening..end].to_owned());
            at += end + closing.len();
        } else if bytes[at] == b'"' {
            let start = at + 1;
            at = start;
            while bytes[at] != b'"' {
                at += if bytes[at] == b'\\' { 2 } else { 1 };
            }
            found.push(source[start..at].to_owned());
            at += 1;
        } else {
            at += rest.chars().next().unwrap().len_utf8();
        }
    }
    found
}

/// The length of the start of a raw text at the start of `rest`, and what ends it.
fn raw(rest: &str) -> Option<(usize, String)> {
    let hashes = rest.strip_prefix('r')?;
    let count = hashes.len() - hashes.trim_start_matches('#').len();
    hashes[count..]
        .starts_with('"')
        .then(|| (count + 2, format!("\"{}", "#".repeat(count))))
}

#[test]
fn a_name_of_one_game_is_in_the_table_or_says_why_it_belongs_to_that_game_alone() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    for entry in std::fs::read_dir(crates).unwrap() {
        let folder = entry.unwrap().path();
        if is_looked_at(folder.file_name().unwrap().to_str().unwrap()) {
            sources(&folder.join("src"), &mut files);
        }
    }
    let read: Vec<(PathBuf, String)> = files
        .into_iter()
        .map(|file| {
            let text = std::fs::read_to_string(&file).unwrap();
            (file, text.replace("\r\n", "\n"))
        })
        .collect();
    assert!(read.len() > 200, "{}", read.len());
    let names = names();
    let mut naming = std::collections::BTreeMap::<String, Vec<String>>::new();
    for (file, text) in &read {
        if is_of_tests(file, &read) {
            continue;
        }
        for text in texts(shipped(text)) {
            let small = text.to_lowercase();
            if names.iter().any(|name| small.contains(name)) {
                let file = file.strip_prefix(crates).unwrap();
                let parts: Vec<&str> = file.iter().map(|part| part.to_str().unwrap()).collect();
                naming.entry(parts.join("/")).or_default().push(text);
            }
        }
    }
    let listed: Vec<&str> = NAMED.iter().map(|(file, _)| *file).collect();
    naming.retain(|file, _| !listed.contains(&file.as_str()));
    assert!(
        naming.is_empty(),
        "these texts name one game: read the name from `nvmod_core::games`, or add the file to the list of this test and say \
         why it belongs to one game alone: {naming:#?}"
    );
}

#[test]
fn the_list_of_the_files_that_name_a_game_has_no_line_too_many_and_a_reason_on_each() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let names = names();
    for (file, why) in NAMED {
        assert!(!why.is_empty(), "{file}");
        let path = file
            .split('/')
            .fold(crates.to_owned(), |path, part| path.join(part));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{file}: {error}"));
        let text = text.replace("\r\n", "\n");
        let names_one = texts(shipped(&text)).iter().any(|text| {
            let small = text.to_lowercase();
            names.iter().any(|name| small.contains(name))
        });
        assert!(
            names_one,
            "{file} names no game any more: take it out of the list"
        );
    }
}

#[test]
fn the_reader_of_texts_sees_code_and_no_comment_and_no_module_of_tests() {
    let source = "// \"FalloutNV\"\nconst A: &str = \"one \\\" two\"; // \"no\"\nconst B: &[char] = &['\"', '\\\"'];\n\
                  const C: &str = r#\"a \"raw\" one\"#;\n#[cfg(test)]\nmod tests {\n    const D: &str = \"no\";\n}\n";
    assert_eq!(texts(shipped(source)), ["one \\\" two", "a \"raw\" one"]);
}
