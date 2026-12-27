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
    /// An element inside it, at any depth.
    Child(&'a str),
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
            Self::Child(name) => ("Child", name),
            Self::Other(text) => ("Other", text),
            Self::Me => return f.write_str("Me"),
            Self::Parent => return f.write_str("Parent"),
            Self::Sibling(None) => return f.write_str("Sibling"),
            Self::Screen => return f.write_str("Screen"),
            Self::Io => return f.write_str("Io"),
            Self::Grandparent => return f.write_str("Grandparent"),
            Self::Globals => return f.write_str("Globals"),
        };
        write!(f, "{form}({:?})", Length(name))
    }
}

impl<'a> Source<'a> {
    /// Reads the text of the attribute. The words before the brackets count in upper and lower case alike, because a
    /// file is written by hand `[hypothesis]`.
    #[must_use]
    pub fn of(text: &'a str) -> Self {
        let text = text.trim();
        let Some((form, inside)) = text.strip_suffix(')').and_then(|text| text.split_once('('))
        else {
            return Self::Named(text);
        };
        let (form, inside) = (form.trim_end(), inside.trim());
        let is = |word: &str| form.eq_ignore_ascii_case(word);
        match inside {
            "" if is("me") => Self::Me,
            "" if is("parent") => Self::Parent,
            "" if is("sibling") => Self::Sibling(None),
            "" if is("screen") => Self::Screen,
            "" if is("io") => Self::Io,
            "" if is("grandparent") => Self::Grandparent,
            "" if is("globals") || is("strings") => Self::Globals,
            "" => Self::Other(text),
            name if is("sibling") => Self::Sibling(Some(name)),
            name if is("child") => Self::Child(name),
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
            ("child(deep)", Source::Child("deep")),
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
        // Without brackets it is a name.
        assert_eq!(Source::of("me"), Source::Named("me"));
        assert_eq!(Source::of("part (2"), Source::Named("part (2"));
        assert_eq!(Source::of(")"), Source::Named(")"));
        for other in ["child()", "me(x)", "uncle()", "(x)", "()"] {
            assert_eq!(Source::of(other), Source::Other(other));
        }
    }
}
