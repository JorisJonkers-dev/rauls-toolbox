// SPDX-License-Identifier: GPL-3.0-only

//! The two readers of a plugin list side by side: `pluginlist::parse_plugin_list` (bytes in,
//! names out, from the mod manager) and `parse_plugins_txt` (text in, a checked `LoadOrder` out).
//!
//! Where an input is well formed the two give the same names in the same order, and a property
//! test says so. Where it is not, they differ on purpose: each has callers that depend on what
//! it does, so the differences are written down here as examples and neither reader was changed
//! to match the other.

use nvdata_loadorder::pluginlist::parse_plugin_list;
use nvdata_loadorder::{InvalidName, PluginsStyle, Problem, parse_plugins_txt};
use proptest::prelude::*;
use std::fmt::Write as _;

/// The names the checked reader found, in order, starred or not.
fn checked(bytes: &[u8], style: PluginsStyle) -> (Vec<String>, Vec<Problem>) {
    let parsed = parse_plugins_txt(&nvdata_text::decode(bytes), style);
    let names = parsed
        .order
        .entries()
        .iter()
        .map(|entry| entry.name.as_str().to_owned())
        .collect();
    (names, parsed.problems)
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

proptest! {
    /// Well-formed lists: distinct names, an optional `*` before each, comments, blank lines,
    /// padding, either line ending, an optional byte order mark, and a code page name.
    #[test]
    fn well_formed_lists_give_the_same_names_in_the_same_order(
        lines in proptest::collection::vec(
            (
                "[A-Za-z0-9 _.()-]{1,12}",
                prop_oneof![Just(""), Just("*"), Just("* ")],
                prop_oneof![Just(""), Just(" "), Just("\t")],
                prop_oneof![Just(""), Just("# a comment\n"), Just("\n"), Just("   \n")],
            ),
            0..12,
        ),
        crlf in any::<bool>(),
        bom in any::<bool>(),
        code_page in any::<bool>(),
        final_newline in any::<bool>(),
    ) {
        let end = if crlf { "\r\n" } else { "\n" };
        let mut text = String::new();
        let mut expected = Vec::new();
        for (index, (stem, star, pad, extra)) in lines.iter().enumerate() {
            // The index makes every name unique whatever its case, and an extension makes it a name.
            let name = format!("{}{index}.esp", stem.trim());
            let _ = write!(text, "{pad}{star}{name}{pad}{end}");
            text.push_str(&extra.replace('\n', end));
            expected.push(name);
        }
        if code_page {
            text.push_str("Caf\u{e9}.esp");
            expected.push("Caf\u{e9}.esp".to_owned());
            text.push_str(end);
        }
        if !final_newline {
            let trimmed = text.trim_end_matches(['\r', '\n']).len();
            text.truncate(trimmed);
        }
        let mut bytes = if bom { b"\xEF\xBB\xBF".to_vec() } else { Vec::new() };
        if code_page {
            // Windows-1252, the one byte for the accented letter: not valid UTF-8.
            bytes.extend(text.chars().map(|c| if c == '\u{e9}' { 0xE9 } else { c as u8 }));
        } else {
            bytes.extend_from_slice(text.as_bytes());
        }
        let (from_text, problems) = checked(&bytes, PluginsStyle::Starred);
        prop_assert_eq!(problems, Vec::new());
        prop_assert_eq!(&parse_plugin_list(&bytes), &from_text);
        prop_assert_eq!(&from_text, &expected);
    }

    /// Whatever the bytes, the unchecked reader never gives an empty or padded name, and the
    /// checked reader's names are among its names.
    #[test]
    fn any_bytes_the_checked_names_are_a_subsequence_of_the_unchecked_ones(
        bytes in proptest::collection::vec(any::<u8>(), 0..200),
    ) {
        let unchecked = parse_plugin_list(&bytes);
        for name in &unchecked {
            prop_assert!(!name.is_empty() && name == name.trim());
        }
        let (checked_names, _) = checked(&bytes, PluginsStyle::Starred);
        let mut rest = unchecked.iter();
        for name in &checked_names {
            prop_assert!(rest.any(|other| other == name), "{name:?} is not in {unchecked:?}");
        }
    }
}

#[test]
fn a_repeat_in_another_case_is_kept_by_the_list_and_reported_by_the_checked_reader() {
    let bytes = b"A.esm\r\na.ESM\r\n";
    assert_eq!(parse_plugin_list(bytes), ["A.esm", "a.ESM"]);
    let (found, problems) = checked(bytes, PluginsStyle::Starred);
    assert_eq!(found, ["A.esm"]);
    assert_eq!(
        problems,
        [Problem::Duplicate {
            name: "a.ESM".to_owned(),
            line: 2
        }]
    );
}

#[test]
fn a_path_is_kept_by_the_list_and_reported_by_the_checked_reader() {
    let bytes = b"sub/B.esp\n";
    assert_eq!(parse_plugin_list(bytes), ["sub/B.esp"]);
    let (found, problems) = checked(bytes, PluginsStyle::Starred);
    assert_eq!(found, Vec::<String>::new());
    assert_eq!(
        problems,
        [Problem::InvalidLine {
            line: 1,
            reason: InvalidName::PathSeparator
        }]
    );
}

#[test]
fn a_second_star_is_part_of_the_name_for_the_list_and_a_problem_for_the_checked_reader() {
    let bytes = b"**A.esm\n";
    assert_eq!(parse_plugin_list(bytes), ["*A.esm"]);
    let (found, problems) = checked(bytes, PluginsStyle::Starred);
    assert_eq!(found, Vec::<String>::new());
    assert_eq!(
        problems,
        [Problem::InvalidLine {
            line: 1,
            reason: InvalidName::ReservedFirstCharacter
        }]
    );
}

#[test]
fn a_star_alone_is_skipped_by_the_list_and_reported_by_the_checked_reader() {
    let bytes = b"*\nA.esm\n";
    assert_eq!(parse_plugin_list(bytes), ["A.esm"]);
    let (found, problems) = checked(bytes, PluginsStyle::Starred);
    assert_eq!(found, ["A.esm"]);
    assert_eq!(
        problems,
        [Problem::InvalidLine {
            line: 1,
            reason: InvalidName::Empty
        }]
    );
}

#[test]
fn a_comment_mark_after_the_star_is_a_name_for_the_list() {
    let bytes = b"*#odd.esp\n";
    assert_eq!(parse_plugin_list(bytes), ["#odd.esp"]);
    let (found, problems) = checked(bytes, PluginsStyle::Starred);
    assert_eq!(found, Vec::<String>::new());
    assert_eq!(problems.len(), 1);
}

#[test]
fn a_control_character_inside_a_name_is_kept_by_the_list() {
    let bytes = b"A\x07B.esp\n";
    assert_eq!(parse_plugin_list(bytes), names(&["A\u{7}B.esp"]));
    let (found, problems) = checked(bytes, PluginsStyle::Starred);
    assert_eq!(found, Vec::<String>::new());
    assert_eq!(
        problems,
        [Problem::InvalidLine {
            line: 1,
            reason: InvalidName::ControlCharacter
        }]
    );
}

#[test]
fn only_the_checked_reader_in_the_plain_style_refuses_a_star() {
    let bytes = b"*A.esm\n";
    assert_eq!(parse_plugin_list(bytes), ["A.esm"]);
    let (found, problems) = checked(bytes, PluginsStyle::Plain);
    assert_eq!(found, Vec::<String>::new());
    assert_eq!(problems.len(), 1);
}

#[test]
fn a_second_byte_order_mark_stays_in_the_first_name_for_the_list() {
    // `decode` drops one mark; the checked reader drops one more from the text it is given.
    let bytes = b"\xEF\xBB\xBF\xEF\xBB\xBFA.esm\n";
    assert_eq!(parse_plugin_list(bytes), ["\u{feff}A.esm"]);
    let (found, problems) = checked(bytes, PluginsStyle::Starred);
    assert_eq!(problems, Vec::new());
    assert_eq!(found, ["A.esm"]);
}

#[test]
fn only_the_list_loses_which_plugins_are_active() {
    let bytes = b"*On.esp\nOff.esp\n";
    assert_eq!(parse_plugin_list(bytes), ["On.esp", "Off.esp"]);
    let parsed = parse_plugins_txt(&nvdata_text::decode(bytes), PluginsStyle::Starred);
    let active: Vec<bool> = parsed.order.entries().iter().map(|e| e.active).collect();
    assert_eq!(active, [true, false]);
}
