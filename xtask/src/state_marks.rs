// SPDX-License-Identifier: GPL-3.0-only

//! The marks on engine state (decision D18, docs/design/engine-extension.md, How the rule is
//! enforced), checked by `cargo xtask lint`.
//!
//! 1. Every Bevy component and resource of the engine says what it is, with the line
//!    `// state: mirror` or `// state: presentation` directly above the type, below its attributes.
//! 2. A type marked `mirror` is written only by its `Mirror`. What is refused is everything that
//!    can change one in another way: `&mut` of the type, also in a query, `Mut` and `ResMut`,
//!    methods such as `resource_mut::<T>` and `remove::<T>()`, and handing one to `insert`,
//!    `spawn` or `insert_resource`. The `MirrorWriter` of a mirror takes the entity along, and by
//!    that it is told from `Commands`. The crate of the type may put its first value there with
//!    `init_resource`, and only it says which mirror `Writes` it.
//!
//! What is read: the files in `engine/crates/<crate>/src/`, without tests: whatever has
//! `#[cfg(test)]`, and the file of a module that has it. A name counts in the crate of the type and
//! in every crate that names that crate. Where that has a type of its own with the same name, it
//! counts in the files that get it from the crate of the type.
//!
//! What it cannot see: an access behind an alias, a macro, a value made on another line, a type that
//! another one requires, or the re-export of a third crate; a type of Bevy that a mirror sets, such
//! as `Transform`; one accepted line that takes the place of another; and whether a mark is true.
//! Those need a review.
//!
//! Exceptions are in `xtask/state-marks.tsv` with a reason each. The rule accepts exactly that
//! list: a new one, more lines than it says, fewer, or one that is no exception any more fails, so
//! the list only shrinks.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Result, bail};

use crate::git;

/// The exceptions.
const LIST: &str = "xtask/state-marks.tsv";
const PAGE: &str = "docs/design/engine-extension.md, How the rule is enforced";
const MIRROR: &str = "// state: mirror";
const PRESENTATION: &str = "// state: presentation";

/// The traits of Bevy whose types are state.
const STATE: [&str; 2] = ["Component", "Resource"];
/// Bevy's types that hand a value out to change it.
const HANDS_OUT: [&str; 3] = ["Mut", "ResMut", "NonSendMut"];
/// How the methods of Bevy begin that take the type in `::<…>` and hand out, add or remove a value
/// of it. All with `mut` in the name do too.
const BY_TYPE: [&str; 12] = [
    "entry",
    "get_resource_or",
    "init_resource",
    "insert",
    "modify",
    "remove",
    "resource_scope",
    "retain",
    "take",
    "try_insert",
    "try_remove",
    "try_resource_scope",
];
/// How the methods of Bevy begin that take a value and add it.
const BY_VALUE: [&str; 4] = ["insert", "spawn", "try_insert", "with_child"];

/// A word or a sign of the code, with its line, counted from 1. A text is the one sign `"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Word<'a> {
    text: &'a str,
    line: usize,
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// How long the text literal is that starts here with its quotation mark and has this many `#`
/// around it. Without any, a backslash escapes.
fn literal(rest: &str, hashes: Option<usize>) -> usize {
    let end = format!("\"{}", "#".repeat(hashes.unwrap_or(0)));
    let mut at = 1;
    while at < rest.len() {
        if rest[at..].starts_with(&end) {
            return at + end.len();
        }
        let c = rest[at..].chars().next().map_or(1, char::len_utf8);
        let escapes = hashes.is_none() && rest[at..].starts_with('\\');
        let next = rest[at + c..].chars().next().map_or(0, char::len_utf8);
        at += if escapes { c + next } else { c };
    }
    rest.len()
}

