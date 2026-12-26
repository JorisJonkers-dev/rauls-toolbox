// SPDX-License-Identifier: GPL-3.0-only

//! One question to the interfaces of Steam.
//!
//! A method that belongs to a service takes its parameters as one JSON text, `input_json`, and gives its answer as JSON
//! under `response` (Steamworks, "Web API Overview"). A number of 64 bits is a text there. What came of it is a number of
//! its own in the header `X-eresult`, whose meanings are in the Steamworks documentation of `EResult`.

use std::fmt::Debug;

use nvbase_fetch::{Asker, Body, Header, Question, Url, form};
use nvbase_jobs::CancelToken;
use raul_store::{Private, StoreError};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// Where the interfaces of Steam are.
const SERVER: &str = "https://api.steampowered.com";

/// The most bytes of an answer.
const MAX_BYTES: u64 = 4 * 1024 * 1024;

/// What Steam says came of a question: the numbers of `EResult` that Raul has an answer to.
pub mod code {
    pub const OK: u32 = 1;
    pub const FAIL: u32 = 2;
    pub const INVALID_PASSWORD: u32 = 5;
    pub const FILE_NOT_FOUND: u32 = 9;
    pub const ACCESS_DENIED: u32 = 15;
    pub const TIMEOUT: u32 = 16;
    pub const SERVICE_UNAVAILABLE: u32 = 20;
    pub const EXPIRED: u32 = 27;
    pub const DUPLICATE_REQUEST: u32 = 29;
    pub const ACCOUNT_DISABLED: u32 = 43;
    pub const WRONG_MAIL_CODE: u32 = 65;
    pub const LATE_MAIL_CODE: u32 = 71;
    pub const RATE_LIMIT: u32 = 84;
    pub const LOGIN_THROTTLE: u32 = 87;
    pub const WRONG_APP_CODE: u32 = 88;
}

/// A method of an interface, `Interface/Method`.
#[derive(Debug, Clone, Copy)]
pub enum Method {
    /// One that only asks.
    Get(&'static str),
    /// One that does something.
    Post(&'static str),
}

/// A number of 64 bits, which is a text in JSON. A plain number is taken as well.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Number(pub String);

impl<'de> Deserialize<'de> for Number {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        match Value::deserialize(from)? {
            Value::String(text) => Ok(Self(text)),
            Value::Number(number) => Ok(Self(number.to_string())),
            _ => Err(serde::de::Error::custom("no number")),
        }
    }
}

/// What came of a question.
pub struct Answer {
    /// One of [`code`], or another number of `EResult`.
    pub code: u32,
    /// Whether Steam gave the result itself. Without it only the status says that it went well, and that can be the status of
    /// somebody in between.
    pub is_said: bool,
    text: String,
}

impl Answer {
    /// What is under `response`. `what` was asked, for the error.
    pub fn read<T: DeserializeOwned>(&self, what: &str) -> Result<T, StoreError> {
        #[derive(Deserialize)]
        struct Envelope<T> {
            response: T,
        }
        let read: Envelope<T> = serde_json::from_str(&self.text)
            .map_err(|_| unknown(what, "a text that Raul cannot read"))?;
        Ok(read.response)
    }
}

/// An answer to `what` that Raul does not know. `why` never has a word of the answer.
pub fn unknown(what: &str, why: &str) -> StoreError {
    StoreError::Unexpected(format!("to {what} ({why})"))
}

/// What the number `result` means when a question for `what` ends with it, for the ones that mean the same everywhere.
pub fn refused(result: u32, what: &str) -> StoreError {
    match result {
        code::RATE_LIMIT | code::LOGIN_THROTTLE => StoreError::TooManyTries,
        code::SERVICE_UNAVAILABLE | code::TIMEOUT => {
            StoreError::NoConnection(format!("its server is busy (result {result})"))
        }
        code::ACCOUNT_DISABLED => StoreError::Declined,
        _ => unknown(what, &format!("result {result}")),
    }
}

/// The interfaces of Steam, asked through `A`.
#[derive(Debug, Clone)]
pub struct Service<A> {
    asker: A,
    server: String,
}

impl<A: Asker + Debug> Service<A> {
    /// The real ones.
    pub fn new(asker: A) -> Self {
        Self {
            asker,
            server: SERVER.to_owned(),
        }
    }

    /// Made-up ones, for the tests of this crate.
    #[cfg(test)]
    pub fn at(asker: A, server: &str) -> Self {
        Self {
            asker,
            server: server.to_owned(),
        }
    }

    /// Asks `method` with `values`, as the account of `access` when there is one.
    pub fn ask(
        &self,
        method: Method,
        values: &Value,
        access: Option<&Private>,
        cancel: &CancelToken,
    ) -> Result<Answer, StoreError> {
        let nonsense = || unknown("a question", "a text that cannot be sent");
        let input = values.to_string();
        let mut fields = vec![("input_json", input.as_str())];
        fields.extend(access.map(|access| ("access_token", access.expose())));
        let fields = form(fields);
        let (Method::Get(name) | Method::Post(name)) = method;
        let address = format!("{}/{name}/v1/", self.server);
        let (address, body, headers) = match method {
            Method::Get(_) => (format!("{address}?{fields}"), None, Vec::new()),
            Method::Post(_) => {
                let kind = Header::new("Content-Type", "application/x-www-form-urlencoded");
                let body = Body::new(fields).map_err(|_| nonsense())?;
                (address, Some(body), vec![kind.map_err(|_| nonsense())?])
            }
        };
        let url: Url = address.parse().map_err(|_| nonsense())?;
        let question = Question {
            headers,
            body,
            max_bytes: MAX_BYTES,
            ..Question::new(url)
        };
        let reply = self.asker.ask(&question, cancel)?;
        let code = reply.header("X-eresult").and_then(|text| text.parse().ok());
        let is_said = code.is_some();
        let code = match (reply.status(), code) {
            (429, _) => return Err(StoreError::TooManyTries),
            // A result says more than the status that came with it.
            (_, Some(code)) if code != code::OK => code,
            (200, _) => code::OK,
            (401 | 403, _) => code::ACCESS_DENIED,
            (status @ 500.., _) => {
                let why = format!("its server has a fault ({status})");
                return Err(StoreError::NoConnection(why));
            }
            (status, _) => return Err(unknown("a question", &format!("status {status}"))),
        };
        Ok(Answer {
            code,
            is_said,
            text: reply.text().to_owned(),
        })
    }
}
