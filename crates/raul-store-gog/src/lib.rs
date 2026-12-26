// SPDX-License-Identifier: GPL-3.0-only

//! Signing in to GOG and asking which games an account owns.
//!
//! GOG gives other programs no identity of their own. This is the sign-in page of its own client, with the identity that the
//! public description of the interface gives for it (<https://gogapidocs.readthedocs.io/>, its pages on authentication and
//! accounts). The player signs in in a browser, so no password comes near Raul. The page ends on an empty one whose address
//! has a code, and the player pastes that address.
//!
//! What a server answered is never repeated in an error: it can hold a token.

#![forbid(unsafe_code)]

use std::fmt::Debug;
use std::time::Duration;

use nvbase_fetch::{Asker, Header, Question, Reply, Url, form};
use nvbase_jobs::CancelToken;
use nvbase_keys::Secret;
use nvplay_contract::game::Game;
use raul_store::{Answer, GameStore, Player, Private, Session, Step, Store, StoreError, Way};
use serde::Deserialize;

/// Where somebody signs in, and where a session begins.
const SIGN_IN: &str = "https://auth.gog.com";
/// Where the games of an account are asked for.
const ACCOUNT: &str = "https://embed.gog.com";

/// The identity of GOG's own client. Neither is a secret of anybody: both are in the public description.
const CLIENT_ID: &str = "46899977096215655";
// Published by the description, for every program that signs in this way.
const CLIENT_SECRET: &str = // gitleaks:allow
    "9d85c43b1482497dbbce61f6e4aa173a433796eeae2ca8c5f6129f2dc4de46d9";
/// The empty page on which the sign-in ends. GOG takes no other for this client.
const LAST_PAGE: &str = "https://embed.gog.com/on_login_success?origin=client";

/// The numbers of the games at GOG: the game itself and the package that is sold.
const GAMES: [(u64, Game); 4] = [
    (1_454_587_428, Game::NewVegas),
    (1_312_824_873, Game::NewVegas),
    (1_454_315_831, Game::Fallout3),
    (1_248_282_609, Game::Fallout3),
];

/// How long somebody has to sign in and paste the address.
const PATIENCE: Duration = Duration::from_mins(10);
/// How often a wrong address may be pasted.
const TRIES: usize = 3;
/// The most bytes of an answer. An account with thousands of games has a list of some hundred thousand.
const MAX_BYTES: u64 = 4 * 1024 * 1024;

/// GOG, asked through `A`.
#[derive(Debug, Clone)]
pub struct Gog<A> {
    asker: A,
    sign_in: String,
    account: String,
}

/// What a session begins with. It is read and never shown.
#[derive(Deserialize)]
struct Begun {
    access_token: String,
    refresh_token: String,
    user_id: String,
}

#[derive(Deserialize)]
struct Library {
    owned: Vec<u64>,
}

impl<A: Asker + Debug + Send + Sync> Gog<A> {
    /// GOG, asked through `asker`.
    #[must_use]
    pub fn new(asker: A) -> Self {
        Self {
            asker,
            sign_in: SIGN_IN.to_owned(),
            account: ACCOUNT.to_owned(),
        }
    }

    /// A made-up server in the place of GOG. Only the tests of this crate have it, so no build that anybody plays with can
    /// ask another server than GOG's.
    #[cfg(test)]
    fn at(asker: A, server: &str) -> Self {
        Self {
            asker,
            sign_in: server.to_owned(),
            account: server.to_owned(),
        }
    }

    fn ask(
        &self,
        address: &str,
        headers: Vec<Header>,
        cancel: &CancelToken,
    ) -> Result<Reply, StoreError> {
        let url: Url = address.parse().map_err(|_| unknown("its address", 0))?;
        let question = Question {
            headers,
            max_bytes: MAX_BYTES,
            ..Question::new(url)
        };
        let reply = self.asker.ask(&question, cancel)?;
        match reply.status() {
            429 => Err(StoreError::TooManyTries),
            status @ 500.. => Err(StoreError::NoConnection(format!(
                "its server has a fault ({status})"
            ))),
            _ => Ok(reply),
        }
    }

