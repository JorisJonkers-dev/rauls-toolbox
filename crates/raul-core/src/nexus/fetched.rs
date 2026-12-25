// SPDX-License-Identifier: GPL-3.0-only
//! A [`Transport`] over the [`Fetcher`] that the program hands in, for the requests that only read.
//!
//! A [`Fetcher`] gives a file and no headers, so an answer has none here, and [`super::RateLimit`] stays unknown. It
//! sends no body either: the collections of Nexus are asked for with a `POST` and need another transport.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use nvbase_fetch::{BadHeader, BadUrl, FetchError, FetchRequest, Fetcher, Header, TempFile};
use nvbase_jobs::{CancelToken, NoProgress};

use super::client::{Request, Response, Transport, TransportError};

/// The largest answer accepted, in bytes.
pub const MAX_BYTES: u64 = 8 * 1024 * 1024;

/// The [`Fetcher`] of the program as a [`Transport`]. A stop of the current run ends a request.
pub struct FetchedTransport<'a> {
    fetcher: &'a dyn Fetcher,
}

impl<'a> FetchedTransport<'a> {
    /// Asks through `fetcher`.
    #[must_use]
    pub fn new(fetcher: &'a dyn Fetcher) -> Self {
        Self { fetcher }
    }
}

#[cfg(unix)]
fn for_one_person() -> std::fs::DirBuilder {
    let mut folder = std::fs::DirBuilder::new();
    std::os::unix::fs::DirBuilderExt::mode(&mut folder, 0o700);
    folder
}

/// The temporary folder of Windows belongs to the person already.
#[cfg(not(unix))]
fn for_one_person() -> std::fs::DirBuilder {
    std::fs::DirBuilder::new()
}

/// A folder that only the person can look into, which goes with what is in it: Nexus answers with the key and the
/// e-mail address of the account.
struct PrivateFolder(PathBuf);

impl PrivateFolder {
    fn new() -> std::io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("raul-nexus-{}-{next}", std::process::id()));
        let folder = for_one_person();
        // A folder that is there already is somebody else's, or is left from a run that was killed.
        if let Err(error) = folder.create(&path) {
            if error.kind() != std::io::ErrorKind::AlreadyExists {
                return Err(error);
            }
            std::fs::remove_dir_all(&path)?;
            folder.create(&path)?;
        }
        Ok(Self(path))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for PrivateFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Transport for FetchedTransport<'_> {
    fn send(&self, request: &Request) -> Result<Response, TransportError> {
        if request.body.is_some() {
            return Err(TransportError(
                "a request with a body cannot be sent this way".to_owned(),
            ));
        }
        let url = request
            .url
            .parse()
            .map_err(|error: BadUrl| TransportError(error.to_string()))?;
        let mut asked = FetchRequest::new(url, MAX_BYTES);
        for header in &request.headers {
            asked.headers.push(
                Header::new(&header.name, &header.value)
                    .map_err(|error: BadHeader| TransportError(error.to_string()))?,
            );
        }
        let kept = |error: std::io::Error| {
            TransportError(format!("the answer cannot be kept for a moment: {error}"))
        };
        let folder = PrivateFolder::new().map_err(kept)?;
        let mut into = TempFile::create(&folder.path().join("answer")).map_err(kept)?;
        let answer = |status, body| Response {
            status,
            headers: Vec::new(),
            body,
        };
        match self
            .fetcher
            .fetch(&asked, &mut into, &mut NoProgress, &CancelToken::current())
        {
            Ok(_) => std::fs::read_to_string(into.path())
                .map(|body| answer(200, body))
                .map_err(kept),
            Err(FetchError::Refused(status)) => Ok(answer(status, String::new())),
            Err(error) => Err(TransportError(error.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use nvbase_fetch::{ScriptedFetcher, Step};

    use super::*;
    use crate::nexus::{NexusApi, NexusClient, NexusError, Secret};

    const KEY: &str = "made-up-key-0123";
    const WHO: &str = r#"{"user_id":3,"name":"Made Up","key":"made-up-key-0123","email":"a@example.invalid","is_premium":true}"#;

    fn ask(script: &ScriptedFetcher) -> Result<crate::nexus::Validated, NexusError> {
        NexusClient::new(
            FetchedTransport::new(script),
            Secret::new(KEY).unwrap(),
            "1",
        )
        .validate()
    }

    #[test]
    fn the_client_asks_through_the_fetcher_with_the_key_in_a_header_that_does_not_print() {
        let script = ScriptedFetcher::new([Step::file(WHO)]);
        let who = ask(&script).unwrap();
        assert!(who.name == "Made Up" && who.is_premium);
        let asked = script.asked();
        assert!(asked[0].url.as_str().ends_with("/users/validate.json"));
        let key = asked[0].headers.iter().find(|h| h.name() == "apikey");
        assert_eq!(key.unwrap().value(), KEY);
        assert!(!format!("{asked:?}").contains(KEY));
    }

    #[test]
    fn a_status_is_an_answer_and_no_connection_is_an_error() {
        let refused = ScriptedFetcher::new([Step::Fails(FetchError::Refused(401))]);
        assert_eq!(ask(&refused).unwrap_err(), NexusError::Unauthorized);
        let offline = ScriptedFetcher::new([Step::Fails(FetchError::Offline("no route".into()))]);
        let why = ask(&offline).unwrap_err().to_string();
        assert!(why.contains("no route") && !why.contains(KEY), "{why}");
    }

    #[test]
    fn a_request_with_a_body_is_not_sent() {
        let script = ScriptedFetcher::default();
        let request = Request {
            url: "https://example.invalid/".to_owned(),
            headers: Vec::new(),
            body: Some("{}".to_owned()),
        };
        assert!(FetchedTransport::new(&script).send(&request).is_err());
        assert_eq!(script.asked().len(), 0);
    }

    #[test]
    fn the_folder_of_an_answer_is_private_and_goes() {
        let folder = PrivateFolder::new().unwrap();
        let path = folder.path().to_owned();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o077, 0);
        }
        drop(folder);
        assert!(!path.exists());
    }
}
