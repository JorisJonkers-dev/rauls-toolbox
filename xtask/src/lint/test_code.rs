// SPDX-License-Identifier: GPL-3.0-only

//! Which files, and which lines of a file, are test code.
//!
//! A rule about shipped code does not read test code. Test code is:
//!
//! - a file in a `tests/` folder;
//! - a file named `tests.rs` or `*_tests.rs`;
//! - a file that only a test build reads: the file of a `mod name;` under `#[cfg(test)]`, and
//!   everything in the folder of that module;
//! - in any other file, an item under `#[cfg(test)]` (or `#[cfg(all(test, ...))]`): a module, a
//!   function, an import. The code after it is read again.
//!
//! The items are found in the text and not by a parser. Comments, strings and character literals
//! are taken out first, so a bracket or an attribute inside one does not count. A test attribute
//! that a macro writes is not seen, nor is one on a statement, a field or a variant: that code is
//! read as shipped code, so the mistake is a refusal and never a silent pass.

use std::collections::BTreeSet;
use std::path::Path;

/// The words an item starts with. An attribute on anything else (a field, a statement) is left.
const ITEM_WORDS: [&str; 14] = [
    "mod", "fn", "use", "impl", "struct", "enum", "union", "trait", "const", "static", "type",
    "unsafe", "async", "extern",
];

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The characters of a Rust text with every comment, string and character literal emptied. Line
/// ends stay, so a character keeps its place and its line.
fn code_only(text: &str) -> Vec<char> {
    let source: Vec<char> = text.chars().collect();
    let mut code = source.clone();
    let at = |index: usize| source.get(index).copied().unwrap_or('\0');
    let mut index = 0;
    while index < source.len() {
        let start = index;
        let starts_word = index == 0 || !is_word(source[index - 1]);
        match source[index] {
            '/' if at(index + 1) == '/' => {
                while index < source.len() && source[index] != '\n' {
                    index += 1;
                }
            }
            '/' if at(index + 1) == '*' => {
                let mut depth = 0;
                while index < source.len() {
                    if at(index) == '/' && at(index + 1) == '*' {
                        depth += 1;
                        index += 2;
                    } else if at(index) == '*' && at(index + 1) == '/' {
                        depth -= 1;
                        index += 2;
                        if depth == 0 {
                            break;
                        }
                    } else {
                        index += 1;
                    }
                }
            }
            '"' => index = after_string(&source, index),
            'r' | 'b' | 'c' if starts_word => {
                let Some(end) = after_prefixed_string(&source, index) else {
                    index += 1;
                    continue;
                };
                index = end;
            }
            '\'' => {
                if at(index + 1) == '\\' {
                    index += 3;
                    while index < source.len() && source[index] != '\'' {
                        index += 1;
                    }
                    index += 1;
                } else if at(index + 2) == '\'' {
                    index += 3;
                } else {
                    // A lifetime.
                    index += 1;
                    continue;
                }
            }
            _ => {
                index += 1;
                continue;
            }
        }
        let end = index.min(source.len());
        for c in &mut code[start..end] {
            if *c != '\n' {
                *c = ' ';
            }
        }
    }
    code
}

/// The place after the string literal that starts at `start` with a quotation mark.
fn after_string(source: &[char], start: usize) -> usize {
    let mut index = start + 1;
    while index < source.len() && source[index] != '"' {
        index += if source[index] == '\\' { 2 } else { 1 };
    }
    index + 1
}

/// The place after a string literal with a prefix (`r"`, `r#"`, `b"`, `br#"`, `c"`), or `None` when
/// the letters at `start` begin something else.
fn after_prefixed_string(source: &[char], start: usize) -> Option<usize> {
    let mut index = start;
    while index < start + 2 && matches!(source.get(index), Some('r' | 'b' | 'c')) {
        index += 1;
    }
    let raw = source[start..index].contains(&'r');
    let hashes = source[index..].iter().take_while(|c| **c == '#').count();
    let quote = index + hashes;
    if source.get(quote) != Some(&'"') || (hashes > 0 && !raw) {
        return None;
    }
    if !raw {
        return Some(after_string(source, quote));
    }
    let mut end = quote + 1;
    while end < source.len() {
        let closed = source[end] == '"'
            && source[end + 1..].iter().take_while(|c| **c == '#').count() >= hashes;
        end += 1;
        if closed {
            return Some(end + hashes);
        }
    }
    Some(source.len())
}

/// The place after the bracket that closes the one at `open`.
fn after_bracket(code: &[char], open: usize) -> usize {
    let mut depth = 0_usize;
    for (offset, c) in code[open..].iter().enumerate() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return open + offset + 1;
                }
            }
            _ => {}
        }
    }
    code.len()
}

