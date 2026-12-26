// SPDX-License-Identifier: GPL-3.0-only

//! The name of a function or a parameter in each language, by one rule from its old name. Nobody writes one by hand.
//!
//! The rule: the old name is cut into words, and each language joins them as its own code does. `GetUIString` is
//! `getUIString` in Luau and `get_ui_string` in Python, Ruby and Rust. A name that means something else there gets an
//! underscore behind it.

use std::collections::BTreeMap;
use std::fmt;

/// A language in which somebody can write a mod.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Language {
    /// Luau.
    Luau,
    /// Python.
    Python,
    /// Ruby.
    Ruby,
    /// Rust.
    Rust,
}

/// The words that every library of ours has for itself: `on` is also the name of the first parameter of a function
/// that is called on something.
const OURS: &[&str] = &["call", "data", "on"];

/// The reserved words of Luau (<https://luau.org/grammar>). `continue`, `export` and `type` are names too.
const LUAU: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local",
    "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

/// The keywords of Python (<https://docs.python.org/3/reference/lexical_analysis.html#keywords>) that are in lower
/// case. `case`, `match` and `type` are names too.
const PYTHON: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda",
    "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];

/// The keywords of Ruby (<https://docs.ruby-lang.org/en/master/syntax/keywords_rdoc.html>) that are in lower case.
const RUBY: &[&str] = &[
    "alias", "and", "begin", "break", "case", "class", "def", "do", "else", "elsif", "end",
    "ensure", "false", "for", "if", "in", "module", "next", "nil", "not", "or", "redo", "rescue",
    "retry", "return", "self", "super", "then", "true", "undef", "unless", "until", "when",
    "while", "yield",
];

/// The keywords of Rust, also those kept for later (<https://doc.rust-lang.org/reference/keywords.html>), and
/// `engine`, which every function of the SDK takes first.
const RUST: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "engine", "enum", "extern", "false", "final", "fn", "for", "gen", "if",
    "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub",
    "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

impl Language {
    /// Every language, in the order of the reference.
    pub const ALL: [Self; 4] = [Self::Luau, Self::Python, Self::Ruby, Self::Rust];

    /// The word for the language in `api.json`.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Luau => "luau",
            Self::Python => "python",
            Self::Ruby => "ruby",
            Self::Rust => "rust",
        }
    }

    /// The name for readers.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::Luau => "Luau",
            Self::Python => "Python",
            Self::Ruby => "Ruby",
            Self::Rust => "Rust",
        }
    }

    /// The name here of a function or a parameter with this old name.
    #[must_use]
    pub fn name(self, old: &str) -> String {
        let (mut name, reserved) = match self {
            Self::Luau => (camel_case(old), LUAU),
            Self::Python => (snake_case(old), PYTHON),
            Self::Ruby => (snake_case(old), RUBY),
            Self::Rust => (snake_case(old), RUST),
        };
        if reserved.contains(&name.as_str()) || OURS.contains(&name.as_str()) {
            name.push('_');
        }
        name
    }
}

/// The words of an old name: `GetUIString` has `Get`, `UI` and `String`.
///
/// A capital begins a word when a small letter stands before it or after it. A digit belongs to what stands before it,
/// so `GetDistance3D` ends with the word `Distance3D`, and `V3Lerp` has `V3` and `Lerp`. An underscore between
/// two words belongs to neither.
fn words(old: &str) -> Vec<&str> {
    let letters = old.as_bytes();
    let mut words = Vec::new();
    let mut from = 0;
    for (at, letter) in letters.iter().enumerate() {
        let small = |at: Option<usize>| {
            at.and_then(|at| letters.get(at))
                .is_some_and(u8::is_ascii_lowercase)
        };
        if *letter == b'_' {
            words.push(&old[from..at]);
            from = at + 1;
        } else if letter.is_ascii_uppercase() && (small(at.checked_sub(1)) || small(Some(at + 1))) {
            words.push(&old[from..at]);
            from = at;
        }
    }
    words.push(&old[from..]);
    words.retain(|word| !word.is_empty());
    words
}

