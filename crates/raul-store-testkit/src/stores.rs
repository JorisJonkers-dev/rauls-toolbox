// SPDX-License-Identifier: GPL-3.0-only

//! Both made-up stores with a place for what is kept, as a program has the real ones.

use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};

use nvbase_files::OsFs;
use nvbase_keys::{FileStore, KeyStore};
use nvbase_time::Clock;
use nvplay_contract::game::Game;
use raul_store::Store;

use crate::MadeUpStore;

/// Both stores, a place for their sessions and a clock that only [`MadeUpStores::later`] moves. A session is kept as `raul`
/// keeps one without a keyring: in a file beside the settings.
#[derive(Debug)]
pub struct MadeUpStores {
    /// The one that calls itself Steam.
    pub steam: MadeUpStore,
    /// The one that calls itself GOG.
    pub gog: MadeUpStore,
    steam_session: FileStore<OsFs>,
    gog_session: FileStore<OsFs>,
    salt: FileStore<OsFs>,
    clock: Set,
}

/// A clock that stands still.
#[derive(Debug)]
struct Set(AtomicI64);

impl Clock for Set {
    fn now_secs(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

impl MadeUpStores {
    /// The time at the beginning: 2027-01-15, 08:00:00 in UTC.
    pub const START: i64 = 1_800_000_000;

    /// Two stores whose account owns `owned`, and which keep what they need in the folder `settings`.
    #[must_use]
    pub fn new(settings: &Path, owned: &[Game]) -> Self {
        let file = |name| FileStore::at(OsFs, settings.join(name));
        Self {
            steam: MadeUpStore::new(Store::Steam, owned),
            gog: MadeUpStore::new(Store::Gog, owned),
            steam_session: file("steam-session"),
            gog_session: file("gog-session"),
            salt: file("account-salt"),
            clock: Set(AtomicI64::new(Self::START)),
        }
    }

    /// The one that calls itself `store`.
    #[must_use]
    pub fn store(&self, store: Store) -> &MadeUpStore {
        match store {
            Store::Steam => &self.steam,
            Store::Gog => &self.gog,
        }
    }

    /// Where the session with `store` is.
    #[must_use]
    pub fn session(&self, store: Store) -> &dyn KeyStore {
        match store {
            Store::Steam => &self.steam_session,
            Store::Gog => &self.gog_session,
        }
    }

    /// Where the number of the machine is.
    #[must_use]
    pub fn salt(&self) -> &dyn KeyStore {
        &self.salt
    }

    /// The clock.
    #[must_use]
    pub fn clock(&self) -> &dyn Clock {
        &self.clock
    }

    /// `days` pass. A number below 0 sets the clock back.
    pub fn later(&self, days: i64) {
        self.clock
            .0
            .fetch_add(days * 24 * 60 * 60, Ordering::SeqCst);
    }
}
