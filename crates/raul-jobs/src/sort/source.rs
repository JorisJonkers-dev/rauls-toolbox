// SPDX-License-Identifier: GPL-3.0-only

//! Where the rules of a sort come from: the file a person names, or the masterlist that this Raul pins for the game.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_fetch::Fetcher;
use nvbase_jobs::{Event, Failure, ProgressSink};
use nvbase_time::{Clock, SystemClock};
use nvmod_instance::Game;
use raul_core::pinned::{MasterlistPin, PinnedError};
use raul_core::sort_rules;

use crate::env::Env;
use crate::seams::Fetches;

/// The pinned masterlist, what fetches it, and where the record of its last update is.
#[derive(Clone)]
pub(crate) struct Source {
    /// Which masterlist, and the store of the files that Raul pins.
    pub pin: MasterlistPin,
    /// Fetches it. None in a program that must not fetch.
    pub fetcher: Option<Arc<dyn Fetches>>,
    /// The data folder of Raul, which holds the record.
    pub data: Option<PathBuf>,
    /// The time of an update.
    pub clock: Arc<dyn Clock + Send + Sync>,
}

/// The failure that `error` is, with the same words.
pub(crate) fn fail(error: &PinnedError) -> Failure {
    let text = error.to_string();
    match error {
        PinnedError::Refused(_) => Failure::refused(text),
        PinnedError::Verification(_) => Failure::corrupt(text),
        PinnedError::Failed(_) => Failure::failed(text),
    }
}

impl Source {
    /// What `env` says of it.
    pub fn of(env: &Env) -> Self {
        Self {
            pin: MasterlistPin {
                store: env.tools.clone(),
                ..MasterlistPin::default()
            },
            fetcher: env.fetcher.clone(),
            data: env.data.clone(),
            clock: Arc::new(SystemClock),
        }
    }

    /// The same for the rules of `game`.
    pub fn for_game(&self, game: Game) -> Self {
        let mut source = self.clone();
        source.pin.game = game;
        source
    }

    /// What fetches a file.
    pub fn fetcher(&self) -> Result<&dyn Fetcher, Failure> {
        match self.fetcher.as_deref() {
            Some(fetcher) => Ok(fetcher),
            None => Err(Failure::refused("this program downloads nothing")),
        }
    }

    /// The time now, in seconds since the Unix epoch.
    pub fn now(&self) -> u64 {
        u64::try_from(self.clock.now_secs()).unwrap_or(0)
    }

    /// The data folder of Raul.
    pub fn data(&self) -> Result<&Path, Failure> {
        self.data
            .as_deref()
            .ok_or_else(|| Failure::refused("the data folder of Raul cannot be found"))
    }

    /// The version of the masterlist `file`, when it is the one that this Raul pins.
    pub fn version_of(&self, file: &Path) -> Option<String> {
        let pinned = sort_rules::pinned(&self.pin).ok()?;
        (pinned.file.as_deref() == Some(file)).then_some(pinned.version)
    }

    /// The masterlist that a sort uses: `given`, or the pinned one. The confirmations of the Instance in `root` count
    /// for the pinned one. With an older one, used because the fetch failed, comes a line that says so; `progress` gets it too.
    pub fn masterlist(
        &self,
        given: Option<&Path>,
        root: &Path,
        progress: &mut dyn ProgressSink,
    ) -> Result<(PathBuf, Option<String>), Failure> {
        if let Some(file) = given {
            return Ok((file.to_path_buf(), None));
        }
        progress.report(&Event::new("sort.rules.fetching", 0, 0));
        let found = sort_rules::for_sort(None, root, &self.pin, self.fetcher()?);
        // `sort rules update` would do the same fetch again, so it is not named as something that helps.
        let found = found.map_err(|error| fail(&error))?;
        if let Some(note) = &found.fallback_note {
            progress.report(&Event::new(note.clone(), 0, 0));
        }
        Ok((found.file, found.fallback_note))
    }
}
