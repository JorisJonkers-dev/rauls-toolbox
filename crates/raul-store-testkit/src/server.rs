// SPDX-License-Identifier: GPL-3.0-only

//! A server on this machine that answers what a test says, in the place of a store.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

/// How long a connection may give nothing before the server lets it go.
const PATIENCE: Duration = Duration::from_secs(10);

/// A question that came in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// `GET` or `POST`.
    pub method: String,
    /// The path without what is after the `?`.
    pub path: String,
    /// The headers, one line each.
    pub headers: Vec<String>,
    /// The values after the `?` and in the body, in that order.
    pub values: Vec<(String, String)>,
}

impl Asked {
    /// The first value called `name`, or nothing.
    #[must_use]
    pub fn value(&self, name: &str) -> &str {
        let mut values = self.values.iter();
        let found = values.find(|(other, _)| other == name);
        found.map_or("", |(_, value)| value.as_str())
    }
}

/// What the server answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    /// The status.
    pub status: u16,
    /// Further headers, one line each.
    pub headers: Vec<String>,
    /// The text.
    pub text: String,
}

impl Answered {
    /// An answer with this `status` and `text`.
    #[must_use]
    pub fn new(status: u16, text: impl Into<String>) -> Self {
        Self {
            status,
            headers: Vec::new(),
            text: text.into(),
        }
    }

    /// The same with one more header.
    #[must_use]
    pub fn header(mut self, line: impl Into<String>) -> Self {
        self.headers.push(line.into());
        self
    }
}

/// The server. It ends when it is dropped.
#[derive(Debug)]
pub struct MadeUpServer {
    at: SocketAddr,
    ends: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl MadeUpServer {
    /// Starts one that gives each question to `answer`, one at a time.
    ///
    /// # Panics
    ///
    /// When this machine lets nobody listen.
    #[must_use]
    pub fn start(mut answer: impl FnMut(&Asked) -> Answered + Send + 'static) -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("a free port");
        let at = listener.local_addr().expect("the port");
        let ends = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&ends);
        let thread = std::thread::spawn(move || {
            for stream in listener.incoming() {
                if stop.load(Ordering::SeqCst) {
                    return;
                }
                if let Ok(mut stream) = stream
                    && let Some(asked) = read(&stream)
                {
                    // Whoever asked may have gone.
                    let _ = write(&mut stream, &answer(&asked));
                }
            }
        });
        Self {
            at,
            ends,
            thread: Some(thread),
        }
    }

    /// Its address, without a `/` at the end.
    #[must_use]
    pub fn address(&self) -> String {
        format!("http://{}", self.at)
    }
}

impl Drop for MadeUpServer {
    fn drop(&mut self) {
        self.ends.store(true, Ordering::SeqCst);
        // Wakes the thread, which waits for the next one that asks.
        let _ = TcpStream::connect(self.at);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn read(stream: &TcpStream) -> Option<Asked> {
    stream.set_read_timeout(Some(PATIENCE)).ok()?;
    let mut input = BufReader::new(stream);
    let mut line = || {
        let mut line = String::new();
        input.read_line(&mut line).ok()?;
        Some(line.trim_end().to_owned())
    };
    let first = line()?;
    let mut words = first.split(' ');
    let (method, target) = (words.next()?.to_owned(), words.next()?);
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let (path, mut values) = (path.to_owned(), values_of(query));
    let mut headers = Vec::new();
    loop {
        let header = line()?;
        if header.is_empty() {
            break;
        }
        headers.push(header);
    }
    let length = headers.iter().find_map(|header| {
        let (name, value) = header.split_once(':')?;
        let is_length = name.eq_ignore_ascii_case("content-length");
        is_length.then(|| value.trim().parse::<usize>().ok())?
    });
    let mut body = vec![0; length.unwrap_or(0)];
    input.read_exact(&mut body).ok()?;
    values.extend(values_of(&String::from_utf8_lossy(&body)));
    Some(Asked {
        method,
        path,
        headers,
        values,
    })
}

fn write(stream: &mut TcpStream, answered: &Answered) -> std::io::Result<()> {
    let text = &answered.text;
    write!(
        stream,
        "HTTP/1.1 {} Made-up\r\nContent-Length: {}\r\nConnection: close\r\n",
        answered.status,
        text.len()
    )?;
    for header in &answered.headers {
        write!(stream, "{header}\r\n")?;
    }
    write!(stream, "\r\n{text}")?;
    stream.flush()
}

/// The values in `form`, such as `a=1&b=x%20y`.
fn values_of(form: &str) -> Vec<(String, String)> {
    let pairs = form.split('&').filter(|pair| !pair.is_empty());
    pairs
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (plain(name), plain(value))
        })
        .collect()
}

fn plain(escaped: &str) -> String {
    let mut bytes = Vec::new();
    let mut rest = escaped.as_bytes();
    while let [first, after @ ..] = rest {
        let byte = |digits: &[u8]| u8::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok();
        let escape = after.get(..2).filter(|_| *first == b'%').and_then(byte);
        rest = if escape.is_some() { &after[2..] } else { after };
        bytes.push(escape.unwrap_or(*first));
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_is_read_back() {
        let values = values_of("a=1&b%20c=x%20y%26z%3D%C3%A9&d=&e=5%");
        let own = |name: &str, value: &str| (name.to_owned(), value.to_owned());
        let wanted = [
            own("a", "1"),
            own("b c", "x y&z=\u{e9}"),
            own("d", ""),
            own("e", "5%"),
        ];
        assert_eq!(values, wanted);
    }
}
