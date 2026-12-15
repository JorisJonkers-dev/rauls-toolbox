// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! A pattern for an archive's name (the list's `file_pattern`): `*` is any text (also none), `?` is one character and
//! `{version}` is a version number (`8.95`, `v1.2b`, `1_6_1`). A pattern fits a name without regard to case, with
//! spaces as underscores and without a browser's " (1)", and has to fit the whole name, extension included.

use crate::name::normalize;

/// The longest text a `{version}` takes.
const MAX_VERSION: usize = 24;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Text(String),
    Any,
    One,
    Version,
}

/// A parsed pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    tokens: Vec<Token>,
}

/// Why a pattern is not usable, in words; `None` when it is.
#[must_use]
pub fn problem(pattern: &str) -> Option<String> {
    if pattern.trim().is_empty() {
        return Some("is empty".to_owned());
    }
    if pattern.contains(['/', '\\']) {
        return Some("names a file, not a folder: it holds a / or a \\".to_owned());
    }
    let mut rest = pattern;
    while let Some(at) = rest.find('{') {
        let after = &rest[at..];
        if !after.starts_with("{version}") {
            return Some("has a { that is not {version}".to_owned());
        }
        rest = &after["{version}".len()..];
    }
    if rest.contains('}') {
        return Some("has a } with no {version} before it".to_owned());
    }
    None
}

impl Pattern {
    /// Reads a pattern; `None` when [`problem`] has something to say about it.
    #[must_use]
    pub fn new(pattern: &str) -> Option<Pattern> {
        if problem(pattern).is_some() {
            return None;
        }
        // Normalised the way names are, so `Vanilla UI *.7z` fits `vanilla_ui_plus.7z`.
        let lower = pattern.to_lowercase();
        let mut tokens = Vec::new();
        let mut text = String::new();
        let mut rest = lower.as_str();
        let flush = |text: &mut String, tokens: &mut Vec<Token>| {
            if !text.is_empty() {
                tokens.push(Token::Text(std::mem::take(text)));
            }
        };
        while !rest.is_empty() {
            if let Some(r) = rest.strip_prefix("{version}") {
                flush(&mut text, &mut tokens);
                tokens.push(Token::Version);
                rest = r;
                continue;
            }
            let c = rest.chars().next()?;
            rest = &rest[c.len_utf8()..];
            match c {
                '*' => {
                    flush(&mut text, &mut tokens);
                    if tokens.last() != Some(&Token::Any) {
                        tokens.push(Token::Any);
                    }
                }
                '?' => {
                    flush(&mut text, &mut tokens);
                    tokens.push(Token::One);
                }
                ' ' | '_' => {
                    if !text.ends_with('_') {
                        text.push('_');
                    }
                }
                other => text.push(other),
            }
        }
        flush(&mut text, &mut tokens);
        Some(Pattern { tokens })
    }

    /// Whether the pattern fits the file name; the version the `{version}` took (as the name writes it), when the
    /// pattern has one and the name fits.
    #[must_use]
    pub fn fits(&self, file_name: &str) -> Option<Option<String>> {
        let name: Vec<char> = normalize(file_name).chars().collect();
        let mut taken = None;
        fit(&self.tokens, &name, &mut taken).then_some(taken)
    }

    /// Whether the pattern has a `{version}` in it.
    #[must_use]
    pub fn has_version(&self) -> bool {
        self.tokens.contains(&Token::Version)
    }
}

fn fit(tokens: &[Token], name: &[char], taken: &mut Option<String>) -> bool {
    let Some((first, rest)) = tokens.split_first() else {
        return name.is_empty();
    };
    match first {
        Token::Text(t) => {
            let n = t.chars().count();
            name.len() >= n
                && name.iter().take(n).copied().eq(t.chars())
                && fit(rest, &name[n..], taken)
        }
        Token::One => !name.is_empty() && fit(rest, &name[1..], taken),
        Token::Any => (0..=name.len()).any(|n| fit(rest, &name[n..], taken)),
        Token::Version => {
            for n in (1..=name.len().min(MAX_VERSION)).rev() {
                let candidate: String = name[..n].iter().collect();
                if is_version(&candidate) && fit(rest, &name[n..], taken) {
                    *taken = Some(candidate);
                    return true;
                }
            }
            false
        }
    }
}

/// A version: an optional `v`, a digit, then digits, letters, dots, dashes and underscores, not ending in a separator.
fn is_version(text: &str) -> bool {
    let body = text.strip_prefix('v').unwrap_or(text);
    body.starts_with(|c: char| c.is_ascii_digit())
        && body
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && !text.ends_with(['.', '-', '_'])
}
