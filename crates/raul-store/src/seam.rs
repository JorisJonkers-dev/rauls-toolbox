// SPDX-License-Identifier: GPL-3.0-only

//! What a store does for Raul, and whom it asks while somebody signs in.

use std::fmt::Debug;
use std::time::Duration;

use nvbase_jobs::CancelToken;
use nvbase_keys::Secret;
use nvplay_contract::game::Game;
use nvplay_ownership::Store;

use crate::{Private, StoreError};

/// The name of `store` as players know it.
#[must_use]
pub const fn name(store: Store) -> &'static str {
    match store {
        Store::Steam => "Steam",
        Store::Gog => "GOG",
    }
}

/// How somebody signs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// The way of the store in which Raul sees no password.
    Usual,
    /// With the name of the account and its password. Only a store that takes them from another program has this.
    Password,
}

/// What the player has to do now, or is told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Open this address in a browser, sign in there, and type the address of the page that comes after it.
    Open {
        /// The address. It says nothing about the player.
        address: String,
    },
    /// Scan this address as a QR code with the app of the store.
    Scan {
        /// The address in the code.
        address: String,
    },
    /// Type the name of the account.
    Name,
    /// Type the password.
    Password,
    /// Type the code that the app of the store shows, or say yes in it when `or_approve`.
    CodeOfApp {
        /// Whether a yes in the app does as well.
        or_approve: bool,
    },
    /// Type the code that came with a mail.
    CodeOfMail {
        /// The part of the address after the `@`, when the store says it.
        domain: Option<String>,
    },
    /// Say yes in the app, or follow the link in the mail that the store sent.
    Approve,
    /// What was typed is wrong or too old. The question before it counts again.
    Again,
}

/// What came of a question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// This was typed.
    Typed(Private),
    /// Nothing yet, and the time that was given is over.
    NotYet,
    /// Nobody can answer, now or later.
    Nobody,
}

/// The person in front of a sign-in. All time that passes in one passes here, so a test needs no clock.
pub trait Player {
    /// Shows `step`.
    fn show(&mut self, step: &Step);

    /// Waits for a line of the player, `limit` at most and until the sign-in is cancelled.
    fn typed(&mut self, limit: Duration) -> Answer;

    /// Lets `time` pass, or less when the sign-in is cancelled.
    fn wait(&mut self, time: Duration);
}

/// Somebody who is signed in.
#[derive(Debug, Clone)]
pub struct Session {
    /// The number of the account at the store.
    pub account: Private,
    /// What the store wants to see with each question. It holds for some hours at most and is never kept.
    pub access: Private,
    /// What signs in again without the player. This is kept.
    pub keep: Secret,
}

/// A store that sells the games.
pub trait GameStore: Debug + Send + Sync {
    /// Which one it is.
    fn store(&self) -> Store;

    /// Signs somebody in.
    ///
    /// # Errors
    ///
    /// Returns a [`StoreError`] when nobody is signed in. No text of it repeats what was typed.
    fn sign_in(
        &self,
        way: Way,
        player: &mut dyn Player,
        cancel: &CancelToken,
    ) -> Result<Session, StoreError>;

    /// Signs in again with `kept`. The new session may have another secret to keep, and then `kept` no longer works.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::SignInAgain`] when the store no longer takes `kept`.
    fn renew(&self, kept: &Secret, cancel: &CancelToken) -> Result<Session, StoreError>;

    /// Which games the account owns.
    ///
    /// # Errors
    ///
    /// Returns a [`StoreError`] when the store gives no answer that says it.
    fn owned(&self, session: &Session, cancel: &CancelToken) -> Result<Vec<Game>, StoreError>;

    /// Ends the session of `kept` at the store. Gives false when the store offers no way to do that.
    ///
    /// # Errors
    ///
    /// Returns a [`StoreError`] when the store could not be told.
    fn sign_out(&self, kept: &Secret, cancel: &CancelToken) -> Result<bool, StoreError>;
}
