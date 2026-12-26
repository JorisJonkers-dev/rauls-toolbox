// SPDX-License-Identifier: GPL-3.0-only

//! The made-up store.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use nvbase_jobs::CancelToken;
use nvbase_keys::Secret;
use nvplay_contract::game::Game;
use raul_store::{Answer, GameStore, Player, Private, Session, Step, Store, StoreError, Way};

use crate::{ACCESS, ACCOUNT, ADDRESS, CODE, KEPT, NAME, PASSWORD, PASTED};

/// How long somebody has for an answer. It passes only when nobody types.
const PATIENCE: Duration = Duration::from_secs(5);

/// A store with one account. It asks what its namesake asks: Steam shows a QR code, or takes a name, a password and a code;
/// GOG has a page. Each check without the player gives a new secret to keep and takes the one before it no more.
#[derive(Debug)]
pub struct MadeUpStore {
    store: Store,
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    account: Option<Private>,
    owned: Vec<Game>,
    /// The number of the last session that was given out. The one of now is that one while it is `open`.
    session: u32,
    open: bool,
    /// The secrets with which somebody signed out.
    ended: Vec<String>,
    /// What the next question ends with.
    trouble: Option<StoreError>,
}

impl MadeUpStore {
    /// One that calls itself `store`, whose account owns `owned`.
    #[must_use]
    pub fn new(store: Store, owned: &[Game]) -> Self {
        let state = State {
            account: Some(Private::new(ACCOUNT)),
            owned: owned.to_vec(),
            ..State::default()
        };
        Self {
            store,
            state: Mutex::new(state),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// From now on the account owns `owned`.
    pub fn owns(&self, owned: &[Game]) {
        owned.clone_into(&mut self.state().owned);
    }

    /// Whoever signs in next has the account number `account`.
    pub fn account(&self, account: &str) {
        self.state().account = Some(Private::new(account));
    }

    /// The next question ends with `trouble`.
    pub fn fails(&self, trouble: StoreError) {
        self.state().trouble = Some(trouble);
    }

    /// The store ends the session, as it does when the player changes the password.
    pub fn ends_the_session(&self) {
        self.state().open = false;
    }

    /// Whether a session is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.state().open
    }

    /// Whether somebody signed out with `kept`.
    #[must_use]
    pub fn has_ended(&self, kept: &Secret) -> bool {
        self.state()
            .ended
            .iter()
            .any(|ended| ended == kept.expose())
    }

    /// Fails when [`MadeUpStore::fails`] said so.
    fn trouble(&self) -> Result<(), StoreError> {
        self.state().trouble.take().map_or(Ok(()), Err)
    }

    fn session(&self) -> Result<Session, StoreError> {
        let mut state = self.state();
        state.session += 1;
        state.open = true;
        let kept = format!("{KEPT}{}", state.session);
        Ok(Session {
            account: state.account.clone().ok_or(StoreError::SignInAgain)?,
            access: Private::new(format!("{ACCESS}{}", state.session)),
            keep: Secret::new(&kept).map_err(|_| StoreError::SignInAgain)?,
        })
    }

    fn is_mine(&self, kept: &Secret) -> bool {
        let state = self.state();
        state.open && kept.expose() == format!("{KEPT}{}", state.session)
    }
}

/// Waits until `right` is typed. Two wrong answers are forgiven.
fn typed(player: &mut dyn Player, right: &str) -> Result<(), StoreError> {
    for left in [true, true, false] {
        match player.typed(PATIENCE) {
            Answer::Typed(typed) if typed.trimmed() == right => return Ok(()),
            Answer::Typed(_) if left => player.show(&Step::Again),
            Answer::Typed(_) => {}
            Answer::NotYet | Answer::Nobody => return Err(StoreError::TimeOver),
        }
    }
    Err(StoreError::WrongAnswer)
}

impl GameStore for MadeUpStore {
    fn store(&self) -> Store {
        self.store
    }

    fn sign_in(
        &self,
        way: Way,
        player: &mut dyn Player,
        cancel: &CancelToken,
    ) -> Result<Session, StoreError> {
        self.trouble()?;
        let address = format!("{ADDRESS}{:?}", self.store);
        match (self.store, way) {
            (Store::Gog, Way::Password) => return Err(StoreError::NoPassword),
            (Store::Gog, Way::Usual) => {
                player.show(&Step::Open { address });
                typed(player, PASTED)?;
            }
            (Store::Steam, Way::Usual) => {
                player.show(&Step::Scan { address });
                player.wait(Duration::from_millis(1));
            }
            (Store::Steam, Way::Password) => {
                let mut asked = |step: Step| {
                    player.show(&step);
                    match player.typed(PATIENCE) {
                        Answer::Typed(typed) => Ok(typed),
                        Answer::NotYet | Answer::Nobody => Err(StoreError::TimeOver),
                    }
                };
                let (name, password) = (asked(Step::Name)?, asked(Step::Password)?);
                if (name.trimmed(), password.expose()) != (NAME, PASSWORD) {
                    return Err(StoreError::WrongPassword);
                }
                player.show(&Step::CodeOfApp { or_approve: true });
                typed(player, CODE)?;
            }
        }
        if cancel.is_cancelled() {
            return Err(StoreError::Stopped);
        }
        self.session()
    }

    fn renew(&self, kept: &Secret, _cancel: &CancelToken) -> Result<Session, StoreError> {
        self.trouble()?;
        if self.is_mine(kept) {
            self.session()
        } else {
            Err(StoreError::SignInAgain)
        }
    }

    fn owned(&self, session: &Session, _cancel: &CancelToken) -> Result<Vec<Game>, StoreError> {
        self.trouble()?;
        if self.is_mine(&session.keep) {
            Ok(self.state().owned.clone())
        } else {
            Err(StoreError::SignInAgain)
        }
    }

    fn sign_out(&self, kept: &Secret, _cancel: &CancelToken) -> Result<bool, StoreError> {
        self.trouble()?;
        if self.is_mine(kept) {
            self.state().open = false;
        }
        self.state().ended.push(kept.expose().to_owned());
        Ok(self.store == Store::Steam)
    }
}
