// SPDX-License-Identifier: GPL-3.0-only

//! What is asked for.

use std::fmt;
use std::str::FromStr;

/// The address of a file on a server, over a secure connection. An address can hold a key, so only its host is ever
/// shown.
#[derive(Clone, PartialEq, Eq)]
pub struct Url(String);

impl Url {
    /// The whole address, for the adapter.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The host, with its port when the address names one.
    #[must_use]
    pub fn host(&self) -> &str {
        host(&self.0).unwrap_or_default()
    }
}

/// What stands between the scheme and the path.
fn host(url: &str) -> Option<&str> {
    url.split_once("://")?.1.split(['/', '?', '#']).next()
}

impl fmt::Display for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.host())
    }
}

impl fmt::Debug for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Url({self})")
    }
}

/// A text that is no address that can be fetched. It does not repeat the text, which can hold a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadUrl;

impl fmt::Display for BadUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the address does not start with https:// and a host")
    }
}

impl std::error::Error for BadUrl {}

impl FromStr for Url {
    type Err = BadUrl;

    /// Reads an address. Characters that an address cannot hold, such as a space in a file name, are written as `%20`
    /// and so on; what is encoded already stays as it is. Without encryption only this machine can be asked.
    fn from_str(text: &str) -> Result<Self, BadUrl> {
        let (scheme, _) = text.split_once("://").ok_or(BadUrl)?;
        let host = host(text).ok_or(BadUrl)?;
        // A name and a password in an address would end up in places that show addresses.
        let plain = !host.is_empty()
            && host.bytes().all(|b| {
                b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']')
            });
        let here = host == "127.0.0.1" || host.starts_with("127.0.0.1:");
        if !plain || !(scheme == "https" || scheme == "http" && here) {
            return Err(BadUrl);
        }
        let mut url = String::with_capacity(text.len());
        for byte in text.bytes() {
            let fits = byte.is_ascii_graphic()
                && !matches!(
                    byte,
                    b'"' | b'<' | b'>' | b'\\' | b'^' | b'`' | b'{' | b'|' | b'}'
                );
            if fits {
                url.push(char::from(byte));
            } else {
                url.push('%');
                for half in [byte >> 4, byte & 15] {
                    url.push(char::from(b"0123456789ABCDEF"[usize::from(half)]));
                }
            }
        }
        Ok(Self(url))
    }
}

/// A line that goes to the server with the request, such as a key. Its value is never shown.
#[derive(Clone, PartialEq, Eq)]
pub struct Header {
    name: String,
    value: String,
}

/// The headers that an adapter makes itself out of the address and the point to go on from.
const OWN: [&str; 6] = [
    "connection",
    "content-length",
    "host",
    "if-range",
    "range",
    "transfer-encoding",
];

/// A header that would break the request. It does not repeat the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadHeader(pub String);

impl fmt::Display for BadHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the header `{}` cannot be sent", self.0.escape_default())
    }
}

impl std::error::Error for BadHeader {}

impl Header {
    /// A header.
    ///
    /// # Errors
    ///
    /// Returns [`BadHeader`] when the name is not a word of letters, digits and `-`, when the value has a character that
    /// could start another header, or when the adapter makes this header itself, such as `Range`.
    pub fn new(name: &str, value: &str) -> Result<Self, BadHeader> {
        let name_ok =
            !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        let value_ok = value.bytes().all(|b| b == b' ' || b.is_ascii_graphic());
        let own = OWN.iter().any(|own| name.eq_ignore_ascii_case(own));
        if name_ok && value_ok && !own {
            Ok(Self {
                name: name.to_owned(),
                value: value.to_owned(),
            })
        } else {
            Err(BadHeader(name.to_owned()))
        }
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The value, for the adapter.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }
}

impl fmt::Debug for Header {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Header({}: [redacted])", self.name)
    }
}

/// From where a download goes on. The caller uses it for the same file only; its address may be another one, because
/// some servers give a new address for each try.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumePoint {
    bytes: u64,
    validator: String,
}

impl ResumePoint {
    /// The point after `bytes` bytes of the file that the server knows by `validator`, such as its `ETag`. Without a
    /// validator nobody can say whether the rest belongs to the same file, so `None` when it is empty or weak.
    #[must_use]
    pub fn new(bytes: u64, validator: &str) -> Option<Self> {
        let usable = !validator.starts_with("W/")
            && !validator.is_empty()
            && validator.bytes().all(|b| b == b' ' || b.is_ascii_graphic());
        (usable && bytes > 0).then(|| Self {
            bytes,
            validator: validator.to_owned(),
        })
    }

    /// How many bytes are there already.
    #[must_use]
    pub const fn bytes(&self) -> u64 {
        self.bytes
    }

    /// What the server knows the file by.
    #[must_use]
    pub fn validator(&self) -> &str {
        &self.validator
    }
}

/// What a request says to the server beside its address and headers, such as a question to an interface that answers
/// questions. It can hold a key or what a person typed, so only its length is ever shown.
#[derive(Clone, PartialEq, Eq)]
pub struct Body {
    text: String,
    repeatable: bool,
}

/// A body that cannot be sent. It does not repeat the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadBody;

