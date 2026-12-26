// SPDX-License-Identifier: GPL-3.0-only

//! What a server says before the bytes.

use std::io::{self, BufRead, Read as _};

use nvbase_fetch::{Answer, FetchError, Reply, Url};

/// The most bytes of all lines before the file.
const MAX_HEAD: u64 = 64 * 1024;

fn unreadable(what: &str) -> FetchError {
    FetchError::Io(io::Error::new(
        io::ErrorKind::InvalidData,
        format!("the answer of the server cannot be read: {what}"),
    ))
}

/// The status and the headers of an answer.
#[derive(Debug, PartialEq, Eq)]
pub struct Head {
    status: u16,
    headers: Vec<(String, String)>,
}

impl Head {
    /// Reads the lines before the bytes. `None` when the connection ended before all of them were there.
    pub fn read(input: &mut impl BufRead) -> Result<Option<Self>, FetchError> {
        let mut input = input.take(MAX_HEAD);
        loop {
            let mut lines = Vec::new();
            loop {
                let mut line = Vec::new();
                input.read_until(b'\n', &mut line)?;
                if line.last() != Some(&b'\n') {
                    return if input.limit() == 0 {
                        Err(unreadable("it has too many headers"))
                    } else {
                        Ok(None)
                    };
                }
                // Names and the values used here are ASCII; anything else is not looked at.
                let text = String::from_utf8_lossy(&line).trim_end().to_owned();
                if text.is_empty() {
                    break;
                }
                lines.push(text);
            }
            let status = lines
                .first()
                .and_then(|line| line.strip_prefix("HTTP/"))
                .and_then(|line| line.split(' ').nth(1))
                .and_then(|status| status.parse().ok())
                .ok_or_else(|| unreadable("it has no status"))?;
            // An early word such as "go on" comes before the real answer.
            if (100..200).contains(&status) {
                continue;
            }
            let headers = lines[1..]
                .iter()
                .filter_map(|line| line.split_once(':'))
                .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_owned()))
                .collect();
            return Ok(Some(Self { status, headers }));
        }
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(other, _)| other == name)
            .map(|(_, value)| value.as_str())
    }

    /// Where the server says that the file is instead.
    pub fn redirect(&self) -> Option<&str> {
        matches!(self.status, 301 | 302 | 303 | 307 | 308)
            .then(|| self.header("location"))
            .flatten()
    }

    /// The answer to a question, with its `text`.
    pub fn into_reply(self, text: String) -> Reply {
        Reply::new(self.status, self.headers, text)
    }

    /// What the receiver has to know. Every status that brings no file is a refusal.
    pub fn answer(&self) -> Result<Answer, FetchError> {
        let validator = self.header("etag").map(str::to_owned);
        let (from, total) = match self.status {
            200 => {
                // A file that comes in chunks ends with its last one, whatever length was said before.
                let length = match self.header("transfer-encoding") {
                    None => self.header("content-length").and_then(|n| n.parse().ok()),
                    Some(_) => None,
                };
                (0, length)
            }
            206 => self
                .header("content-range")
                .and_then(range)
                .ok_or_else(|| unreadable("it does not say which part of the file it is"))?,
            // The file is shorter now than what is there already.
            416 => return Err(FetchError::Changed),
            status => return Err(FetchError::Refused(status)),
        };
        Ok(Answer {
            from,
            total,
            validator,
        })
    }
}

/// The start and the whole length of `bytes 4-9/10`. A server that does not know the length says `*`. It was asked for all
/// that is left, so the file ends where this part ends.
fn range(text: &str) -> Option<(u64, Option<u64>)> {
    let (unit, rest) = text.split_once(' ')?;
    let (span, total) = rest.split_once('/')?;
    if !unit.eq_ignore_ascii_case("bytes") {
        return None;
    }
    let (from, last) = span.split_once('-')?;
    let total = match total {
        "*" => last.parse::<u64>().ok()?.checked_add(1)?,
        total => total.parse().ok()?,
    };
    Some((from.parse().ok()?, Some(total)))
}

