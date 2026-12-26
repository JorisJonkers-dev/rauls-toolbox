// SPDX-License-Identifier: GPL-3.0-only

//! The forms of the attribute `src` of an operator.

/// Which element an operator reads from `[documented]` (C20).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    /// Something with brackets that the tutorial does not have.
    Other(&'a str),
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
    fn every_form_of_the_tutorial_is_known() {
        for (text, is) in [
            ("a part", Source::Named("a part")),
            ("me()", Source::Me),
            ("parent()", Source::Parent),
            ("sibling()", Source::Sibling(None)),
            ("sibling(next)", Source::Sibling(Some("next"))),
            ("child(deep)", Source::Child("deep")),
            ("screen()", Source::Screen),
            ("io()", Source::Io),
        ] {
            assert_eq!(Source::of(text), is, "{text}");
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
