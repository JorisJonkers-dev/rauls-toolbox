// SPDX-License-Identifier: GPL-3.0-only

//! A question to a server that answers with a short text, such as the interface of a store.
//!
//! A [`crate::Fetcher`] brings files, and a server that says no is an error there. Here the answer counts whatever its
//! status is, because an interface says in its headers and its text why it says no.

use std::collections::VecDeque;
use std::fmt;
use std::sync::{Mutex, PoisonError};

use nvbase_jobs::CancelToken;

use crate::FetchError;
use crate::request::{Body, Header, Url};

/// The most bytes that an answer may have when nothing else is said.
const MAX_BYTES: u64 = 8 * 1024 * 1024;

/// What is asked. Nothing of it but the host is ever shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// Whom, and what.
    pub url: Url,
    /// The headers.
    pub headers: Vec<Header>,
    /// What is sent along. A question with a body is a `POST`.
    pub body: Option<Body>,
    /// The most bytes that the answer may have.
    pub max_bytes: u64,
}

impl Question {
    /// A question without headers and without a body.
    #[must_use]
    pub const fn new(url: Url) -> Self {
        Self {
            url,
            headers: Vec::new(),
            body: None,
            max_bytes: MAX_BYTES,
        }
    }
}

/// What a server answered. It can hold a key, so its headers and its text are never shown.
#[derive(Clone, PartialEq, Eq)]
pub struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    text: String,
}

impl Reply {
    /// An answer with this `status`, these `headers` and this `text`.
    #[must_use]
    pub fn new(
        status: u16,
        headers: impl IntoIterator<Item = (String, String)>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            status,
            headers: headers.into_iter().collect(),
            text: text.into(),
        }
    }

    /// The status.
    #[must_use]
    pub const fn status(&self) -> u16 {
        self.status
    }

    /// The value of the first header called `name`, whatever its case.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        let mut found = self.headers.iter();
        found
            .find(|(other, _)| other.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// The text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Debug for Reply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Reply({}, {} bytes)", self.status, self.text.len())
    }
}

/// Something that asks servers.
pub trait Asker {
    /// Asks `question` once. An answer that leads to another address is an answer like any other: nothing is sent on.
    ///
    /// # Errors
    ///
    /// Returns a [`FetchError`] when no whole answer came. It never repeats what was asked.
    fn ask(&self, question: &Question, cancel: &CancelToken) -> Result<Reply, FetchError>;
}

/// Stands in for the network: it gives one answer after another, and remembers the questions.
#[derive(Debug, Default)]
pub struct ScriptedAsker {
    script: Mutex<VecDeque<Result<Reply, FetchError>>>,
    asked: Mutex<Vec<Question>>,
}

impl ScriptedAsker {
    /// One that plays `script`.
    #[must_use]
    pub fn new(script: impl IntoIterator<Item = Result<Reply, FetchError>>) -> Self {
        Self {
            script: Mutex::new(script.into_iter().collect()),
            asked: Mutex::default(),
        }
    }

    /// The questions so far.
    #[must_use]
    pub fn asked(&self) -> Vec<Question> {
        let asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        asked.clone()
    }
}

impl Asker for ScriptedAsker {
    /// # Panics
    ///
    /// When the script has no answer left: the code under test asks more often than the test expects.
    fn ask(&self, question: &Question, cancel: &CancelToken) -> Result<Reply, FetchError> {
        if cancel.is_cancelled() {
            return Err(FetchError::Stopped);
        }
        let mut asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        asked.push(question.clone());
        let mut script = self.script.lock().unwrap_or_else(PoisonError::into_inner);
        let next = script.pop_front();
        next.unwrap_or_else(|| panic!("the script has no answer for {question:?}"))
    }
}

/// `values` as the text of a form or the end of an address: `a=1&b=x%20y`. Everything but letters, digits and `-._~` is
/// written as `%20` and so on.
#[must_use]
pub fn form<'a>(values: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    let escaped = |part: &str| {
        let mut text = String::new();
        for byte in part.bytes() {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                text.push(char::from(byte));
            } else {
                text.push('%');
                for half in [byte >> 4, byte & 15] {
                    text.push(char::from(b"0123456789ABCDEF"[usize::from(half)]));
                }
            }
        }
        text
    };
    let pairs = values.into_iter();
    pairs
        .map(|(name, value)| format!("{}={}", escaped(name), escaped(value)))
        .collect::<Vec<_>>()
        .join("&")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn question() -> Question {
        Question {
            headers: vec![Header::new("Authorization", "Bearer s3cret").unwrap()],
            body: Some(Body::new("token=s3cret").unwrap()),
            ..Question::new("https://example.test/ask?key=s3cret".parse().unwrap())
        }
    }

    #[test]
    fn a_form_escapes_what_would_end_a_value() {
        let text = form([("a", "1"), ("b c", "x y&z=+%\u{e9}"), ("d", "")]);
        assert_eq!(text, "a=1&b%20c=x%20y%26z%3D%2B%25%C3%A9&d=");
        assert_eq!(form([]), "");
    }

    #[test]
    fn neither_a_question_nor_an_answer_shows_what_it_holds() {
        let headers = [("Set-Cookie".to_owned(), "s3cret".to_owned())];
        let reply = Reply::new(200, headers, "{\"token\":\"s3cret\"}");
        let shown = format!("{:?} {reply:?}", question());
        assert!(!shown.contains("s3cret"), "{shown}");
        assert!(shown.contains("example.test"), "{shown}");
        assert_eq!(reply.header("set-cookie"), Some("s3cret"));
        assert_eq!(reply.header("other"), None);
    }

    #[test]
    fn a_script_answers_in_order_and_remembers_what_was_asked() {
        let asker = ScriptedAsker::new([
            Ok(Reply::new(403, [], "no")),
            Err(FetchError::Offline("made up".to_owned())),
        ]);
        let go = CancelToken::new();
        let reply = asker.ask(&question(), &go).unwrap();
        assert_eq!((reply.status(), reply.text()), (403, "no"));
        assert!(matches!(
            asker.ask(&question(), &go),
            Err(FetchError::Offline(_))
        ));
        go.cancel();
        assert!(matches!(
            asker.ask(&question(), &go),
            Err(FetchError::Stopped)
        ));
        assert_eq!(asker.asked(), [question(), question()]);
    }
}