/// The path and the query that `location` means, seen from the path `base`.
fn seen_from(base: &str, location: &str) -> String {
    let base = base.split('#').next().unwrap_or_default();
    if location.is_empty() || location.starts_with('#') {
        return format!("{base}{location}");
    }
    let base = base.split('?').next().unwrap_or_default();
    if location.starts_with('?') {
        return format!("{base}{location}");
    }
    let end = location.find(['?', '#']).unwrap_or(location.len());
    let (path, query) = location.split_at(end);
    let folder = base.rfind('/').map_or("", |at| &base[..at]);
    let mut parts: Vec<&str> = folder.split('/').skip(1).collect();
    let mut open = false;
    for part in path.split('/') {
        open = matches!(part, "" | "." | "..");
        match part {
            "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    // `a/` and `a/..` are folders, and an empty last part has put its slash there already.
    let slash = if open && !path.ends_with('/') && !parts.is_empty() {
        "/"
    } else {
        ""
    };
    format!("/{}{slash}{query}", parts.join("/"))
}

/// Whether a host is an address and not a name, or the name of this machine. A redirect from the network to one of
/// these leads into the network of the player.
fn is_local(host: &str) -> bool {
    let name = host.rsplit_once(':').map_or(host, |(name, port)| {
        if port.bytes().all(|b| b.is_ascii_digit()) {
            name
        } else {
            host
        }
    });
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    name.starts_with('[')
        // The last part of a name on the network is never a number, and `127.1` is an address too.
        || name.rsplit('.').next().is_some_and(|last| last.starts_with(|c: char| c.is_ascii_digit()))
        || name == "localhost"
        || name.ends_with(".localhost")
}

/// The address that a redirect from `url` leads to.
pub fn next_url(url: &Url, location: &str) -> Result<Url, FetchError> {
    let (scheme, rest) = url.as_str().split_once("://").unwrap_or_default();
    let has_scheme = location.split_once("://").is_some_and(|(scheme, _)| {
        !scheme.is_empty() && scheme.bytes().all(|b| b.is_ascii_alphanumeric())
    });
    let next = if has_scheme {
        location.to_owned()
    } else if location.starts_with("//") {
        format!("{scheme}:{location}")
    } else if location.starts_with('/') {
        format!("{scheme}://{}{location}", url.host())
    } else {
        let base = rest.get(url.host().len()..).unwrap_or_default();
        format!("{scheme}://{}{}", url.host(), seen_from(base, location))
    };
    let refused = || unreadable("it leads to an address that is not allowed");
    let next: Url = next.parse().map_err(|_| refused())?;
    // A server on the network has no business with this machine and its neighbours.
    let same = next.host() == url.host();
    if scheme == "https"
        && (!next.as_str().starts_with("https://") || !same && is_local(next.host()))
    {
        return Err(refused());
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(text: &str) -> Result<Option<Head>, FetchError> {
        Head::read(&mut text.as_bytes())
    }

    fn answer(text: &str) -> Result<Answer, FetchError> {
        head(text).unwrap().unwrap().answer()
    }

    #[test]
    fn a_whole_file_and_a_rest_are_told_apart() {
        let whole = answer("HTTP/2 200 \r\nETag: \"a\"\r\nContent-Length: 10\r\n\r\nbody").unwrap();
        let expected = Answer {
            from: 0,
            total: Some(10),
            validator: Some("\"a\"".to_owned()),
        };
        assert_eq!(whole, expected);
        let early = "HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 206 Partial Content\r\n";
        for (range, total) in [("Bytes 4-9/12", Some(12)), ("bytes 4-9/*", Some(10))] {
            let rest = answer(&format!("{early}content-range: {range}\r\n\r\n")).unwrap();
            assert_eq!((rest.from, rest.total), (4, total));
        }
    }

    #[test]
    fn an_answer_without_a_file_is_refused() {
        for (status, refused) in [(204, true), (403, true), (503, true), (416, false)] {
            let error = answer(&format!("HTTP/1.1 {status} Word\r\n\r\n")).unwrap_err();
            assert_eq!(
                matches!(error, FetchError::Refused(s) if s == status),
                refused
            );
        }
        for bad in ["", "bytes 4-9", "bytes x-9/10", "bytes */10", "4-9/10"] {
            let error = answer(&format!("HTTP/1.1 206 P\r\nContent-Range: {bad}\r\n\r\n"));
            assert!(matches!(error, Err(FetchError::Io(_))), "{bad}");
        }
    }

    #[test]
    fn half_an_answer_is_none_and_nonsense_is_an_error() {
        for half in ["", "HTTP/1.1 200 OK\r\n", "HTTP/1.1 200 OK\r\nETag: \"a"] {
            assert_eq!(head(half).unwrap(), None);
        }
        assert!(head("hello\r\n\r\n").is_err());
        let long = format!("HTTP/1.1 200 OK\r\nA: {}\r\n\r\n", "x".repeat(70_000));
        assert!(head(&long).is_err());
    }

    #[test]
    fn a_redirect_stays_secure_and_never_leads_to_this_machine() {
        let url: Url = "https://example.test/a/b?c".parse().unwrap();
        for (location, next) in [
            (
                "https://cdn.example.test/x y",
                "https://cdn.example.test/x%20y",
            ),
            ("/z?q=1", "https://example.test/z?q=1"),
            ("//other.test/z", "https://other.test/z"),
            ("z?u=../y", "https://example.test/a/z?u=../y"),
            ("../z", "https://example.test/z"),
            ("../../../z/", "https://example.test/z/"),
            ("./x/./y", "https://example.test/a/x/y"),
            ("..", "https://example.test/"),
            (".", "https://example.test/a/"),
            ("?q=2", "https://example.test/a/b?q=2"),
            ("#d", "https://example.test/a/b?c#d"),
            ("", "https://example.test/a/b?c"),
            (
                "z?u=https://x.test",
                "https://example.test/a/z?u=https://x.test",
            ),
        ] {
            assert_eq!(next_url(&url, location).unwrap().as_str(), next);
        }
        for bad in [
            "http://example.test/a",
            "http://127.0.0.1/a",
            "file:///etc/hosts",
            "https://127.0.0.1:8443/a",
            "https://127.1/a",
            "https://192.168.1.1/a",
            "https://0x7f000001/a",
            "https://[::1]:443/a",
            "https://localhost/a",
            "https://a.LOCALHOST.:80/a",
        ] {
            assert!(next_url(&url, bad).is_err(), "{bad}");
        }
    }
}
