// SPDX-License-Identifier: GPL-3.0-only

//! Starts curl, and ends it when the job is cancelled.

use std::ffi::OsStr;
use std::fmt::Write as _;
use std::io::{self, BufReader, Read as _, Write as _};
use std::process::{Child, ChildStdout, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread::{self, Thread};
use std::time::Duration;

use nvbase_fetch::{Body, FetchError, Header, ResumePoint, Url};
use nvbase_jobs::CancelToken;
use nvbase_process::CommandLine;

/// How often a running download looks whether it was cancelled.
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// The variables that curl gets: where programs and system files are, the proxy, and the certificates. A key in any
/// other variable is none of its business.
const ENV: [&str; 15] = [
    "PATH",
    "SystemRoot",
    "TEMP",
    "TMP",
    "HTTPS_PROXY",
    "https_proxy",
    "ALL_PROXY",
    "all_proxy",
    "NO_PROXY",
    "no_proxy",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "CURL_CA_BUNDLE",
    "LANG",
    "LC_ALL",
];

/// What does not depend on the request. `--disable` has to come first: it leaves out the settings file of the user.
const ARGS: [&str; 20] = [
    "--disable",
    "--silent",
    // This option came with curl 7.67, so an older one refuses to start. It would not understand the next.
    "--no-progress-meter",
    // How long the file was, on standard error. Lines that a server sends after the file are in the output too, and
    // only this tells them from the file.
    "--write-out",
    "%{stderr}%{size_download}",
    "--include",
    "--suppress-connect-headers",
    "--globoff",
    "--path-as-is",
    "--max-redirs",
    "0",
    "--connect-timeout",
    "30",
    // Less than a byte per second for a minute is a connection that is gone.
    "--speed-limit",
    "1",
    "--speed-time",
    "60",
    "--no-buffer",
    "--config",
    "-",
];

/// The rest, as lines for the standard input of curl. The types of the address and of the headers allow no line break;
/// those of a body are written the way curl reads them.
pub fn config(
    url: &Url,
    headers: &[Header],
    resume: Option<&ResumePoint>,
    body: Option<&Body>,
) -> String {
    let mut lines = String::new();
    let mut line = |key: &str, value: &str| {
        let value = value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\t', "\\t")
            .replace('\n', "\\n")
            .replace('\r', "\\r");
        let _ = writeln!(lines, "{key} = \"{value}\"");
    };
    line("url", url.as_str());
    if url.as_str().starts_with("https://") {
        line("proto", "=https");
    } else {
        // Only this machine is asked without encryption, and no proxy can reach it.
        line("proto", "=http");
        line("noproxy", "*");
    }
    for header in headers {
        // Without a value curl would leave the header out.
        let end = if header.value().is_empty() { ";" } else { ": " };
        line(
            "header",
            &format!("{}{end}{}", header.name(), header.value()),
        );
    }
    if let Some(point) = resume {
        line("header", &format!("Range: bytes={}-", point.bytes()));
        line("header", &format!("If-Range: {}", point.validator()));
    }
    if let Some(body) = body {
        // `data` would read a file when the text starts with `@`.
        line("data-raw", body.text());
    }
    lines
}

/// Ends curl and the thread that looks for a cancel, also after a panic. What has ended already stays as it is.
struct Over<'a>(&'a Mutex<Child>, &'a AtomicBool, Thread);

impl Drop for Over<'_> {
    fn drop(&mut self) {
        kill(self.0);
        let _ = self.0.lock().unwrap_or_else(PoisonError::into_inner).wait();
        self.1.store(true, Ordering::Release);
        self.2.unpark();
    }
}

fn kill(child: &Mutex<Child>) {
    // It fails when the program has ended already.
    let _ = child.lock().unwrap_or_else(PoisonError::into_inner).kill();
}

/// How curl ended.
pub struct Ended {
    /// The exit code. It is missing when a signal ended the program.
    pub code: Option<i32>,
    /// How many bytes the file had.
    pub bytes: Option<u64>,
}