impl fmt::Display for BadBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the body of the request holds a character that cannot be sent")
    }
}

impl std::error::Error for BadBody {}

impl Body {
    /// A body that is sent once. What kind of text it is, a `Content-Type` header says.
    ///
    /// # Errors
    ///
    /// Returns [`BadBody`] when the text has a control character other than a tab and a line end.
    pub fn new(text: impl Into<String>) -> Result<Self, BadBody> {
        let text = text.into();
        let fits = |c: char| !c.is_control() || matches!(c, '\t' | '\n' | '\r');
        if text.chars().all(fits) {
            Ok(Self {
                text,
                repeatable: false,
            })
        } else {
            Err(BadBody)
        }
    }

    /// The same body, which may be sent again when the first try fails: the server only answers, and changes nothing.
    #[must_use]
    pub fn repeatable(self) -> Self {
        Self {
            repeatable: true,
            ..self
        }
    }

    /// Whether it may be sent again when the first try fails.
    #[must_use]
    pub const fn is_repeatable(&self) -> bool {
        self.repeatable
    }

    /// The text, for the adapter.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Body([redacted], {} bytes)", self.text.len())
    }
}

/// What is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchRequest {
    /// Where it is.
    pub url: Url,
    /// The most bytes that the file may have. There is always a limit, so that no server can fill the disk.
    pub max_bytes: u64,
    /// From where to go on. Without it the download starts at the beginning.
    pub resume: Option<ResumePoint>,
    /// What else goes to the server.
    pub headers: Vec<Header>,
    /// What is said to the server. With it the request is a POST, which follows no redirect and does not go on from a
    /// point.
    pub body: Option<Body>,
}

impl FetchRequest {
    /// A request for the whole file.
    #[must_use]
    pub const fn new(url: Url, max_bytes: u64) -> Self {
        Self {
            url,
            max_bytes,
            resume: None,
            headers: Vec::new(),
            body: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_secure_or_on_this_machine() {
        for good in [
            "https://example.test/a",
            "https://example.test",
            "https://example.test:8443/a?b=c#d",
            "http://127.0.0.1:80/a",
            "http://127.0.0.1",
        ] {
            assert_eq!(good.parse::<Url>().unwrap().as_str(), good);
        }
        for bad in [
            "",
            "example.test/a",
            "http://example.test/a",
            "http://127.0.0.1.example.test/a",
            "http://127.0.0.1@example.test/a",
            "https:///a",
            "https://user:word@example.test/a",
            "file:///etc/hosts",
            "-o https://example.test",
        ] {
            assert_eq!(bad.parse::<Url>(), Err(BadUrl), "{bad}");
        }
    }

    #[test]
    fn characters_that_do_not_fit_are_encoded_and_encoded_ones_stay() {
        let url: Url = "https://example.test/a b%20c/é?q=\"1\"\n".parse().unwrap();
        assert_eq!(
            url.as_str(),
            "https://example.test/a%20b%20c/%C3%A9?q=%221%22%0A"
        );
    }

    #[test]
    fn a_key_in_an_address_a_header_or_a_body_is_not_shown() {
        let url: Url = "https://cdn.example.test/f.zip?key=s3cret".parse().unwrap();
        let mut request = FetchRequest::new(url, 1);
        request.headers = vec![Header::new("apikey", "s3cret").unwrap()];
        request.body = Some(Body::new("{\"key\": \"s3cret\"}").unwrap());
        let shown = format!("{request:?} {}", request.url);
        assert!(
            !shown.contains("s3cret") && shown.contains("cdn.example.test"),
            "{shown}"
        );
    }

    #[test]
    fn a_body_is_shown_as_its_size_only() {
        let body = Body::new("{\"key\": \"s3cret\"}").unwrap();
        assert_eq!(format!("{body:?}"), "Body([redacted], 17 bytes)");
    }

    #[test]
    fn a_header_cannot_start_another_one() {
        for (name, value) in [("a", "b\r\nc: d"), ("a: b", "c"), ("", "c"), ("a", "b\nc")] {
            assert_eq!(Header::new(name, value), Err(BadHeader(name.to_owned())));
        }
        for own in ["If-Range", "host"] {
            assert!(Header::new(own, "a").is_err());
        }
        assert!(Header::new("Accept", "\"a\", b/c").is_ok());
    }

    #[test]
    fn a_body_is_text_that_is_sent_once_unless_the_caller_says_otherwise() {
        let body = Body::new("{\n\t\"a\": \"é\"\r\n}").unwrap();
        assert!(!body.is_repeatable());
        assert!(body.repeatable().is_repeatable());
        for bad in ["a\0b", "\u{1b}[0m"] {
            assert_eq!(Body::new(bad), Err(BadBody));
        }
    }

    #[test]
    fn only_a_strong_validator_lets_a_download_go_on() {
        assert!(ResumePoint::new(5, "\"abc\"").is_some());
        for (bytes, validator) in [(5, ""), (5, "W/\"abc\""), (0, "\"abc\""), (5, "a\nb")] {
            assert_eq!(ResumePoint::new(bytes, validator), None);
        }
    }
}