/// How long the comment is that starts here with `/*`. Such comments can hold each other.
fn block_comment(rest: &str) -> usize {
    let (mut depth, mut at) = (0, 0);
    while at < rest.len() {
        if rest[at..].starts_with("/*") {
            (depth, at) = (depth + 1, at + 2);
        } else if rest[at..].starts_with("*/") {
            (depth, at) = (depth - 1, at + 2);
            if depth == 0 {
                return at;
            }
        } else {
            at += rest[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    rest.len()
}

/// How long a character literal or a lifetime is that starts here with `'`.
fn quote(rest: &str) -> usize {
    let mut chars = rest[1..].char_indices();
    match (chars.next(), chars.next()) {
        (Some((_, '\\')), Some((at, escaped))) => {
            let after = 1 + at + escaped.len_utf8();
            rest[after..]
                .find('\'')
                .map_or(rest.len(), |end| after + end + 1)
        }
        (Some(_), Some((at, '\''))) => at + 2,
        _ => {
            1 + rest[1..]
                .find(|c| !is_word_char(c))
                .unwrap_or(rest.len() - 1)
        }
    }
}

/// The words and signs of a source file, without its comments.
fn words(text: &str) -> Vec<Word<'_>> {
    let mut words = Vec::new();
    let (mut at, mut line) = (0, 1);
    while let Some(first) = text[at..].chars().next() {
        let rest = &text[at..];
        let mut keep = true;
        let length = if first.is_whitespace() {
            keep = false;
            first.len_utf8()
        } else if rest.starts_with("//") {
            keep = false;
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            keep = false;
            block_comment(rest)
        } else if first == '"' {
            literal(rest, None)
        } else if first == '\'' {
            quote(rest)
        } else if is_word_char(first) {
            let word = rest.find(|c| !is_word_char(c)).unwrap_or(rest.len());
            let after = &rest[word..];
            let hashes = after.len() - after.trim_start_matches('#').len();
            let raw = rest[..word].ends_with('r') && word <= 2;
            if raw && after[hashes..].starts_with('"') {
                word + hashes + literal(&after[hashes..], Some(hashes))
            } else {
                word
            }
        } else if ["::", "->", "=>"].iter().any(|sign| rest.starts_with(sign)) {
            2
        } else {
            first.len_utf8()
        };
        if keep {
            let word = &rest[..length];
            let text = if word.ends_with(['"', '#']) && word.len() > 1 {
                "\""
            } else {
                word
            };
            words.push(Word { text, line });
        }
        line += rest[..length].matches('\n').count();
        at += length;
    }
    words
}

/// The place after the bracket that closes the one at `open`.
fn closed(words: &[Word<'_>], open: usize) -> usize {
    let (opens, closes) = match words[open].text {
        "(" => ("(", ")"),
        "[" => ("[", "]"),
        "{" => ("{", "}"),
        _ => ("<", ">"),
    };
    let mut depth = 0;
    for (at, word) in words.iter().enumerate().skip(open) {
        if word.text == opens {
            depth += 1;
        } else if word.text == closes {
            depth -= 1;
            if depth == 0 {
                return at + 1;
            }
        }
    }
    words.len()
}

/// The text of the word at this place, or nothing.
fn text<'a>(words: &[Word<'a>], at: usize) -> &'a str {
    words.get(at).map_or("", |word| word.text)
}

/// The place after the attributes that start here.
fn after_attributes(words: &[Word<'_>], mut at: usize) -> usize {
    while text(words, at) == "#" && text(words, at + 1) == "[" {
        at = closed(words, at + 1);
    }
    at
}

/// The place after `pub` or `pub(…)`.
fn after_pub(words: &[Word<'_>], at: usize) -> usize {
    match (text(words, at), text(words, at + 1)) {
        ("pub", "(") => closed(words, at + 1),
        ("pub", _) => at + 1,
        _ => at,
    }
}

/// The place after the item that starts here: behind its `;`, or behind its body. A field ends with
/// the type that it is in.
fn after_item(words: &[Word<'_>], mut at: usize) -> usize {
    while at < words.len() {
        match words[at].text {
            ";" => return at + 1,
            "{" => return closed(words, at),
            "}" | ")" => return at,
            "(" | "[" => at = closed(words, at),
            _ => at += 1,
        }
    }
    at
}

/// Whether the words here say `cfg(test)`, or `cfg(all(test, …))`. What has `any` can be in a release.
fn is_test_only(words: &[Word<'_>], at: usize) -> bool {
    let forms: [&[&str]; 2] = [
        &["cfg", "(", "test", ")"],
        &["cfg", "(", "all", "(", "test"],
    ];
    let here = |form: &&[&str]| (0..form.len()).all(|next| text(words, at + next) == form[next]);
    forms.iter().any(here)
}

/// Takes the items out that are there for tests only, and gives the names of modules among them
/// whose code is in a file of its own.
fn without_tests<'a>(words: &[Word<'a>]) -> (Vec<Word<'a>>, Vec<&'a str>) {
    let (mut kept, mut modules, mut at) = (Vec::new(), Vec::new(), 0);
    while at < words.len() {
        let item = after_attributes(words, at);
        if (at..item).any(|at| is_test_only(words, at)) {
            let item = after_pub(words, item);
            if text(words, item) == "mod" && text(words, item + 2) == ";" {
                modules.push(text(words, item + 1));
            }
            at = after_item(words, item);
        } else {
            let next = item.max(at + 1);
            kept.extend_from_slice(&words[at..next]);
            at = next;
        }
    }
    (kept, modules)
}

/// One file of the engine that is not a test.
struct Source<'a> {
    path: &'a str,
    /// The name of its crate, as code writes it.
    krate: String,
    lines: Vec<&'a str>,
    words: Vec<Word<'a>>,
}

/// The crate of a file that is read, and the path below its `src/`.
fn source_path(path: &str) -> Option<(&str, &str)> {
    let (krate, below) = path.strip_prefix("engine/crates/")?.split_once('/')?;
    let below = below.strip_prefix("src/")?;
    let rust = Path::new(below).extension().is_some_and(|ext| ext == "rs");
    rust.then_some((krate, below))
}

fn sources(files: &[(String, String)]) -> Vec<Source<'_>> {
    let (mut sources, mut tests) = (Vec::new(), Vec::new());
    for (path, text) in files {
        let Some((krate, _)) = source_path(path) else {
            continue;
        };
        let (words, modules) = without_tests(&words(text));
        // A module `a` of `x.rs` is in `x/a.rs` or below `x/a/`.
        let folder = path.trim_end_matches(".rs");
        let folder = match folder.rsplit_once('/') {
            Some((folder, "lib" | "main" | "mod")) => folder,
            _ => folder,
        };
        for module in modules {
            tests.push(format!("{folder}/{module}.rs"));
            tests.push(format!("{folder}/{module}/"));
        }
        sources.push(Source {
            path,
            krate: krate.replace('-', "_"),
            lines: text.lines().collect(),
            words,
        });
    }
    sources.retain(|source| !tests.iter().any(|test| source.path.starts_with(test)));
    sources
}