fn skip_space(code: &[char], mut index: usize) -> usize {
    while code.get(index).is_some_and(|c| c.is_whitespace()) {
        index += 1;
    }
    index
}

/// The word at `index`; empty when there is none.
fn word_at(code: &[char], index: usize) -> String {
    code[index.min(code.len())..]
        .iter()
        .take_while(|c| is_word(**c))
        .collect()
}

/// Whether the condition of a `cfg` holds only in a test build: `test`, or an `all` that names it.
fn needs_test(condition: &str) -> bool {
    if condition == "test" {
        return true;
    }
    let Some(list) = condition
        .strip_prefix("all(")
        .and_then(|rest| rest.strip_suffix(')'))
    else {
        return false;
    };
    let mut depth = 0_usize;
    list.split(|c| {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        c == ',' && depth == 0
    })
    .any(needs_test)
}

/// Whether the attribute between its brackets is a `cfg` for test builds only.
fn is_test_cfg(attribute: &[char]) -> bool {
    let text: String = attribute.iter().filter(|c| !c.is_whitespace()).collect();
    text.strip_prefix("cfg(")
        .and_then(|rest| rest.strip_suffix(')'))
        .is_some_and(needs_test)
}

/// An item of a test build.
struct TestItem {
    /// The first and the last character, the attributes included.
    from: usize,
    to: usize,
    /// For `mod name;`: the name and the value of a `#[path]` attribute.
    file: Option<(String, Option<String>)>,
}

/// The value of `#[path = "..."]`, read from the text itself because `code` has no strings.
fn path_value(source: &[char], open: usize, close: usize) -> Option<String> {
    let text: String = source[open..close].iter().collect();
    let value = text.trim().strip_prefix("path")?.trim_start();
    let value = value.strip_prefix('=')?.trim();
    Some(value.strip_prefix('"')?.strip_suffix('"')?.to_owned())
}

/// Where the item that starts at `index` ends, with what [`TestItem::file`] holds for a module in
/// a file of its own. `None` when no item starts there.
fn item_end(code: &[char], index: usize) -> Option<(usize, Option<String>)> {
    let mut index = index;
    let mut word = word_at(code, index);
    if word == "pub" {
        index = skip_space(code, index + 3);
        if code.get(index) == Some(&'(') {
            index = skip_space(code, after_bracket(code, index));
        }
        word = word_at(code, index);
    }
    if !ITEM_WORDS.contains(&word.as_str()) && word != "macro_rules" {
        return None;
    }
    let after_word = skip_space(code, index + word.len());
    let next = word_at(code, after_word);
    let is_function = ["fn", "unsafe", "async", "extern"].contains(&next.as_str());
    // Braces in one of these are a part of it, and the semicolon ends it.
    let to_semicolon = matches!(word.as_str(), "use" | "static" | "type")
        || (word == "const" && !is_function)
        || (word == "extern" && next == "crate");
    let mut at = index;
    while at < code.len() {
        match code[at] {
            ';' => {
                let file = (word == "mod").then_some(next);
                return Some((at + 1, file));
            }
            '{' if !to_semicolon => return Some((after_bracket(code, at), None)),
            '(' | '[' | '{' => at = after_bracket(code, at),
            _ => at += 1,
        }
    }
    Some((code.len(), None))
}

/// The items of `text` that only a test build has. An item inside another one is not listed.
fn test_items(text: &str) -> Vec<TestItem> {
    let source: Vec<char> = text.chars().collect();
    let code = code_only(text);
    let mut items = Vec::new();
    let mut index = 0;
    while index < code.len() {
        if code[index] != '#' {
            index += 1;
            continue;
        }
        if code.get(index + 1) == Some(&'!') && code.get(index + 2) == Some(&'[') {
            let end = after_bracket(&code, index + 2);
            if is_test_cfg(&code[index + 3..end.max(index + 4) - 1]) {
                items.push(TestItem {
                    from: 0,
                    to: code.len(),
                    file: None,
                });
                return items;
            }
            index = end;
            continue;
        }
        let from = index;
        let (mut only_in_tests, mut path) = (false, None);
        while code.get(index) == Some(&'#') && code.get(index + 1) == Some(&'[') {
            let end = after_bracket(&code, index + 1);
            let inside = (index + 2)..end.max(index + 3) - 1;
            only_in_tests |= is_test_cfg(&code[inside.clone()]);
            path = path.or_else(|| path_value(&source, inside.start, inside.end));
            index = skip_space(&code, end);
        }
        if index == from {
            index += 1;
        } else if only_in_tests && let Some((to, name)) = item_end(&code, index) {
            items.push(TestItem {
                from,
                to,
                file: name.map(|name| (name, path)),
            });
            index = to;
        }
    }
    items
}

