// SPDX-License-Identifier: GPL-3.0-only

//! The forms of the attribute `src` of an operator.

use std::fmt;

use crate::problem::Length;

/// Which element an operator reads from `[documented]` (C20).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Source<'a> {
    /// The element with this name.
    Named(&'a str),
    /// The element that the trait is in.
    Me,
    /// The element around it.
    Parent,
    /// An element beside it; without a name the one written directly before it.
    Sibling(Option<&'a str>),
    /// An element inside it, at any depth; without a name the first one directly inside it (C66).
    Child(Option<&'a str>),
    /// The screen.
    Screen,
    /// The values that scripts set.
    Io,
    /// The element around the one around it: the files of both games have it `[observed]` (C45).
    Grandparent,
    /// The values that all menus share, `[observed]` in both games too (C45).
    Globals,
    /// Something with brackets that the tutorial does not have.
    Other(&'a str),
}

impl fmt::Debug for Source<'_> {
    /// Without the name, so that no text of a game gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (form, name) = match self {
            Self::Named(name) => ("Named", name),
            Self::Sibling(Some(name)) => ("Sibling", name),
            Self::Child(Some(name)) => ("Child", name),
            Self::Other(text) => ("Other", text),
            Self::Me => return f.write_str("Me"),
            Self::Parent => return f.write_str("Parent"),
            Self::Sibling(None) => return f.write_str("Sibling"),
            Self::Child(None) => return f.write_str("Child"),
            Self::Screen => return f.write_str("Screen"),
            Self::Io => return f.write_str("Io"),
            Self::Grandparent => return f.write_str("Grandparent"),
            Self::Globals => return f.write_str("Globals"),
        };
        write!(f, "{form}({:?})", Length(name))
    }
}

/// The words that mean the same without their brackets (C66). A tile of the games is called `strings`, so that word needs them.
const WITHOUT_BRACKETS: [&str; 8] = [
    "me",
    "parent",
    "sibling",
    "child",
    "screen",
    "io",
    "grandparent",
    "globals",
];

impl<'a> Source<'a> {
    /// Reads the text of the attribute. The words before the brackets count in upper and lower case alike, because a
    /// file is written by hand `[hypothesis]`. Empty brackets can be left out (C66).
    #[must_use]
    pub fn of(text: &'a str) -> Self {
        let text = text.trim();
        let brackets = text.strip_suffix(')').and_then(|text| text.split_once('('));
        let (form, inside) = match brackets {
            Some((form, inside)) => (form.trim_end(), inside.trim()),
            None if WITHOUT_BRACKETS
                .iter()
                .any(|word| text.eq_ignore_ascii_case(word)) =>
            {
                (text, "")
            }
            None => return Self::Named(text),
        };
        let is = |word: &str| form.eq_ignore_ascii_case(word);
        match inside {
            "" if is("me") => Self::Me,
            "" if is("parent") => Self::Parent,
            "" if is("sibling") => Self::Sibling(None),
            "" if is("screen") => Self::Screen,
            "" if is("io") => Self::Io,
            "" if is("grandparent") => Self::Grandparent,
            "" if is("globals") || is("strings") => Self::Globals,
            "" if is("child") => Self::Child(None),
            "" => Self::Other(text),
            name if is("sibling") => Self::Sibling(Some(name)),
            name if is("child") => Self::Child(Some(name)),
            _ => Self::Other(text),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Source;

    #[test]
    fn every_form_of_the_tutorial_and_of_the_games_is_known() {
        for (text, is) in [
            ("a part", Source::Named("a part")),
            ("me()", Source::Me),
            ("parent()", Source::Parent),
            ("sibling()", Source::Sibling(None)),
            ("sibling(next)", Source::Sibling(Some("next"))),
            ("child(deep)", Source::Child(Some("deep"))),
            ("child()", Source::Child(None)),
            ("screen()", Source::Screen),
            ("io()", Source::Io),
            ("grandparent()", Source::Grandparent),
            ("globals()", Source::Globals),
            ("strings()", Source::Globals),
        ] {
            assert_eq!(Source::of(text), is, "{text}");
        }
    }

    #[test]
    fn a_log_gets_the_form_and_not_the_name() {
        for (text, is) in [
            ("secret", "Named(6 bytes)"),
            ("sibling(secret)", "Sibling(6 bytes)"),
            ("sibling()", "Sibling"),
            ("child(secret)", "Child(6 bytes)"),
            ("child()", "Child"),
            ("secret(x)", "Other(9 bytes)"),
            ("me()", "Me"),
        ] {
            assert_eq!(format!("{:?}", Source::of(text)), is);
        }
    }

    #[test]
    fn what_a_hand_writes_otherwise_is_read_as_what_it_means() {
        assert_eq!(Source::of(" Me( ) "), Source::Me);
        assert_eq!(Source::of("SIBLING( next )"), Source::Sibling(Some("next")));
        assert_eq!(Source::of("part (2"), Source::Named("part (2"));
        assert_eq!(Source::of(")"), Source::Named(")"));
        for other in ["me(x)", "uncle()", "(x)", "()"] {
            assert_eq!(Source::of(other), Source::Other(other));
        }
    }

    #[test]
    fn empty_brackets_can_be_left_out() {
        for word in super::WITHOUT_BRACKETS {
            let with = format!("{word}()");
            assert_eq!(Source::of(word), Source::of(&with), "{word}");
            assert!(!matches!(
                Source::of(word),
                Source::Named(_) | Source::Other(_)
            ));
        }
        assert_eq!(Source::of(" Parent "), Source::Parent);
        // A tile of the games has this name.
        assert_eq!(Source::of("strings"), Source::Named("strings"));
        assert_eq!(Source::of("parents"), Source::Named("parents"));
    }
}
