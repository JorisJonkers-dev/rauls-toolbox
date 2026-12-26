// SPDX-License-Identifier: GPL-3.0-only

//! Signing in, checking again and signing out.

use std::fmt;

use nvbase_digest::Sha256;
use nvbase_jobs::CancelToken;
use nvbase_keys::{KeyError, KeyStore, Secret};
use nvbase_time::Clock;
use nvplay_contract::game::Game;
use nvplay_ownership::{Ownership, OwnershipRecord, Store};

use crate::{GameStore, Player, Private, Records, Session, StoreError, Way};

/// Where somebody signs in to one store: that store, and where everything is kept that comes of it.
pub struct Desk<'a, R> {
    /// The store.
    pub store: &'a dyn GameStore,
    /// Where the secret of the session with this store is kept.
    pub session: &'a dyn KeyStore,
    /// Where the number is kept that makes a hash of this machine out of the number of an account.
    pub salt: &'a dyn KeyStore,
    /// The records of every store.
    pub records: &'a R,
    /// The folders with the data files of the games that Raul knows, by their identity.
    pub folders: &'a [String],
    /// The clock.
    pub clock: &'a dyn Clock,
}

/// What a check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// The games that the account owns.
    pub games: Vec<Game>,
    /// When the check was made, in seconds since the Unix epoch.
    pub checked_at: u64,
    /// For how many folders it was written down.
    pub folders: usize,
}

/// What came of a sign-out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedOut {
    /// Whether somebody was signed in.
    pub was_signed_in: bool,
    /// Whether the store knows that the session is over. It is not kept here in any case.
    pub told: bool,
}

impl<R> fmt::Debug for Desk<'_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Desk({:?})", self.store.store())
    }
}

fn not_kept(what: &str, error: &KeyError) -> StoreError {
    StoreError::NotKept(format!("{what}: {error}"))
}

