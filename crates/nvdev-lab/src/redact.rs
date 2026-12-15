// SPDX-License-Identifier: GPL-3.0-only

//! Redaction of text before it is stored or returned.
//!
//! Log lines of an engine can name the home folder, the user and account numbers. The
//! [`Redactor`] replaces them at the writer, so that unredacted text never reaches the store.

use std::path::Path;

/// What a run of digits of account-number length is replaced with.
pub const ID_MARK: &str = "<id>";
/// What the home folder is replaced with.
pub const HOME_MARK: &str = "~";
/// What the user name is replaced with.
pub const USER_MARK: &str = "<user>";
/// What a word that looks like an email address is replaced with.
pub const EMAIL_MARK: &str = "<email>";

/// Runs of at least this many digits are treated as account numbers.
const ID_DIGITS: usize = 9;

/// Replaces the home folder, the user name and account-like values in text.
#[derive(Debug, Clone, Default)]
pub struct Redactor {
    homes: Vec<String>,
    user: Option<String>,
}

impl Redactor {
    /// A redactor that knows no home folder and no user name. It still replaces account-like
    /// values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A redactor for the user of this process, read from the environment.
    #[must_use]
    pub fn from_environment() -> Self {
        let mut redactor = Self::new();
        for key in ["HOME", "USERPROFILE"] {
            if let Some(home) = std::env::var_os(key) {
                redactor = redactor.home(Path::new(&home));
            }
        }
        for key in ["USER", "USERNAME"] {
            if let Ok(user) = std::env::var(key) {
                redactor = redactor.user(&user);
            }
        }
        redactor
    }

    /// Adds a home folder. Both separator styles of the path are replaced.
    #[must_use]
    pub fn home(mut self, home: &Path) -> Self {
        let text = home.to_string_lossy().into_owned();
        let trimmed = text.trim_end_matches(['/', '\\']);
        if trimmed.len() > 1 {
            self.homes.push(trimmed.to_owned());
            let swapped = if trimmed.contains('\\') {
                trimmed.replace('\\', "/")
            } else {
                trimmed.replace('/', "\\")
            };
            if swapped != trimmed {
                self.homes.push(swapped);
            }
            self.homes.sort_by_key(|home| std::cmp::Reverse(home.len()));
        }
        self
    }

    /// Sets the user name. Names shorter than three characters are ignored, because replacing
    /// them would shred ordinary words.
    #[must_use]
    pub fn user(mut self, user: &str) -> Self {
        if user.chars().count() >= 3 {
            self.user = Some(user.to_owned());
        }
        self
    }

    /// The text with every home folder, user name, email address and account-like number
    /// replaced.
    #[must_use]
    pub fn redact(&self, text: &str) -> String {
        let mut out = text.to_owned();
        for home in &self.homes {
            out = out.replace(home.as_str(), HOME_MARK);
        }
        if let Some(user) = &self.user {
            out = replace_whole_words(&out, user, USER_MARK);
        }
        replace_digit_runs(&replace_emails(&out))
    }
}

/// Replaces `word` where it is not part of a longer run of letters or digits.
fn replace_whole_words(text: &str, word: &str, mark: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut before: Option<char> = None;
    while let Some(at) = rest.find(word) {
        let (head, tail) = rest.split_at(at);
        let after = tail[word.len()..].chars().next();
        let previous = head.chars().next_back().or(before);
        out.push_str(head);
        if previous.is_some_and(char::is_alphanumeric) || after.is_some_and(char::is_alphanumeric) {
            out.push_str(word);
        } else {
            out.push_str(mark);
        }
        before = word.chars().next_back();
        rest = &tail[word.len()..];
    }
    out.push_str(rest);
    out
}

/// Replaces every word that has an `@` with text on both sides.
fn replace_emails(text: &str) -> String {
    let is_boundary =
        |c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | ',' | ';' | '(' | ')');
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        let looks_like_email = word
            .split_once('@')
            .is_some_and(|(name, host)| !name.is_empty() && host.contains('.'));
        out.push_str(if looks_like_email { EMAIL_MARK } else { word });
        word.clear();
    };
    for c in text.chars() {
        if is_boundary(c) {
            flush(&mut word, &mut out);
            out.push(c);
        } else {
            word.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

/// Replaces every run of [`ID_DIGITS`] or more digits.
fn replace_digit_runs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        out.push_str(if run.len() >= ID_DIGITS { ID_MARK } else { run });
        run.clear();
    };
    for c in text.chars() {
        if c.is_ascii_digit() {
            run.push(c);
        } else {
            flush(&mut run, &mut out);
            out.push(c);
        }
    }
    flush(&mut run, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn redactor() -> Redactor {
        Redactor::new()
            .home(Path::new("/home/madeup"))
            .user("madeup")
    }

    #[test]
    fn the_home_folder_becomes_a_tilde_in_both_separator_styles() {
        assert_eq!(
            redactor().redact("open /home/madeup/games/x.log failed"),
            "open ~/games/x.log failed"
        );
        let windows = Redactor::new().home(Path::new("C:\\Users\\Sample"));
        assert_eq!(windows.redact("C:\\Users\\Sample\\a"), "~\\a");
        assert_eq!(windows.redact("C:/Users/Sample/a"), "~/a");
    }

    #[test]
    fn the_user_name_is_replaced_only_as_a_whole_word() {
        assert_eq!(redactor().redact("user=madeup ok"), "user=<user> ok");
        assert_eq!(redactor().redact("madeupword stays"), "madeupword stays");
        assert_eq!(redactor().redact("/Users/madeup/x"), "/Users/<user>/x");
    }

    #[test]
    fn account_numbers_and_email_addresses_are_replaced() {
        assert_eq!(
            redactor().redact("account 76561190000000000 signed in"),
            "account <id> signed in"
        );
        assert_eq!(
            redactor().redact("mail to someone@example.invalid, please"),
            "mail to <email>, please"
        );
    }

    #[test]
    fn short_numbers_and_plain_text_are_kept() {
        let text = "frame 12345678 took 16 ms at 1920x1080 @ 60";
        assert_eq!(redactor().redact(text), text);
    }

    #[test]
    fn a_short_user_name_is_ignored() {
        assert_eq!(Redactor::new().user("ab").redact("cab ab"), "cab ab");
    }
}
