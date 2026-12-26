// SPDX-License-Identifier: GPL-3.0-only

//! The adapter against a made-up GOG on this machine.

use std::sync::{Arc, Mutex};

use nvbase_fetch_curl::CurlFetcher;
use raul_store_testkit::{ACCOUNT, Answered, Asked, MadeUpPlayer, MadeUpServer, secrets_in};

use super::*;

const CODE: &str = "made-up-pasted-code";
const KEPT: &str = "made-up-kept-1";

/// The questions that came in, in order.
type Log = Arc<Mutex<Vec<Asked>>>;

/// What GOG answers to a right question, by its description. `owned` is the list of the games of the account.
fn answer(asked: &Asked, owned: &str) -> Answered {
    let begun = |number: u32| {
        let kept = format!("made-up-kept-{number}");
        Answered::new(
            200,
            format!(
                r#"{{"expires_in":3600,"scope":"","token_type":"bearer","access_token":"made-up-access-{number}",
                "user_id":"{ACCOUNT}","refresh_token":"{kept}","session_id":"1"}}"#
            ),
        )
    };
    let own =
        asked.value("client_id") == CLIENT_ID && asked.value("client_secret") == CLIENT_SECRET;
    let grant = asked.value("grant_type");
    match asked.path.as_str() {
        "/token" if own && grant == "authorization_code" && asked.value("code") == CODE => {
            assert_eq!(asked.value("redirect_uri"), LAST_PAGE);
            begun(1)
        }
        "/token" if own && grant == "refresh_token" && asked.value("refresh_token") == KEPT => {
            begun(2)
        }
        "/token" => Answered::new(400, r#"{"error":"invalid_grant"}"#),
        "/user/data/games" => {
            let mine = asked
                .headers
                .iter()
                .any(|h| h.starts_with("Authorization: Bearer made-up-access-"));
            if mine {
                Answered::new(200, format!(r#"{{"owned":[{owned}]}}"#))
            } else {
                Answered::new(302, "").header("Location: /login")
            }
        }
        _ => Answered::new(404, ""),
    }
}

fn gog(
    mut answer: impl FnMut(&Asked) -> Answered + Send + 'static,
) -> (Gog<CurlFetcher>, MadeUpServer, Log) {
    let log = Log::default();
    let kept = Arc::clone(&log);
    let server = MadeUpServer::start(move |asked| {
        kept.lock().unwrap().push(asked.clone());
        answer(asked)
    });
    let gog = Gog::at(CurlFetcher::default(), &server.address());
    (gog, server, log)
}

fn sign_in(gog: &Gog<CurlFetcher>, player: &mut MadeUpPlayer) -> Result<Session, StoreError> {
    gog.sign_in(Way::Usual, player, &CancelToken::new())
}

#[test]
fn the_pasted_address_begins_a_session_that_is_renewed_and_says_the_games() {
    let owned = "1207658924,1454587428,1454315831,1248282609";
    let (gog, server, log) = gog(move |asked| answer(asked, owned));
    let pasted = format!("https://embed.gog.com/on_login_success?origin=client&code={CODE} ");
    let mut player = MadeUpPlayer::typing(["https://example.test/", &pasted]);
    let session = sign_in(&gog, &mut player).unwrap();
    let [Step::Open { address }, Step::Again] = player.shown.as_slice() else {
        panic!("{:?}", player.shown);
    };
    assert!(address.starts_with(&format!("{}/auth?client_id={CLIENT_ID}&", server.address())));
    assert!(!address.contains(CLIENT_SECRET), "{address}");
    assert_eq!(
        (session.account.expose(), session.keep.expose()),
        (ACCOUNT, KEPT)
    );
    assert_eq!(log.lock().unwrap().len(), 1, "what has no code is not sent");
    let go = CancelToken::new();
    let games = gog.owned(&session, &go).unwrap();
    assert_eq!(games, [Game::NewVegas, Game::Fallout3, Game::Fallout3]);
    let again = gog.renew(&session.keep, &go).unwrap();
    assert_eq!(again.keep.expose(), "made-up-kept-2");
    assert_eq!(
        gog.renew(&again.keep, &go).unwrap_err(),
        StoreError::SignInAgain
    );
    assert_eq!(gog.sign_out(&again.keep, &go), Ok(false));
}

#[test]
fn a_code_that_was_used_three_times_nobody_and_a_password_sign_nobody_in() {
    let (gog, _server, log) = gog(|asked| answer(asked, ""));
    let mut player = MadeUpPlayer::typing(["an-older-made-up-code"; 3]);
    assert_eq!(
        sign_in(&gog, &mut player).unwrap_err(),
        StoreError::WrongAnswer
    );
    assert_eq!(player.shown.len(), 3, "the page and two more tries");
    let ended = sign_in(&gog, &mut MadeUpPlayer::default());
    assert_eq!(ended.unwrap_err(), StoreError::TimeOver);
    let stopped = CancelToken::new();
    stopped.cancel();
    let ended = gog.sign_in(Way::Usual, &mut MadeUpPlayer::typing([CODE]), &stopped);
    assert_eq!(ended.unwrap_err(), StoreError::Stopped);
    let before = log.lock().unwrap().len();
    let ended = gog.sign_in(
        Way::Password,
        &mut MadeUpPlayer::default(),
        &CancelToken::new(),
    );
    assert_eq!(ended.unwrap_err(), StoreError::NoPassword);
    assert_eq!(log.lock().unwrap().len(), before);
}

#[test]
fn whatever_the_server_answers_no_error_repeats_it() {
    let secret = format!("{KEPT} made-up-access-9 {ACCOUNT}");
    for (status, wanted) in [
        (200, "Unexpected"),
        (400, "SignInAgain"),
        (404, "Unexpected"),
        (429, "TooManyTries"),
        (503, "NoConnection"),
    ] {
        let text = secret.clone();
        let (gog, _server, _log) = gog(move |_| Answered::new(status, text.clone()));
        let kept = Secret::new(KEPT).unwrap();
        let error = gog.renew(&kept, &CancelToken::new()).unwrap_err();
        let said = format!("{error:?} {} {gog:?}", error.text(Store::Gog));
        assert!(said.starts_with(wanted), "{status}: {said}");
        assert_eq!(secrets_in(&said), [""; 0], "{said}");
    }
    let (gog, server, _log) = gog(|_| Answered::new(200, ""));
    drop(server);
    let error = gog
        .renew(&Secret::new(KEPT).unwrap(), &CancelToken::new())
        .unwrap_err();
    assert!(matches!(error, StoreError::NoConnection(_)), "{error:?}");
}

#[test]
fn a_session_that_ended_says_so_and_a_list_that_is_none_is_no_empty_one() {
    let (one, _server, _log) = gog(|asked| answer(asked, "1454315831"));
    let session = |access: &str| Session {
        account: Private::new(ACCOUNT),
        access: Private::new(access),
        keep: Secret::new(KEPT).unwrap(),
    };
    let go = CancelToken::new();
    assert_eq!(
        one.owned(&session("old"), &go).unwrap_err(),
        StoreError::SignInAgain
    );
    let games = one.owned(&session("made-up-access-1"), &go).unwrap();
    assert_eq!(games, [Game::Fallout3]);
    let (none, _server, _log) = gog(|_| Answered::new(200, "{}"));
    let error = none.owned(&session("made-up-access-1"), &go).unwrap_err();
    assert!(matches!(error, StoreError::Unexpected(_)), "{error:?}");
}

#[test]
fn a_code_is_found_in_what_people_paste() {
    let code = "Ab-_12345678901234";
    for pasted in [
        format!("https://embed.gog.com/on_login_success?origin=client&code={code}"),
        format!("https://embed.gog.com/on_login_success?code={code}&origin=client#top"),
        code.to_owned(),
    ] {
        assert_eq!(code_in(&pasted), Some(code), "{pasted}");
    }
    for wrong in [
        "",
        "short",
        "https://embed.gog.com/",
        "two words of some length",
        "?code=",
    ] {
        assert_eq!(code_in(wrong), None, "{wrong}");
    }
}

#[test]
fn a_build_that_somebody_plays_with_asks_gog() {
    let shown = format!("{:?}", Gog::new(CurlFetcher::default()));
    assert!(shown.contains("https://auth.gog.com") && shown.contains("https://embed.gog.com"));
}