impl<R: Records> Desk<'_, R> {
    /// Signs `player` in and checks what the account owns. The session is kept before the store is asked for the games, so
    /// that a lost connection does not cost the player the sign-in. When it is stopped, what was there before is there again.
    /// What another account owned at an earlier check goes with its session, also when this one could not be checked. The store
    /// ends the session that was kept until now, because nobody has it afterwards.
    ///
    /// # Errors
    ///
    /// Returns a [`StoreError`] when nobody is signed in, or somebody is and nothing could be checked or saved.
    pub fn sign_in(
        &self,
        way: Way,
        player: &mut dyn Player,
        cancel: &CancelToken,
    ) -> Result<Checked, StoreError> {
        let session = self.store.sign_in(way, player, cancel)?;
        self.records.alone(cancel, || {
            let before = self.kept().ok().flatten();
            self.keep(&session.keep)?;
            let checked = self.check(&session, cancel);
            match (&checked, &before) {
                (Err(StoreError::Stopped), Some(before)) => self.keep(before)?,
                (Err(StoreError::Stopped), None) => self.forget_session()?,
                (Err(_), _) => self.forget_others(&session)?,
                (Ok(_), _) => {}
            }
            let is_replaced = !matches!(checked, Err(StoreError::Stopped));
            if let Some(before) = before.filter(|before| is_replaced && *before != session.keep) {
                // The new sign-in counts, whatever comes of this.
                let _ = self.store.sign_out(&before, cancel);
            }
            checked
        })
    }

    /// Checks again with the session that is kept, and asks nobody.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::SignInAgain`] when no session is kept or the store ended it. An earlier check then still
    /// counts for as long as it does.
    pub fn renew(&self, cancel: &CancelToken) -> Result<Checked, StoreError> {
        self.records.alone(cancel, || {
            let kept = self.kept()?.ok_or(StoreError::SignInAgain)?;
            match self.store.renew(&kept, cancel) {
                Ok(session) => {
                    // Before anything else: the store may already refuse the secret that was kept until now.
                    self.keep(&session.keep)?;
                    self.check(&session, cancel)
                }
                Err(StoreError::SignInAgain) => {
                    self.forget_session()?;
                    Err(StoreError::SignInAgain)
                }
                Err(error) => Err(error),
            }
        })
    }

    /// Signs out: the session and the records of this store go. That they are gone here does not wait for the store.
    ///
    /// # Errors
    ///
    /// Returns a [`StoreError`] when something of it is still here.
    pub fn sign_out(&self, cancel: &CancelToken) -> Result<SignedOut, StoreError> {
        self.records.alone(cancel, || {
            // A session that cannot be read goes as well. The store does not hear of it then.
            let kept = self.kept();
            let was_signed_in = !matches!(kept, Ok(None));
            let kept = kept.ok().flatten();
            let told = kept
                .as_ref()
                .is_some_and(|kept| matches!(self.store.sign_out(kept, cancel), Ok(true)));
            self.forget_session()?;
            let mut ownership = self.records.read().unwrap_or_default();
            ownership.forget(self.store.store());
            self.records.write(&ownership)?;
            Ok(SignedOut {
                was_signed_in,
                told,
            })
        })
    }

    fn kept(&self) -> Result<Option<Secret>, StoreError> {
        let kept = self.session.get();
        kept.map_err(|error| not_kept("the session that is kept cannot be read", &error))
    }

    fn keep(&self, secret: &Secret) -> Result<(), StoreError> {
        let kept = self.session.set(secret);
        kept.map_err(|error| not_kept("the session cannot be kept", &error))
    }

    fn forget_session(&self) -> Result<(), StoreError> {
        let gone = self.session.clear();
        gone.map_err(|error| not_kept("the session cannot be removed", &error))
    }

    /// Forgets what other accounts than the one of `session` owned in this store.
    fn forget_others(&self, session: &Session) -> Result<(), StoreError> {
        let store = self.store.store();
        let mut ownership = self.records.read()?;
        let all = ownership.records.len();
        let hash = hashed(store, &session.account, &self.salt()?);
        let records = &mut ownership.records;
        records.retain(|record| record.store != store || record.account_hash == hash);
        if ownership.records.len() == all {
            return Ok(());
        }
        self.records.write(&ownership)
    }

    /// Asks what the account of `session` owns and writes that down.
    fn check(&self, session: &Session, cancel: &CancelToken) -> Result<Checked, StoreError> {
        let mut games = self.store.owned(session, cancel)?;
        games.sort_unstable();
        games.dedup();
        let store = self.store.store();
        let now = u64::try_from(self.clock.now_secs()).unwrap_or(0);
        let hash = hashed(store, &session.account, &self.salt()?);
        let mut ownership = self.records.read().unwrap_or_default();
        let folders = self.folders_of(&ownership, store, &hash);
        let record = |folder: &String| OwnershipRecord {
            store,
            account_hash: hash.clone(),
            checked_at: now,
            data_folder_id: folder.clone(),
            games: games.clone(),
        };
        let records: Vec<_> = if games.is_empty() {
            Vec::new()
        } else {
            folders.iter().map(record).collect()
        };
        let folders = records.len();
        ownership.checked(store, now, records);
        self.records.write(&ownership)?;
        Ok(Checked {
            games,
            checked_at: now,
            folders,
        })
    }

    /// The folders that a check of the account `hash` is written down for: the ones that Raul knows now, and the ones of
    /// its earlier check. A disk that is not plugged in today is not a reason to lose its record.
    fn folders_of(&self, ownership: &Ownership, store: Store, hash: &str) -> Vec<String> {
        let earlier = ownership.records.iter();
        let earlier = earlier.filter(|record| record.store == store && record.account_hash == hash);
        let mut folders = self.folders.to_vec();
        folders.extend(earlier.map(|record| record.data_folder_id.clone()));
        folders.sort_unstable();
        folders.dedup();
        folders
    }

    /// The number of this machine, which is made up when there is none.
    fn salt(&self) -> Result<Secret, StoreError> {
        if let Ok(Some(salt)) = self.salt.get() {
            return Ok(salt);
        }
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes).map_err(|error| {
            StoreError::NotKept(format!("this system gives no random number: {error}"))
        })?;
        let text = Sha256::of(&bytes).to_hex();
        let salt = Secret::new(&text)
            .map_err(|error| not_kept("the number of this machine cannot be used", &error))?;
        self.salt
            .set(&salt)
            .map_err(|error| not_kept("the number of this machine cannot be kept", &error))?;
        Ok(salt)
    }
}

/// The number of an account as a record has it.
fn hashed(store: Store, account: &Private, salt: &Secret) -> String {
    let text = format!("{}\n{store:?}\n{}", salt.expose(), account.expose());
    format!("sha256:{}", Sha256::of(text.as_bytes()).to_hex())
}