/// What is wrong with a type in a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    /// It has no mark.
    Unmarked,
    /// It is marked `mirror`, and the file writes it.
    Writes,
}

/// The file, the type, and what is wrong.
type Key = (String, String, Kind);

/// A type that a crate declares, and the line of its `struct` or `enum`.
struct Declared<'a> {
    name: &'a str,
    line: usize,
    /// Whether its derives make it a component or a resource.
    derives_state: bool,
}

/// Whether the attributes in these words derive a component or a resource.
fn derives_state(attributes: &[Word<'_>]) -> bool {
    (0..attributes.len()).any(|at| {
        text(attributes, at) == "derive" && {
            let list = &attributes[at + 1..closed(attributes, at + 1)];
            list.iter().any(|word| STATE.contains(&word.text))
        }
    })
}

fn declared<'a>(words: &[Word<'a>]) -> Vec<Declared<'a>> {
    let (mut types, mut at) = (Vec::new(), 0);
    while at < words.len() {
        let after = after_attributes(words, at);
        let item = after_pub(words, after);
        if matches!(text(words, item), "struct" | "enum" | "union") {
            types.push(Declared {
                name: text(words, item + 1),
                line: words[item].line,
                derives_state: derives_state(&words[at..after]),
            });
        }
        at = item.max(at + 1);
    }
    types
}

/// The types that these words make a component or a resource by hand, with `impl … for`.
fn implements_state<'a>(words: &[Word<'a>]) -> Vec<Word<'a>> {
    let headers = words.windows(2).enumerate();
    let headers =
        headers.filter(|(_, pair)| STATE.contains(&pair[0].text) && pair[1].text == "for");
    headers.map(|(at, _)| last_of_path(words, at + 2)).collect()
}

/// The last word of the path that starts here.
fn last_of_path<'a>(words: &[Word<'a>], mut at: usize) -> Word<'a> {
    while text(words, at + 1) == "::" && text(words, at + 2) != "<" {
        at += 2;
    }
    words[at.min(words.len() - 1)]
}

