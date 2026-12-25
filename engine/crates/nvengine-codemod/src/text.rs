// SPDX-License-Identifier: GPL-3.0-only

//! Texts of a mod author on their way to the player and to the run log.

use std::fmt;

/// The most characters of one text of a mod that anybody gets to see. A name, a reason or a line
/// for the log fits, and a mod cannot fill the log with one.
pub const MOST_SHOWN: usize = 200;

/// A text of a mod, fit to be shown: one line of at most [`MOST_SHOWN`] characters, without
/// anything that a terminal obeys or that a reader does not see.
#[must_use]
pub fn shown(text: &str) -> String {
    let clean = |c: char| match c {
        '\t' | '\n' | '\r' => ' ',
        c if c.is_control() || is_hidden(c) => char::REPLACEMENT_CHARACTER,
        c => c,
    };
    let mut chars = text.chars();
    let mut line: String = chars.by_ref().take(MOST_SHOWN).map(clean).collect();
    if chars.next().is_some() {
        line.push('…');
    }
    line
}

/// Characters that take no room, or turn the direction of what follows them.
fn is_hidden(c: char) -> bool {
    matches!(
        c,
        '\u{ad}'
            | '\u{61c}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{e0000}'..='\u{e007f}'
    )
}

/// Several things in one sentence: `a, b and c`.
pub(crate) fn list<T: fmt::Display>(things: impl IntoIterator<Item = T>) -> String {
    let mut words: Vec<String> = things.into_iter().map(|thing| thing.to_string()).collect();
    match words.pop() {
        Some(last) if words.is_empty() => last,
        Some(last) => format!("{} and {last}", words.join(", ")),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shown_text_is_one_line_without_anything_that_acts() {
        assert_eq!(shown("two\nlines\tand more"), "two lines and more");
        assert_eq!(shown("a\u{1b}[2Jb\u{202e}c\u{200b}\0"), "a�[2Jb�c��");
        assert_eq!(shown("Größe 9 – 漢字"), "Größe 9 – 漢字");
    }

    #[test]
    fn a_long_text_is_cut_with_a_mark_and_never_inside_a_character() {
        let most = "ß".repeat(MOST_SHOWN);
        assert_eq!(shown(&most), most);
        assert_eq!(shown(&format!("{most}ß")), format!("{most}…"));
    }

    #[test]
    fn a_list_reads_like_a_sentence() {
        assert_eq!(list(["a"; 0]), "");
        assert_eq!(list(["a"]), "a");
        assert_eq!(list(["a", "b", "c"]), "a, b and c");
    }
}