    /// Begins a session with `grant`. None when GOG does not take it.
    fn begin(
        &self,
        grant: &[(&str, &str)],
        cancel: &CancelToken,
    ) -> Result<Option<Session>, StoreError> {
        let own = [("client_id", CLIENT_ID), ("client_secret", CLIENT_SECRET)];
        let values = form(own.iter().chain(grant).copied());
        let reply = self.ask(
            &format!("{}/token?{values}", self.sign_in),
            Vec::new(),
            cancel,
        )?;
        match reply.status() {
            200 => {}
            400 | 401 | 403 => return Ok(None),
            status => return Err(unknown("a sign-in", status)),
        }
        let begun: Begun =
            serde_json::from_str(reply.text()).map_err(|_| unknown("a sign-in", 200))?;
        let keep = Secret::new(&begun.refresh_token).map_err(|_| unknown("a sign-in", 200))?;
        Ok(Some(Session {
            account: Private::new(begun.user_id),
            access: Private::new(begun.access_token),
            keep,
        }))
    }
}

/// An answer to `what` that is none. The answer itself is not in it.
fn unknown(what: &str, status: u16) -> StoreError {
    StoreError::Unexpected(format!("to {what} (status {status})"))
}

/// The page where a player signs in.
fn page(server: &str) -> String {
    let values = form([
        ("client_id", CLIENT_ID),
        ("redirect_uri", LAST_PAGE),
        ("response_type", "code"),
        ("layout", "client2"),
    ]);
    format!("{server}/auth?{values}")
}

/// The code in what somebody pasted: the address of the last page, or the code alone.
fn code_in(pasted: &str) -> Option<&str> {
    let fits = |code: &&str| {
        code.len() >= 16
            && code
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.~%".contains(&byte))
    };
    let after =
        |pasted: &'static str| move |text: &str| text.find(pasted).map(|at| at + pasted.len());
    let start = after("?code=")(pasted).or_else(|| after("&code=")(pasted));
    let rest = &pasted[start.unwrap_or(0)..];
    let end = rest.find(['&', '#']).unwrap_or(rest.len());
    Some(&rest[..end]).filter(fits)
}

impl<A: Asker + Debug + Send + Sync> GameStore for Gog<A> {
    fn store(&self) -> Store {
        Store::Gog
    }

    fn sign_in(
        &self,
        way: Way,
        player: &mut dyn Player,
        cancel: &CancelToken,
    ) -> Result<Session, StoreError> {
        if way == Way::Password {
            return Err(StoreError::NoPassword);
        }
        let address = page(&self.sign_in);
        player.show(&Step::Open { address });
        for left in (0..TRIES).rev() {
            let answer = player.typed(PATIENCE);
            if cancel.is_cancelled() {
                return Err(StoreError::Stopped);
            }
            let Answer::Typed(pasted) = answer else {
                return Err(StoreError::TimeOver);
            };
            if let Some(code) = code_in(pasted.trimmed()) {
                let grant = [
                    ("grant_type", "authorization_code"),
                    ("code", code),
                    ("redirect_uri", LAST_PAGE),
                ];
                if let Some(session) = self.begin(&grant, cancel)? {
                    return Ok(session);
                }
            }
            if left > 0 {
                player.show(&Step::Again);
            }
        }
        Err(StoreError::WrongAnswer)
    }

    fn renew(&self, kept: &Secret, cancel: &CancelToken) -> Result<Session, StoreError> {
        let grant = [
            ("grant_type", "refresh_token"),
            ("refresh_token", kept.expose()),
        ];
        self.begin(&grant, cancel)?.ok_or(StoreError::SignInAgain)
    }

    fn owned(&self, session: &Session, cancel: &CancelToken) -> Result<Vec<Game>, StoreError> {
        let bearer = format!("Bearer {}", session.access.expose());
        let header =
            Header::new("Authorization", &bearer).map_err(|_| unknown("a sign-in", 200))?;
        let address = format!("{}/user/data/games", self.account);
        let reply = self.ask(&address, vec![header], cancel)?;
        match reply.status() {
            200 => {}
            // Whoever is not signed in is sent to the page where one does that.
            301 | 302 | 303 | 401 | 403 => return Err(StoreError::SignInAgain),
            status => return Err(unknown("the question for the games", status)),
        }
        let library: Library = serde_json::from_str(reply.text())
            .map_err(|_| unknown("the question for the games", 200))?;
        let owned = GAMES.iter().filter(|(id, _)| library.owned.contains(id));
        Ok(owned.map(|&(_, game)| game).collect())
    }

    fn sign_out(&self, _kept: &Secret, _cancel: &CancelToken) -> Result<bool, StoreError> {
        // The description knows no way to end a session.
        Ok(false)
    }
}

#[cfg(test)]
mod tests;