fn snake_case(old: &str) -> String {
    words(old).join("_").to_ascii_lowercase()
}

/// The first word is small up to its first digit, and every other one begins with a capital. All else stays as it was.
fn camel_case(old: &str) -> String {
    let mut name = String::new();
    for word in words(old) {
        let end = if name.is_empty() {
            word.find(|c: char| c.is_ascii_digit())
                .unwrap_or(word.len())
        } else {
            1
        };
        let (begin, rest) = word.split_at(end);
        if name.is_empty() {
            name.push_str(&begin.to_ascii_lowercase());
        } else {
            name.push_str(&begin.to_ascii_uppercase());
        }
        name.push_str(rest);
    }
    name
}

/// The name of one thing in each language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InEachLanguage([String; Language::ALL.len()]);

impl InEachLanguage {
    /// The names that follow from an old one.
    #[must_use]
    pub fn of(old: &str) -> Self {
        Self(Language::ALL.map(|language| language.name(old)))
    }

    /// Every language with the name there.
    pub fn iter(&self) -> impl Iterator<Item = (Language, &str)> {
        let names = self.0.iter().map(String::as_str);
        Language::ALL.into_iter().zip(names)
    }

    /// The names, each once, with the languages that have it.
    #[must_use]
    pub fn grouped(&self) -> Vec<(&str, Vec<Language>)> {
        let mut groups: Vec<(&str, Vec<Language>)> = Vec::new();
        for (language, name) in self.iter() {
            match groups.iter_mut().find(|(one, _)| *one == name) {
                Some((_, languages)) => languages.push(language),
                None => groups.push((name, vec![language])),
            }
        }
        groups
    }
}

/// Several old names that would be one name in a language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clash {
    /// The language.
    pub language: Language,
    /// The name there.
    pub name: String,
    /// The old names.
    pub old: Vec<String>,
}

impl fmt::Display for Clash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} would all be `{}` in {}",
            self.old.join(", "),
            self.name,
            self.language.title()
        )
    }
}