/// The lines of a text, each with whether it is in a test item.
fn marked_lines(text: &str) -> Vec<(&str, bool)> {
    let items = test_items(text);
    let mut at = 0;
    text.split_inclusive('\n')
        .map(|line| {
            let start = at;
            at += line.chars().count();
            // An item starts and ends on lines of its own: the sources are formatted.
            let is_test = items.iter().any(|item| item.from < at && item.to > start);
            (line, is_test)
        })
        .collect()
}

/// The text with every line of a test item emptied. A line keeps its number.
#[must_use]
pub fn shipped_text(text: &str) -> String {
    marked_lines(text)
        .into_iter()
        .map(|(line, is_test)| match (is_test, line.ends_with('\n')) {
            (false, _) => line,
            (true, true) => "\n",
            (true, false) => "",
        })
        .collect()
}

/// How many lines of a text are not in a test item.
#[must_use]
pub fn shipped_line_count(text: &str) -> usize {
    marked_lines(text)
        .iter()
        .filter(|(_, is_test)| !is_test)
        .count()
}

/// Whether the path alone says that a file is test code.
#[must_use]
pub fn is_test_path(path: &str) -> bool {
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", path));
    name == "tests.rs"
        || name.ends_with("_tests.rs")
        || folders.split('/').any(|folder| folder == "tests")
}

/// The files that a source file reads in a test build only, as `(file, folder)` for each module:
/// the module is `file`, or a file in `folder`.
fn test_module_files(path: &str, text: &str) -> Vec<(String, String)> {
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    let stem = name.trim_end_matches(".rs");
    let own = if matches!(stem, "lib" | "main" | "mod") {
        folder.to_owned()
    } else {
        format!("{folder}/{stem}")
    };
    test_items(text)
        .into_iter()
        .filter_map(|item| item.file)
        .map(|(module, file)| match file {
            Some(file) => (
                format!("{folder}/{file}"),
                format!("{folder}/{}/", file.trim_end_matches(".rs")),
            ),
            None => (format!("{own}/{module}.rs"), format!("{own}/{module}/")),
        })
        .collect()
}

