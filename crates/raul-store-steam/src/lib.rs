// SPDX-License-Identifier: GPL-3.0-only

//! Signing in to Steam and asking which games an account owns.
//!
//! This is the sign-in service that Steam's own page and app use, asked over HTTPS. Valve lists `IAuthenticationService`
//! with its methods and their parameters among its interfaces and says no more about it. `IPlayerService/GetOwnedGames` is
//! documented by Valve. The ways of a sign-in are in `docs/design/sign-in.md`, with the reason why no library does this.
//!
//! What a server answered is never repeated in an error: it can hold a token.

#![forbid(unsafe_code)]

mod base64;
mod password;
mod service;
mod sign_in;

use std::fmt::Debug;

use nvbase_fetch::Asker;
use nvbase_jobs::CancelToken;
use nvbase_keys::Secret;
use nvplay_contract::game::Game;
use raul_store::{GameStore, Player, Private, Session, Store, StoreError, Way};
use serde::Deserialize;
use serde_json::json;

use service::{Method, Service, code};

/// The apps under which Steam sells the games. New Vegas has one of its own for some countries of Europe, and Fallout 3 one
/// for its Game of the Year Edition.
const APPS: [(u32, Game); 4] = [
    (22380, Game::NewVegas),
    (22490, Game::NewVegas),
    (22300, Game::Fallout3),
    (22370, Game::Fallout3),
];

/// Steam, asked through `A`.
#[derive(Debug, Clone)]
pub struct Steam<A> {
    service: Service<A>,
}

#[derive(Deserialize)]
struct Renewed {
    #[serde(default)]
    access_token: String,
    #[serde(default)]
    refresh_token: String,
}

#[derive(Deserialize)]
struct Library {
    #[serde(default)]
    games: Vec<Owned>,
}

#[derive(Deserialize)]
struct Owned {
    appid: u32,
}

/// The number of the account that a token is for. A token is three texts with dots between them, and the second one says
/// it as `sub` (RFC 7519).
fn account_of(token: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Claims {
        sub: String,
    }
    let claims = base64::decode_url(token.split('.').nth(1)?)?;
    let claims: Claims = serde_json::from_slice(&claims).ok()?;
    let is_number = !claims.sub.is_empty() && claims.sub.bytes().all(|b| b.is_ascii_digit());
    is_number.then_some(claims.sub)
}

/// The session of `refresh`, which was given together with `access`.
fn session(access: String, refresh: &str) -> Result<Session, StoreError> {
    let nonsense = || StoreError::Unexpected("to a sign-in (a token that is none)".to_owned());
    if access.is_empty() {
        return Err(nonsense());
    }
    Ok(Session {
        account: Private::new(account_of(refresh).ok_or_else(nonsense)?),
        access: Private::new(access),
        keep: Secret::new(refresh).map_err(|_| nonsense())?,
    })
}

impl<A: Asker + Debug + Send + Sync> Steam<A> {
    /// Steam, asked through `asker`.
    #[must_use]
    pub fn new(asker: A) -> Self {
        Self {
            service: Service::new(asker),
        }
    }

    /// A made-up server in the place of Steam. Only the tests of this crate have it, so no build that anybody plays with can
    /// ask another server than Valve's.
    #[cfg(test)]
    fn at(asker: A, server: &str) -> Self {
        Self {
            service: Service::at(asker, server),
        }
    }
}

impl<A: Asker + Debug + Send + Sync> GameStore for Steam<A> {
    fn store(&self) -> Store {
        Store::Steam
    }

    fn sign_in(
        &self,
        way: Way,
        player: &mut dyn Player,
        cancel: &CancelToken,
    ) -> Result<Session, StoreError> {
        sign_in::sign_in(&self.service, way, player, cancel)
    }

    fn renew(&self, kept: &Secret, cancel: &CancelToken) -> Result<Session, StoreError> {
        let account = account_of(kept.expose()).ok_or(StoreError::SignInAgain)?;
        let asked = json!({
            "refresh_token": kept.expose(),
            "steamid": account,
            // Steam may give another secret to keep, and then no longer takes this one.
            "renewal_type": 1,
        });
        let method = Method::Post("IAuthenticationService/GenerateAccessTokenForApp");
        let answer = self.service.ask(method, &asked, None, cancel)?;
        match answer.code {
            code::OK => {}
            code::FAIL
            | code::INVALID_PASSWORD
            | code::FILE_NOT_FOUND
            | code::ACCESS_DENIED
            | code::EXPIRED => return Err(StoreError::SignInAgain),
            other => return Err(service::refused(other, "a check without the player")),
        }
        let renewed: Renewed = answer.read("a check without the player")?;
        let kept = if renewed.refresh_token.is_empty() {
            kept.expose()
        } else {
            &renewed.refresh_token
        };
        session(renewed.access_token, kept)
    }

    fn owned(&self, session: &Session, cancel: &CancelToken) -> Result<Vec<Game>, StoreError> {
        let what = "the question for the games";
        let asked = json!({
            "steamid": session.account.expose(),
            "include_played_free_games": true,
            // Games that somebody else in the family bought. Steam lists those that were played.
            "include_family_licenses": true,
            // Without this Steam leaves out an app that it does not count as a game of the store.
            "skip_unvetted_apps": false,
            "appids_filter": APPS.map(|(app, _)| app),
        });
        let method = Method::Get("IPlayerService/GetOwnedGames");
        let answer = self
            .service
            .ask(method, &asked, Some(&session.access), cancel)?;
        match answer.code {
            code::OK => {}
            code::ACCESS_DENIED | code::EXPIRED => return Err(StoreError::SignInAgain),
            other => return Err(service::refused(other, what)),
        }
        let library: Library = answer.read(what)?;
        let is_there = |app: u32| library.games.iter().any(|owned| owned.appid == app);
        let owned = APPS.iter().filter(|&&(app, _)| is_there(app));
        Ok(owned.map(|&(_, game)| game).collect())
    }

    fn sign_out(&self, kept: &Secret, cancel: &CancelToken) -> Result<bool, StoreError> {
        // For good, and not only until the next sign-in from here.
        let asked = json!({"token": kept.expose(), "revoke_action": 1});
        let method = Method::Post("IAuthenticationService/RevokeToken");
        let answer = self.service.ask(method, &asked, None, cancel)?;
        Ok(answer.is_said && answer.code == code::OK)
    }
}

#[cfg(test)]
mod tests;