/// Runs curl with `config` and lets `read` have its output. Gives what `read` gave and how curl ended. `is_whole` says
/// whether `read` came to the end of the output for that.
pub fn curl<T>(
    program: &OsStr,
    config: &str,
    cancel: &CancelToken,
    is_whole: impl FnOnce(&T) -> bool,
    read: impl FnOnce(&mut BufReader<ChildStdout>) -> Result<Option<T>, FetchError>,
) -> Result<(Option<T>, Ended), FetchError> {
    let line = ARGS
        .iter()
        .fold(CommandLine::new(program), CommandLine::arg);
    let mut command = line.to_command();
    command.env_clear();
    for name in ENV {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            let program = program.to_string_lossy();
            io::Error::new(
                error.kind(),
                format!("`{program}` cannot be started: {error}"),
            )
        })?;
    let stdin = child.stdin.take();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let child = Mutex::new(child);
    let over = AtomicBool::new(false);
    thread::scope(|scope| {
        let watcher = scope.spawn(|| {
            while !over.load(Ordering::Acquire) {
                if cancel.is_cancelled() {
                    kill(&child);
                    return;
                }
                thread::park_timeout(LOOK_EVERY);
            }
        });
        let over = Over(&child, &over, watcher.thread().clone());
        let result = match (stdin, stdout) {
            (Some(mut stdin), Some(stdout)) => {
                // When curl has ended already, its exit code says more than the pipe.
                let _ = stdin.write_all(config.as_bytes());
                drop(stdin);
                read(&mut BufReader::new(stdout))
            }
            _ => Err(io::Error::other("curl has no input or output").into()),
        };
        // Unless the output was read to its end, curl may still wait for more, and nobody wants it.
        let ends_itself = match &result {
            Ok(None) => true,
            Ok(Some(read)) => is_whole(read),
            Err(_) => false,
        };
        if !ends_itself {
            kill(&child);
        }
        let status = child
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .wait()?;
        drop(over);
        // The number is the last word there. Curl has ended, so this does not wait.
        let mut said = Vec::new();
        if let Some(mut stderr) = stderr {
            stderr.read_to_end(&mut said)?;
        }
        let said = String::from_utf8_lossy(&said);
        let ended = Ended {
            code: status.code(),
            bytes: said.split_whitespace().last().and_then(|n| n.parse().ok()),
        };
        Ok((result?, ended))
    })
}

/// Why there was no answer at all.
pub fn no_answer(code: Option<i32>) -> FetchError {
    let why = match code {
        Some(1 | 8) => {
            return FetchError::Io(io::Error::new(
                io::ErrorKind::InvalidData,
                "the answer of the server cannot be read: it is not HTTP",
            ));
        }
        Some(2) => {
            return FetchError::Io(io::Error::new(
                io::ErrorKind::Unsupported,
                "curl is too old; version 7.67 or newer is needed",
            ));
        }
        Some(5) => "the name of the proxy could not be looked up",
        Some(6) => "its name could not be looked up, so the computer may be offline",
        Some(7) => "it does not answer, or the computer is offline",
        Some(28) => "it took too long",
        Some(35 | 51 | 53 | 54 | 58 | 59 | 60 | 66 | 77 | 80 | 82 | 83 | 90 | 91) => {
            "no secure connection could be made"
        }
        Some(code) => {
            return FetchError::Offline(format!("the connection failed (curl code {code})"));
        }
        None => "curl was ended",
    };
    FetchError::Offline(why.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_to_curl_is_quoted_and_nothing_secret_is_an_argument() {
        let url = "https://example.test/a?key=s3cret".parse().unwrap();
        let headers = [
            Header::new("apikey", r#"a"b\c"#).unwrap(),
            Header::new("X-Empty", "").unwrap(),
        ];
        let resume = ResumePoint::new(4, "\"one\"");
        assert_eq!(
            config(&url, &headers, resume.as_ref(), None),
            "url = \"https://example.test/a?key=s3cret\"\n\
             proto = \"=https\"\n\
             header = \"apikey: a\\\"b\\\\c\"\n\
             header = \"X-Empty;\"\n\
             header = \"Range: bytes=4-\"\n\
             header = \"If-Range: \\\"one\\\"\"\n"
        );
        assert_eq!(ARGS[0], "--disable");
        let body = Body::new("@{\"a\\b\":\r\n\t1}").unwrap();
        let config = config(&url, &[], None, Some(&body));
        assert_eq!(
            config.lines().last(),
            Some(r#"data-raw = "@{\"a\\b\":\r\n\t1}""#)
        );
    }
}