/// Every name that more than one of these old names would have. A library can have no function twice.
#[must_use]
pub fn clashes<'a>(old: impl IntoIterator<Item = &'a str>) -> Vec<Clash> {
    let mut taken: BTreeMap<(Language, String), Vec<String>> = BTreeMap::new();
    for old in old {
        for language in Language::ALL {
            let names = taken.entry((language, language.name(old))).or_default();
            names.push(old.to_owned());
        }
    }
    let twice = taken.into_iter().filter(|(_, old)| old.len() > 1);
    twice
        .map(|((language, name), old)| Clash {
            language,
            name,
            old,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Catalogue, Names};

    /// The name in Luau, and the one in Python, Ruby and Rust, where they agree.
    fn both(old: &str) -> (String, String) {
        let snake = Language::Rust.name(old);
        assert_eq!(Language::Python.name(old), snake, "{old}");
        assert_eq!(Language::Ruby.name(old), snake, "{old}");
        (Language::Luau.name(old), snake)
    }

    #[test]
    fn a_name_is_cut_into_words_and_joined_as_the_language_does() {
        for (old, luau, others) in [
            ("GetItemCount", "getItemCount", "get_item_count"),
            ("Floor", "floor", "floor"),
            ("GetUIString", "getUIString", "get_ui_string"),
            ("IsBSALoaded", "isBSALoaded", "is_bsa_loaded"),
            ("GetEditorID", "getEditorID", "get_editor_id"),
            ("AXMadeUp", "axMadeUp", "ax_made_up"),
            ("flagID", "flagID", "flag_id"),
            ("cell", "cell", "cell"),
            ("Ar_Size", "arSize", "ar_size"),
            ("Made_up", "madeUp", "made_up"),
            ("con_TFC", "conTFC", "con_tfc"),
        ] {
            assert_eq!(both(old), (luau.to_owned(), others.to_owned()), "{old}");
        }
    }

    #[test]
    fn a_digit_belongs_to_what_stands_before_it() {
        for (old, luau, others) in [
            ("Log10", "log10", "log10"),
            ("V3Lerp", "v3Lerp", "v3_lerp"),
            ("GetDistance3D", "getDistance3D", "get_distance3d"),
            ("GetHit3DData", "getHit3DData", "get_hit3d_data"),
            ("Update3D", "update3D", "update3d"),
            ("value1", "value1", "value1"),
        ] {
            assert_eq!(both(old), (luau.to_owned(), others.to_owned()), "{old}");
        }
    }

    #[test]
    fn a_word_that_a_language_keeps_for_itself_gets_an_underscore() {
        let names = |old: &str| Language::ALL.map(|language| language.name(old));
        assert_eq!(names("While"), ["while_", "while_", "while_", "while_"]);
        assert_eq!(names("global"), ["global", "global_", "global", "global"]);
        assert_eq!(names("Let"), ["let", "let", "let", "let_"]);
        assert_eq!(names("Nil"), ["nil_", "nil", "nil_", "nil"]);
        assert_eq!(names("engine"), ["engine", "engine", "engine", "engine_"]);
        // What the libraries have for themselves, in every language.
        assert_eq!(names("Call"), ["call_"; 4]);
        assert_eq!(names("on"), ["on_"; 4]);
        // Only the whole name counts.
        assert_eq!(names("CallMadeUp")[0], "callMadeUp");
    }

    #[test]
    fn two_old_names_that_become_one_are_a_clash_in_each_language_where_they_do() {
        let clash = |language, name: &str| Clash {
            language,
            name: name.to_owned(),
            old: vec!["Made_Up".to_owned(), "MadeUp".to_owned()],
        };
        let found = clashes(["Made_Up", "Other", "MadeUp"]);
        assert_eq!(
            found,
            [
                clash(Language::Luau, "madeUp"),
                clash(Language::Python, "made_up"),
                clash(Language::Ruby, "made_up"),
                clash(Language::Rust, "made_up"),
            ]
        );
        assert_eq!(
            found[0].to_string(),
            "Made_Up, MadeUp would all be `madeUp` in Luau"
        );
        assert_eq!(clashes(["Made", "Up"]), []);
    }

    #[test]
    fn no_two_functions_have_one_name_in_any_language() {
        // The rows, and with them every function that is only on the list and gets its row later.
        let catalogue = Catalogue::builtin().expect("every group file reads");
        assert_eq!(clashes(catalogue.functions().map(|row| &*row.name)), []);
        let names = Names::builtin().expect("every list of names reads");
        assert_eq!(clashes(names.functions.iter().map(|one| &*one.name)), []);
    }

    #[test]
    fn no_two_parameters_of_a_function_have_one_name_and_none_is_the_thing_it_is_called_on() {
        let catalogue = Catalogue::builtin().expect("every group file reads");
        for row in catalogue.functions() {
            let params = row.params.iter().map(|param| &*param.name);
            let rest = row.rest.iter().map(|rest| &*rest.name);
            let names: Vec<&str> = params.chain(rest).collect();
            for old in &names {
                for (language, name) in InEachLanguage::of(old).iter() {
                    assert_ne!(name, "on", "{}: {language:?}", row.name);
                }
            }
            assert_eq!(clashes(names), [], "{}", row.name);
        }
    }

    #[test]
    fn the_names_are_grouped_by_what_they_are() {
        let names = InEachLanguage::of("GetRadius");
        let [luau, python, ruby, rust] = Language::ALL;
        assert_eq!(
            names.grouped(),
            [
                ("getRadius", vec![luau]),
                ("get_radius", vec![python, ruby, rust])
            ]
        );
        assert_eq!(
            InEachLanguage::of("light").grouped(),
            [("light", Language::ALL.to_vec())]
        );
    }
}
