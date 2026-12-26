// SPDX-License-Identifier: GPL-3.0-only

//! The words of the format, as the public tutorial has them.

macro_rules! words {
    ($(#[$outer:meta])* $kind:ident { $($(#[$inner:meta])* $variant:ident = $word:literal,)* }) => {
        $(#[$outer])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $kind {
            $($(#[$inner])* $variant,)*
        }

        impl $kind {
            /// All of them, in the order of the spec.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// The one with this name. Upper and lower case are told apart `[documented]` (C1).
            #[must_use]
            pub fn of(name: &str) -> Option<Self> {
                match name {
                    $($word => Some(Self::$variant),)*
                    _ => None,
                }
            }

            /// Its name in a file.
            #[must_use]
            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $word,)*
                }
            }
        }
    };
}

words! {
    /// An element that puts a thing into the menu `[documented]` (C4).
    Object {
        /// The element at the top of a menu file.
        Menu = "menu",
        /// A region of the screen that is not seen itself.
        Rect = "rect",
        /// A rectangle filled with a texture.
        Image = "image",
        /// A text.
        Text = "text",
        /// A model that moves.
        Nif = "nif",
        /// Like a region; how it differs from one is not published.
        HotRect = "hotrect",
        /// Content that is kept for use elsewhere and not shown where it stands.
        Template = "template",
    }
}

words! {
    /// An element that works a trait out `[documented]` (C21).
    Operator {
        /// Takes the value.
        Copy = "copy",
        /// Adds.
        Add = "add",
        /// Takes away.
        Sub = "sub",
        /// Multiplies.
        Mul = "mul",
        /// Divides.
        Div = "div",
        /// What is left over after dividing.
        Mod = "mod",
        /// A random number from 0 to the value.
        Rand = "rand",
        /// The smaller one.
        Min = "min",
        /// The larger one.
        Max = "max",
        /// Less than.
        Lt = "lt",
        /// Less than or equal.
        Lte = "lte",
        /// Greater than.
        Gt = "gt",
        /// Greater than or equal.
        Gte = "gte",
        /// Equal.
        Eq = "eq",
        /// Not equal.
        Neq = "neq",
        /// Both hold.
        And = "and",
        /// One of them holds.
        Or = "or",
        /// It does not hold.
        Not = "not",
        /// The step before counts only when this holds.
        OnlyIf = "onlyif",
        /// The step before counts only when this does not hold.
        OnlyIfNot = "onlyifnot",
    }
}

/// The traits that the tutorial names `[documented]` (C9 to C15, C17, C18), sorted. `user` with a number and the names
/// that begin with an underscore are not on the list.
pub const TRAITS: &[&str] = &[
    "alpha",
    "blue",
    "class",
    "clicked",
    "clicksound",
    "clips",
    "clipwindow",
    "cropx",
    "cropy",
    "depth",
    "fileheight",
    "filename",
    "filewidth",
    "font",
    "green",
    "height",
    "id",
    "justify",
    "locus",
    "menufade",
    "mouseover",
    "red",
    "stackingtype",
    "string",
    "systemcolor",
    "target",
    "texatlas",
    "tile",
    "visible",
    "width",
    "wraplines",
    "wrapwidth",
    "x",
    "y",
    "zoom",
];

/// The entities that the tutorial names (C2, C15), sorted.
pub const WORDS: &[&str] = &["center", "false", "left", "right", "true"];

#[cfg(test)]
mod tests {
    use super::{Object, Operator, TRAITS, WORDS};

    #[test]
    fn every_word_is_found_by_its_own_name_and_by_no_other() {
        for object in Object::ALL {
            assert_eq!(Object::of(object.name()), Some(*object));
            assert_eq!(Operator::of(object.name()), None);
        }
        for operator in Operator::ALL {
            assert_eq!(Operator::of(operator.name()), Some(*operator));
        }
        assert_eq!(Object::ALL.len(), 7);
        assert_eq!(Operator::ALL.len(), 20);
        assert_eq!(Object::of("Rect"), None);
        assert_eq!(Operator::of("mult"), None);
    }

    #[test]
    fn the_lists_are_sorted_so_that_they_can_be_searched() {
        assert!(TRAITS.is_sorted());
        assert!(WORDS.is_sorted());
    }
}