/// Whether this word starts at a place where the type is handed out to change it: behind `&mut`, or
/// in `Mut<…>` or `ResMut<…>`.
fn is_handed_out(words: &[Word<'_>], at: usize) -> bool {
    let mut start = at;
    while start >= 2 && text(words, start - 1) == "::" {
        start -= 2;
    }
    let before = |back: usize| start.checked_sub(back).map_or("", |at| words[at].text);
    if before(1) == "mut" {
        // `&mut Frame::new()` is a new value.
        let borrowed = before(2) == "&" || (before(2).starts_with('\'') && before(3) == "&");
        return borrowed && !matches!(text(words, at + 1), "::" | "(");
    }
    let bracket = if before(1) == "," && before(2).starts_with('\'') {
        3
    } else {
        1
    };
    before(bracket) == "<" && HANDS_OUT.contains(&before(bracket + 1))
}

/// How many arguments the call has whose bracket opens here.
fn arguments(words: &[Word<'_>], open: usize) -> usize {
    let end = closed(words, open) - 1;
    let (mut count, mut at, mut inside) = (0, open + 1, false);
    while at < end {
        match words[at].text {
            "," => inside = false,
            _ if !inside => {
                inside = true;
                count += 1;
            }
            _ => {}
        }
        at = match words[at].text {
            "(" | "[" | "{" => closed(words, at),
            // The commas in `f::<A, B>()`.
            "<" if text(words, at.wrapping_sub(1)) == "::" => closed(words, at),
            _ => at + 1,
        };
    }
    count
}

/// The places of the words that name one of `names` where a value of it is written. `own` says
/// which of them the crate declares itself.
fn writes(words: &[Word<'_>], names: &BTreeSet<&str>, own: &BTreeSet<&str>) -> Vec<usize> {
    let begins = |word: &str, with: &[&str]| with.iter().any(|begin| word.starts_with(begin));
    let mut found = BTreeSet::new();
    let places = |from: usize, to: usize| (from..to).filter(|at| names.contains(words[*at].text));
    for at in 0..words.len() {
        let word = words[at].text;
        if names.contains(word) && is_handed_out(words, at) {
            found.insert(at);
        }
        let by_type = begins(word, &BY_TYPE) || word.contains("mut");
        // `removed` only tells what is gone.
        let by_type = by_type && !word.starts_with("removed");
        if by_type && text(words, at + 1) == "::" && text(words, at + 2) == "<" {
            let end = closed(words, at + 2);
            // The hand of a mirror takes the entity: `remove::<Shown>(entity)`.
            let mirror = matches!(word, "remove" | "take")
                && text(words, end) == "("
                && arguments(words, end) > 0;
            let first = |at: &usize| word == "init_resource" && own.contains(words[*at].text);
            if !mirror {
                found.extend(places(at + 3, end).filter(|at| !first(at)));
            }
        }
        // `fn spawn(…)` of a mirror is no call.
        let call = text(words, at + 1) == "(" && (at == 0 || words[at - 1].text != "fn");
        if call && begins(word, &BY_VALUE) {
            // `insert(entity, Shown)` is the hand of a mirror, or a map.
            if word != "insert" || arguments(words, at + 1) == 1 {
                found.extend(places(at + 2, closed(words, at + 1)));
            }
        }
        if word == "Writes" && text(words, at + 1) == "<" {
            let end = closed(words, at + 1);
            if text(words, end) == "for" {
                found.extend(places(at + 2, end).filter(|at| !own.contains(words[*at].text)));
            }
        }
    }
    found.into_iter().collect()
}

/// Whether a path in the code, or a `use`, gets a type of this name from this crate.
fn gets_from(words: &[Word<'_>], krate: &str, name: &str) -> bool {
    let of_crate = (0..words.len()).filter(|at| words[*at].text == krate);
    of_crate.into_iter().any(|mut at| {
        while text(words, at + 1) == "::" {
            at += 2;
            let group = text(words, at) == "{";
            let end = if group { closed(words, at) } else { at + 1 };
            let mut part = words.iter().take(end).skip(at);
            if part.any(|word| word.text == name) {
                return true;
            }
        }
        false
    })
}

/// Everything that is wrong, with the lines.
fn findings(files: &[(String, String)]) -> BTreeMap<Key, BTreeSet<usize>> {
    let sources = sources(files);
    let mut found: BTreeMap<Key, BTreeSet<usize>> = BTreeMap::new();
    let mut note = |source: &Source<'_>, name: &str, kind, line| {
        let key = (source.path.to_owned(), name.to_owned(), kind);
        found.entry(key).or_default().insert(line);
    };
    let mut types: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut by_hand: BTreeSet<(&str, &str)> = BTreeSet::new();
    for source in &sources {
        let own = declared(&source.words);
        let names = own.iter().map(|declared| declared.name);
        types.entry(&source.krate).or_default().extend(names);
        let by_hand_here = implements_state(&source.words);
        by_hand.extend(
            by_hand_here
                .iter()
                .map(|name| (source.krate.as_str(), name.text)),
        );
    }
    // The crate and the name of every type that is marked `mirror`.
    let mut mirrored: BTreeSet<(&str, &str)> = BTreeSet::new();
    for source in &sources {
        for declared in declared(&source.words) {
            let id = (source.krate.as_str(), declared.name);
            if !declared.derives_state && !by_hand.contains(&id) {
                continue;
            }
            let above = declared
                .line
                .checked_sub(2)
                .and_then(|at| source.lines.get(at));
            match above.map_or("", |line| line.trim()) {
                MIRROR => {
                    mirrored.insert(id);
                }
                PRESENTATION => {}
                _ => note(source, declared.name, Kind::Unmarked, declared.line),
            }
        }
    }
    for source in &sources {
        let own_types = &types[source.krate.as_str()];
        let own = mirrored.iter().filter(|(krate, _)| *krate == source.krate);
        let own: BTreeSet<&str> = own.map(|(_, name)| *name).collect();
        let knows = |krate: &str| {
            let of_crate = sources.iter().filter(|other| other.krate == source.krate);
            of_crate
                .flat_map(|other| &other.words)
                .any(|word| word.text == krate)
        };
        let others = mirrored.iter().filter(|(krate, name)| {
            // A crate can have a type of its own with that name. Then the file says which it means.
            let means = if own_types.contains(name) {
                gets_from(&source.words, krate, name)
            } else {
                knows(krate)
            };
            *krate != source.krate && means
        });
        let names = own
            .iter()
            .copied()
            .chain(others.map(|(_, name)| *name))
            .collect();
        for at in writes(&source.words, &names, &own) {
            let word = source.words[at];
            note(source, word.text, Kind::Writes, word.line);
        }
    }
    found
}

/// Reads the list: the file, the type, `unmarked` or the number of lines that write it, and the
/// reason, with a tab between them.
fn read_list(text: Option<&str>, out: &mut Vec<String>) -> BTreeMap<Key, usize> {
    let mut listed = BTreeMap::new();
    let Some(text) = text else {
        out.push(format!("{LIST}: missing"));
        return listed;
    };
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let cells: Vec<&str> = line.split('\t').map(str::trim).collect();
        let row = match cells[..] {
            [path, name, "unmarked", reason] if !reason.is_empty() => {
                Some((path, name, Kind::Unmarked, 1))
            }
            [path, name, lines, reason] if !reason.is_empty() => {
                let lines = lines.parse().ok().filter(|lines| *lines > 0);
                lines.map(|lines| (path, name, Kind::Writes, lines))
            }
            _ => None,
        };
        let at = index + 1;
        let Some((path, name, kind, lines)) = row else {
            out.push(format!(
                "{LIST}:{at}: expected `<file> TAB <type> TAB <unmarked, or the number of lines \
                 that write it> TAB <reason>`"
            ));
            continue;
        };
        let key = (path.to_owned(), name.to_owned(), kind);
        if listed.insert(key, lines).is_some() {
            out.push(format!("{LIST}:{at}: `{name}` of `{path}` is listed twice"));
        }
    }
    listed
}

/// Checks the sources of the engine against the rule and the list of exceptions.
#[must_use]
pub fn check(files: &[(String, String)], list: Option<&str>) -> Vec<String> {
    let mut out = Vec::new();
    let listed = read_list(list, &mut out);
    let found = findings(files);
    for (key, lines) in &found {
        let (path, name, kind) = key;
        let accepted = listed.get(key).copied().unwrap_or(0);
        match lines.len().cmp(&accepted) {
            Ordering::Equal => {}
            Ordering::Less => out.push(format!(
                "{LIST}: `{path}` writes `{name}` on {} line(s) now, and the list says \
                 {accepted}; lower it",
                lines.len()
            )),
            Ordering::Greater => {
                let at: Vec<String> = lines.iter().map(ToString::to_string).collect();
                let at = at.join(", ");
                out.push(match kind {
                    Kind::Unmarked => format!(
                        "{path}:{at}: `{name}` is a component or a resource and does not say what it is. \
                         Write `{MIRROR}` or `{PRESENTATION}` directly above the type ({PAGE})"
                    ),
                    Kind::Writes => format!(
                        "{path}:{at}: `{name}` is marked `mirror`, and only its `Mirror` writes it. Send \
                         a command, or show what you need in a component of your own ({PAGE})"
                    ),
                });
            }
        }
    }
    for (path, name, kind) in listed.keys().filter(|key| !found.contains_key(*key)) {
        let now = match kind {
            Kind::Unmarked => "has a mark now, or is not there any more",
            Kind::Writes => "is not written there any more",
        };
        out.push(format!(
            "{LIST}: `{name}` of `{path}` {now}; remove the line"
        ));
    }
    out
}

/// The step of `cargo xtask lint`: prints every problem of the tracked sources, and fails when there is one.
///
/// # Errors
/// When there is a problem, or git cannot say which files are tracked.
pub fn run() -> Result<()> {
    let root = git::root()?;
    let problems = check_tracked(&root, &git::tracked_paths(&root)?);
    for problem in &problems {
        eprintln!("refused: {problem}");
    }
    if problems.is_empty() {
        return Ok(());
    }
    bail!(
        "{} problem(s) with the marks on engine state",
        problems.len()
    );
}

/// Reads the tracked sources and the list, and checks them.
#[must_use]
pub fn check_tracked(root: &Path, tracked: &[String]) -> Vec<String> {
    let read = |path: &String| {
        let text = std::fs::read_to_string(root.join(path)).ok()?;
        Some((path.clone(), text))
    };
    let sources = tracked.iter().filter(|path| source_path(path).is_some());
    let files: Vec<(String, String)> = sources.filter_map(read).collect();
    let list = std::fs::read_to_string(root.join(LIST)).ok();
    check(&files, list.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOWN: &str = "\
#[derive(Component, Debug)]
// state: mirror
pub struct Shown(u8);
";

    fn file(path: &str, text: &str) -> (String, String) {
        (format!("engine/crates/{path}"), text.to_owned())
    }

    /// The problems of these files with an empty list.
    fn of(files: &[(String, String)]) -> Vec<String> {
        check(files, Some(""))
    }

    /// The lines on which `text` writes the type `Shown`, which its own crate marks `mirror`.
    fn written(text: &str) -> Vec<usize> {
        let files = [file("a/src/lib.rs", SHOWN), file("a/src/b.rs", text)];
        let found = findings(&files);
        assert!(found.keys().all(|(path, name, kind)| {
            path.ends_with("b.rs") && name == "Shown" && *kind == Kind::Writes
        }));
        found.into_values().flatten().collect()
    }

    #[test]
    fn a_component_without_a_mark_is_refused() {
        let text = "use bevy::x;\n\n#[derive(Component, Debug)]\npub struct Shown(u8);\n";
        let problems = of(&[file("a/src/lib.rs", text)]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].starts_with("engine/crates/a/src/lib.rs:4: `Shown`"));
        assert!(problems[0].contains(PAGE));
        assert_eq!(of(&[file("a/src/lib.rs", SHOWN)]), Vec::<String>::new());
    }

    #[test]
    fn every_way_to_declare_state_needs_a_mark() {
        for unmarked in [
            "#[derive(Resource)]\nstruct A;",
            "#[derive(\n    Debug,\n    bevy::ecs::resource::Resource,\n)]\n#[x]\npub(crate) enum A {}",
            "#[derive(Debug)]\n#[derive(Component)]\nstruct A<T: X>(T);",
            "struct A;\nimpl Component for A {}",
            "impl<T: X> ecs::component::Component for A<T> where T: Y {}\nstruct A<T>(T);",
            "impl Resource for super::A {}\npub struct A;",
            // The mark is not directly above the type, or it is no mark.
            "// state: mirror\n#[derive(Component)]\nstruct A;",
            "#[derive(Component)]\n// state: mirror\n\nstruct A;",
            "#[derive(Component)]\n// state: mirrored\nstruct A;",
            "#[derive(Component)]\n/// state: mirror\nstruct A;",
        ] {
            let found = findings(&[file("a/src/lib.rs", unmarked)]);
            let kinds: Vec<_> = found.keys().map(|key| (key.1.as_str(), key.2)).collect();
            assert_eq!(kinds, [("A", Kind::Unmarked)], "{unmarked}");
        }
        for fine in [
            "#[derive(Debug)]\nstruct A;",
            "#[derive(Component)]\n// state: presentation\npub struct A;",
            "struct A<T: Component>(T);\nimpl<C: Component> X for A<C> {}",
            "// #[derive(Component)]\nstruct A;",
            "const A: &str = \"#[derive(Component)] struct B;\";",
        ] {
            assert_eq!(of(&[file("a/src/lib.rs", fine)]), Vec::<String>::new());
        }
    }

    #[test]
    fn a_type_and_the_code_that_makes_it_a_component_can_be_in_two_files() {
        let hand = file("a/src/b.rs", "impl Component for crate::Shown {}");
        let bare = file("a/src/lib.rs", "pub struct Shown;");
        assert_eq!(of(&[bare, hand]).len(), 1);
    }

    #[test]
    fn a_mutable_query_of_a_mirrored_type_is_refused() {
        let text = "fn f(mut all: Query<(Entity, &mut Shown), With<X>>) {}\n";
        let files = [file("a/src/lib.rs", SHOWN), file("a/src/b.rs", text)];
        let problems = of(&files);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].starts_with("engine/crates/a/src/b.rs:1: `Shown`"));
        assert!(problems[0].contains(PAGE));
    }

    #[test]
    fn every_other_way_to_write_a_mirrored_type_is_seen() {
        for text in [
            "Query<\n    &mut Shown,\n>",
            "Query<&'static mut crate::Shown>",
            "fn f(x: Mut<'_, Shown>) {}",
            "fn f(x: Option<ResMut<Shown>>) {}",
            "fn f(x: ResMut<'_, a::Shown<u8>>) {}",
            "fn f(world: &mut World) -> &mut Shown {}",
            "*world.resource_mut::<Shown>() = x;",
            "world.get_mut::<a::Shown>(entity)",
            "entity.remove::<(Other, Shown)>();",
            "commands\n    .entity(entity)\n    .remove::<Shown>();",
            "commands.remove_resource::<Shown>();",
            "commands.entity(entity).insert(Shown(1));",
            "commands.entity(entity).insert((Other { a, b }, Shown(1)),);",
            "commands.spawn((Other, Shown::new(a, b)));",
            "app.insert_resource(Shown::default())",
            "commands.entity(entity).insert_if(Shown(1), || true);",
            "world.entity_mut(entity).entry::<Shown>().or_default();",
            "entity.remove_if::<Shown>(|| true).retain::<Other>();",
            "world.query::<Other>(); world.query_filtered::<&mut Shown, With<X>>();",
        ] {
            assert_eq!(written(text).len(), 1, "{text}");
        }
        assert_eq!(written("\n\n&mut Shown; &mut Shown;\n&mut Shown;"), [3, 4]);
    }

    #[test]
    fn reading_a_mirrored_type_and_the_hand_of_a_mirror_pass() {
        for text in [
            "fn f(all: Query<(&Shown, &mut Other), Changed<Shown>>) {}",
            "fn f(x: Res<Shown>, mut y: ResMut<Other<Shown>>) {}",
            "world.resource::<Shown>(); world.get::<Shown>(entity);",
            "let mut shown = &mut Shown::default();",
            "out.insert(entity, Shown(1)); out.remove::<Shown>(entity);",
            "impl Writes<Shown> for ShownMirror {}",
            "fn spawn(id: Id, shown: &Shown) {}",
            "// commands.insert(Shown(1))\n/* &mut Shown /* */ &mut Shown */",
            "f(\"&mut Shown\", r#\"\" &mut Shown\"#, b\"\\\" &mut Shown\", '\"', '\\'', 'x');",
            "struct NotShown; fn f(x: &mut NotShown, y: &mut ShownToo) {}",
            "app.init_resource::<Shown>();",
            "world.removed::<Shown>(); fn f(x: RemovedComponents<Shown>) {}",
        ] {
            assert_eq!(written(text), [0; 0], "{text}");
        }
        // What follows a text is still read.
        for before in [
            "r\"\\\"",
            "'\"'",
            "'\\''",
            "'\\\\'",
            "'\\u{1F}'",
            "\"\\\"\"",
            "'a, 'é'",
        ] {
            let text = format!("f({before});\nx: &'a mut Shown");
            assert_eq!(written(&text), [2], "{text}");
        }
    }

    #[test]
    fn a_name_counts_in_the_crates_that_know_the_crate_of_the_type() {
        let text = "fn f(x: ResMut<Shown>) { app.init_resource::<Shown>(); }";
        let others = |more: &str| {
            let known = file("b/src/x.rs", &format!("{more}\n"));
            let writes = file("b/src/lib.rs", text);
            of(&[file("the-crate/src/lib.rs", SHOWN), known, writes]).len()
        };
        assert_eq!(others("use the_crate::Other;"), 1);
        // Another type with the same name.
        assert_eq!(others("use c::Shown;"), 0);
        assert_eq!(others("use the_crate::Other; struct Shown;"), 0);
        for (code, times) in [
            (
                "use the_crate::{Other, Shown}; fn f(x: ResMut<Shown>) {}",
                1,
            ),
            ("fn f(x: &mut the_crate::deep::Shown) {}", 1),
            ("fn f(x: &mut Shown, y: the_crate::Other) {}", 0),
        ] {
            let own = file("b/src/own.rs", "struct Shown;");
            let files = [
                file("the-crate/src/lib.rs", SHOWN),
                own,
                file("b/src/lib.rs", code),
            ];
            assert_eq!(of(&files).len(), times, "{code}");
        }
        // The first value of a resource comes from its own crate, and so does its mirror.
        let foreign = |code: &str| {
            let text = format!("use the_crate::Shown; {code}");
            let files = [
                file("the-crate/src/lib.rs", SHOWN),
                file("b/src/lib.rs", &text),
            ];
            of(&files).len()
        };
        assert_eq!(foreign("fn f() { app.init_resource::<Shown>(); }"), 1);
        assert_eq!(foreign("impl Writes<Shown> for MyMirror {}"), 1);
        assert_eq!(foreign("fn f<M: Writes<Shown>>(x: &Shown) {}"), 0);
    }

    #[test]
    fn tests_are_not_read_and_what_stands_after_them_is() {
        let bad = "#[derive(Component)]\nstruct Bad;\n";
        for (path, before) in [
            ("a/src/lib.rs", "#[cfg(test)]\nmod testing;\n"),
            (
                "a/src/lib.rs",
                "#[cfg(test)]\nmod tests {\n    struct A { b: u8 }\n}\n",
            ),
            ("a/src/lib.rs", "#[cfg(test)]\nuse x::{a, b};\n"),
            (
                "a/src/lib.rs",
                "struct A {\n    #[cfg(test)]\n    a: u8,\n    b: u8,\n}\n",
            ),
            (
                "a/src/lib.rs",
                "#[derive(Component)]\n#[cfg(test)]\nstruct A;\n",
            ),
            (
                "a/src/lib.rs",
                "#[cfg(all(test, unix))]\nmod a {\n    fn f() {}\n}\n",
            ),
            (
                "a/src/lib.rs",
                "#[cfg(test)]\n#[x]\npub(crate) fn f(a: [u8; 2]) { g() }\n",
            ),
        ] {
            assert_eq!(of(&[file(path, &format!("{before}{bad}"))]).len(), 1);
            assert_eq!(of(&[file(path, before)]).len(), 0);
        }
        assert_eq!(
            of(&[file("a/src/lib.rs", &format!("#[cfg(test)]\n{bad}"))]).len(),
            0
        );
        // This can be in a release.
        let either = format!("#[cfg(any(test, feature = \"a\"))]\n{bad}");
        assert_eq!(of(&[file("a/src/lib.rs", &either)]).len(), 1);
        let count = |parent: &str, module: &str| {
            let parent = file(parent, "#[cfg(test)]\nmod testing;\nmod other;\n");
            of(&[parent, file(module, bad)]).len()
        };
        assert_eq!(count("a/src/lib.rs", "a/src/testing.rs"), 0);
        assert_eq!(count("a/src/lib.rs", "a/src/testing/deep/x.rs"), 0);
        assert_eq!(count("a/src/b/mod.rs", "a/src/b/testing.rs"), 0);
        assert_eq!(count("a/src/b.rs", "a/src/b/testing.rs"), 0);
        assert_eq!(count("a/src/b.rs", "a/src/testing.rs"), 1);
        assert_eq!(count("a/src/lib.rs", "a/src/other.rs"), 1);
        assert_eq!(count("a/src/lib.rs", "b/src/testing.rs"), 1);
        assert_eq!(count("a/src/lib.rs", "a/tests/other.rs"), 0);
        assert_eq!(
            of(&[("crates/a/src/lib.rs".to_owned(), bad.to_owned())]).len(),
            0
        );
    }

    #[test]
    fn a_listed_exception_passes_and_a_stale_one_is_refused() {
        let text =
            "#[derive(Resource)]\nstruct Game;\nfn f(a: &mut Shown) {}\nfn g(a: &mut Shown) {}";
        let files = [file("a/src/lib.rs", SHOWN), file("a/src/b.rs", text)];
        let path = "engine/crates/a/src/b.rs";
        let list = |unmarked: &str, lines: u8| {
            format!(
                "# a comment\n{path}\t{unmarked}\tunmarked\tthe simulation itself\n\
                 {path}\tShown\t{lines}\tit is written by hand\n"
            )
        };
        assert_eq!(check(&files, Some(&list("Game", 2))), Vec::<String>::new());

        // One more line than the list accepts names all of them.
        let more = check(&files, Some(&list("Game", 1)));
        assert!(more.len() == 1 && more[0].starts_with(&format!("{path}:3, 4: `Shown`")));
        let fewer = check(&files, Some(&list("Game", 3)));
        assert!(
            fewer.len() == 1 && fewer[0].contains("on 2 line(s) now"),
            "{fewer:?}"
        );
        // The type has another name now: the old entry is stale and the new one is missing.
        let renamed = check(&files, Some(&list("OldGame", 2)));
        assert_eq!(renamed.len(), 2, "{renamed:?}");
        assert!(renamed[1].contains("`OldGame`") && renamed[1].contains("remove the line"));
        let gone = check(&files[..1], Some(&list("Game", 2)));
        assert_eq!(gone.len(), 2);
        assert!(
            gone.iter()
                .all(|problem| problem.ends_with("remove the line"))
        );
    }

    #[test]
    fn a_row_of_the_list_has_a_reason_and_stands_there_once() {
        for bad in [
            "a.rs\tA\tunmarked",
            "a.rs\tA\tunmarked\t ",
            "a.rs\tA\t0\ta reason",
            "a.rs\tA\tmirror\ta reason",
            "a.rs A unmarked a reason",
        ] {
            let problems = check(&[], Some(bad));
            assert!(
                problems.len() == 1 && problems[0].contains(":1: expected"),
                "{bad}"
            );
        }
        let row = "a.rs\tA\tunmarked\ta reason\n";
        let twice = check(&[], Some(&row.repeat(2)));
        assert!(twice[0].contains("listed twice"), "{twice:?}");
        assert_eq!(check(&[], None), [format!("{LIST}: missing")]);
    }

    #[test]
    fn the_engine_keeps_to_the_rule_today() {
        let root = crate::git::root().expect("the repository root");
        let tracked = crate::git::tracked_paths(&root).expect("tracked files");
        assert_eq!(check_tracked(&root, &tracked), Vec::<String>::new());
    }
}