/// The tracked paths without the Rust files that are test code. `read` gives the text of a file.
pub fn without_test_files(
    tracked: &[String],
    read: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    let is_rust = |path: &str| Path::new(path).extension().is_some_and(|e| e == "rs");
    let (mut files, mut folders) = (BTreeSet::new(), Vec::new());
    for path in tracked.iter().filter(|path| is_rust(path)) {
        let Some(text) = read(path).filter(|text| text.contains("test")) else {
            continue;
        };
        for (file, folder) in test_module_files(path, &text) {
            files.insert(file);
            folders.push(folder);
        }
    }
    tracked
        .iter()
        .filter(|path| {
            !is_rust(path)
                || !(is_test_path(path)
                    || files.contains(path.as_str())
                    || folders.iter().any(|folder| path.starts_with(folder)))
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers of the lines that are left, counted from 1.
    fn kept(text: &str) -> Vec<usize> {
        shipped_text(text)
            .lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty())
            .map(|(index, _)| index + 1)
            .collect()
    }

    #[test]
    fn a_test_module_is_left_out_and_the_code_after_it_is_read() {
        let text = "fn a() {}\n#[cfg(test)]\nmod tests {\n\n    fn b() {}\n}\nfn c() {}\n";
        assert_eq!(kept(text), [1, 7]);
        assert_eq!(text.lines().count(), shipped_text(text).lines().count());
        assert_eq!(shipped_line_count(text), 2);
    }

    #[test]
    fn the_declaration_of_a_test_file_ends_at_its_semicolon() {
        let text = "mod a;\n#[cfg(test)]\nmod scratch;\npub mod b;\nuse std::fs;\n";
        assert_eq!(kept(text), [1, 4, 5]);
    }

    #[test]
    fn other_attributes_and_a_condition_with_more_parts_count_too() {
        for attributes in [
            "#[cfg(test)]\n#[allow(dead_code)]",
            "#[allow(dead_code)]\n#[cfg(test)]",
            "#[cfg(all(test, unix))]\n",
            "#[cfg(all(\n    unix, test))]",
        ] {
            let text =
                format!("{attributes}\npub(crate) mod t {{\n    fn b() {{}}\n}}\nfn c() {{}}\n");
            assert_eq!(kept(&text), [text.lines().count()], "{text}");
        }
        for condition in [
            "not(test)",
            "any(test, unix)",
            "feature = \"test\"",
            "testing",
        ] {
            let text = format!("#[cfg({condition})]\nmod t {{\n    fn b() {{}}\n}}\n");
            assert_eq!(kept(&text), [1, 2, 3, 4], "{text}");
        }
    }

    #[test]
    fn brackets_and_attributes_in_text_and_comments_do_not_count() {
        let text = "#[cfg(test)]\nmod t {\n    const A: &str = \"}\";\n    const B: &str = r#\"\n}\n\"#;\n    // }\n    /* } /* } */ } */\n    const C: char = '}';\n    const D: char = '\\'';\n    fn e<'a>(x: &'a str) {}\n}\nfn c() {}\n";
        assert_eq!(kept(text), [13]);
        let quoted = "const A: &str = \"\n#[cfg(test)]\nmod t {\n\";\n// #[cfg(test)]\nfn c() {}\n";
        assert_eq!(kept(quoted), [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn a_backslash_escapes_in_bytes_and_c_text_and_not_in_raw_text() {
        for literal in [r#"b"\"}""#, r#"c"\"}""#, r#"r"\""#, r#"br"}\""#] {
            let text =
                format!("#[cfg(test)]\nmod t {{\n    const A: &T = {literal};\n}}\nfn c() {{}}\n");
            assert_eq!(kept(&text), [5], "{literal}");
        }
    }

    #[test]
    fn a_raw_string_with_hashes_is_one_string_and_not_code_around_it() {
        // The whole of `r#"..."#` is a string literal: the `r`, the hashes and the
        // quotes are all blanked out, and a brace inside it counts for nothing.
        let text = "#[cfg(test)]\nmod t {\n    const A: &str = r#\"}\"#;\n}\nfn c() {}\n";
        assert_eq!(kept(text), [5]);
        let code: String = code_only("let x = r#\"foo\"#;").into_iter().collect();
        assert_eq!(code, "let x =         ;");
    }

    #[test]
    fn a_function_and_an_import_for_tests_are_test_code() {
        let text = "#[cfg(test)]\nuse std::{fs, io};\nfn a() {}\n#[cfg(test)]\npub const fn b(x: [u8; 3]) -> u8 {\n    x[0]\n}\n#[cfg(test)]\nconst C: S = S { x: 1 };\nfn d() {}\n";
        assert_eq!(kept(text), [3, 10]);
    }

    #[test]
    fn a_test_attribute_on_a_field_or_a_statement_is_read() {
        let text = "struct A {\n    #[cfg(test)]\n    seen: u32,\n    b: u32,\n}\n";
        assert_eq!(kept(text), [1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_file_for_test_builds_only_is_all_test_code() {
        assert_eq!(
            kept("//! x\n#![cfg(test)]\nfn a() {}\n"),
            Vec::<usize>::new()
        );
        assert_eq!(kept("#![allow(dead_code)]\nfn a() {}\n"), [1, 2]);
    }

    #[test]
    fn broken_text_does_not_stop_the_reading() {
        for text in [
            "#[cfg(test)]",
            "#[cfg(test)]\nmod t {",
            "#[cfg(test)]\nuse std::fs",
            "#[cfg(test)]\nmod t",
            "#[",
            "#![",
            "'",
            "'\\ab",
            "'\\",
            "r#\"",
            "/*",
            "#[]",
        ] {
            let _ = shipped_text(text);
        }
    }

    #[test]
    fn test_files_go_by_folder_by_name_and_by_the_module_that_reads_them() {
        let files = [
            (
                "crates/a/src/lib.rs",
                "#[cfg(test)]\nmod scratch;\nmod shipped;\n",
            ),
            ("crates/a/src/scratch.rs", ""),
            ("crates/a/src/scratch/more.rs", ""),
            (
                "crates/a/src/shipped.rs",
                "#[cfg(test)]\n#[path = \"odd.rs\"]\nmod x;\n#[cfg(test)]\nmod golden;\n",
            ),
            ("crates/a/src/odd.rs", ""),
            ("crates/a/src/shipped/golden.rs", ""),
            ("crates/a/src/shipped/kept.rs", ""),
            ("crates/a/src/x_tests.rs", ""),
            ("crates/a/src/tests.rs", ""),
            ("crates/a/src/latests.rs", ""),
            ("crates/a/tests/it.rs", ""),
            ("crates/a/tests/data.toml", ""),
        ];
        let tracked: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
        let read = |path: &str| {
            let found = files.iter().find(|(name, _)| *name == path)?;
            Some(found.1.to_owned())
        };
        assert_eq!(
            without_test_files(&tracked, read),
            [
                "crates/a/src/lib.rs",
                "crates/a/src/shipped.rs",
                "crates/a/src/shipped/kept.rs",
                "crates/a/src/latests.rs",
                "crates/a/tests/data.toml",
            ]
        );
    }
}
