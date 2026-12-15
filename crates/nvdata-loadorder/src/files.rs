// SPDX-License-Identifier: GPL-3.0-only

//! The text files that store a load order.

use crate::list::{LoadOrder, PluginName, Problem};

/// How `plugins.txt` marks active plugins. The README says what is known about each form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginsStyle {
    /// Every listed plugin is active; inactive plugins are not listed.
    Plain,
    /// A `*` before the name marks an active plugin; a name without it is inactive.
    Starred,
}

/// What a file's text held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    /// The plugins, in the order of their first listing.
    pub order: LoadOrder,
    /// What was wrong. A problem never stops the reading.
    pub problems: Vec<Problem>,
}

/// The lines of a plugin list that carry a name: trimmed, with their place in the text counted from 1, leaving out
/// blank lines and comments (`#`). The one rule of both readers of `plugins.txt` for which line counts.
pub(crate) fn content_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines()
        .map(str::trim)
        .enumerate()
        .map(|(index, line)| (index + 1, line))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
}

fn parse(text: &str, active_of: impl Fn(&str) -> (bool, &str)) -> Parsed {
    let mut order = LoadOrder::new();
    let mut problems = Vec::new();
    // A byte order mark is not part of the first name.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (line_number, line) in content_lines(text) {
        let (active, rest) = active_of(line);
        match PluginName::new(rest) {
            Ok(name) => {
                let spelling = name.as_str().to_owned();
                if !order.push(name, active) {
                    problems.push(Problem::Duplicate {
                        name: spelling,
                        line: line_number,
                    });
                }
            }
            Err(reason) => problems.push(Problem::InvalidLine {
                line: line_number,
                reason,
            }),
        }
    }
    Parsed { order, problems }
}

/// Reads the text of `plugins.txt`.
///
/// With [`PluginsStyle::Plain`] every plugin read is active. With [`PluginsStyle::Starred`] a
/// plugin is active when its line starts with `*`.
#[must_use]
pub fn parse_plugins_txt(text: &str, style: PluginsStyle) -> Parsed {
    match style {
        PluginsStyle::Plain => parse(text, |line| (true, line)),
        PluginsStyle::Starred => parse(text, |line| match line.strip_prefix('*') {
            Some(rest) => (true, rest),
            None => (false, line),
        }),
    }
}

/// Reads the text of `loadorder.txt`. The file says nothing about which plugins are active,
/// so every plugin read is inactive; combine it with `plugins.txt` through
/// [`LoadOrder::from_files`].
#[must_use]
pub fn parse_loadorder_txt(text: &str) -> Parsed {
    parse(text, |line| (false, line))
}

/// The text of `plugins.txt` for a load order. Each line ends with a line feed.
///
/// With [`PluginsStyle::Plain`] only the active plugins are written, so the inactive ones are
/// lost to a reader of this file alone.
#[must_use]
pub fn write_plugins_txt(order: &LoadOrder, style: PluginsStyle) -> String {
    let mut text = String::new();
    for entry in order.entries() {
        match (style, entry.active) {
            (PluginsStyle::Plain, false) => continue,
            (PluginsStyle::Starred, true) => text.push('*'),
            _ => {}
        }
        text.push_str(entry.name.as_str());
        text.push('\n');
    }
    text
}

/// The text of `loadorder.txt` for a load order: every plugin, one per line.
#[must_use]
pub fn write_loadorder_txt(order: &LoadOrder) -> String {
    let mut text = String::new();
    for entry in order.entries() {
        text.push_str(entry.name.as_str());
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::InvalidName;

    fn names(order: &LoadOrder) -> Vec<(&str, bool)> {
        order
            .entries()
            .iter()
            .map(|entry| (entry.name.as_str(), entry.active))
            .collect()
    }

    #[test]
    fn comments_blank_lines_and_line_endings_are_ignored() {
        let text = "\u{feff}# written by a tool\r\n\r\nA.esm\r\n  B.esp  \n\n#C.esp\nD.esp";
        let parsed = parse_plugins_txt(text, PluginsStyle::Plain);
        assert_eq!(parsed.problems, Vec::new());
        assert_eq!(
            names(&parsed.order),
            [("A.esm", true), ("B.esp", true), ("D.esp", true)]
        );
    }

    #[test]
    fn a_star_marks_an_active_plugin_in_the_starred_style() {
        let parsed = parse_plugins_txt("*A.esm\nB.esp\n* C.esp\n", PluginsStyle::Starred);
        assert_eq!(parsed.problems, Vec::new());
        assert_eq!(
            names(&parsed.order),
            [("A.esm", true), ("B.esp", false), ("C.esp", true)]
        );
    }

    #[test]
    fn a_starred_line_in_the_plain_style_is_reported_not_guessed() {
        let parsed = parse_plugins_txt("*A.esm\n", PluginsStyle::Plain);
        assert_eq!(
            parsed.problems,
            vec![Problem::InvalidLine {
                line: 1,
                reason: InvalidName::ReservedFirstCharacter
            }]
        );
        assert_eq!(parsed.order.entries(), []);
    }

    #[test]
    fn a_repeat_is_reported_with_its_line_and_the_first_listing_counts() {
        let parsed = parse_plugins_txt("*A.esm\nB.esp\na.ESM\n", PluginsStyle::Starred);
        assert_eq!(
            parsed.problems,
            vec![Problem::Duplicate {
                name: "a.ESM".to_owned(),
                line: 3
            }]
        );
        assert_eq!(names(&parsed.order), [("A.esm", true), ("B.esp", false)]);
    }

    #[test]
    fn a_path_is_not_a_plugin_name() {
        let parsed = parse_loadorder_txt("A.esm\nsub/B.esp\n");
        assert_eq!(
            parsed.problems,
            vec![Problem::InvalidLine {
                line: 2,
                reason: InvalidName::PathSeparator
            }]
        );
    }

    #[test]
    fn the_plain_style_writes_only_active_plugins() {
        let parsed = parse_plugins_txt("*A.esm\nB.esp\n*C.esp\n", PluginsStyle::Starred);
        assert_eq!(
            write_plugins_txt(&parsed.order, PluginsStyle::Plain),
            "A.esm\nC.esp\n"
        );
        assert_eq!(
            write_plugins_txt(&parsed.order, PluginsStyle::Starred),
            "*A.esm\nB.esp\n*C.esp\n"
        );
        assert_eq!(write_loadorder_txt(&parsed.order), "A.esm\nB.esp\nC.esp\n");
    }
}
