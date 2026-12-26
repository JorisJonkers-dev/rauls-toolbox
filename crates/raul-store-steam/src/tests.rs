// SPDX-License-Identifier: GPL-3.0-only

//! The adapter against a made-up Steam on this machine.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use nvbase_fetch_curl::CurlFetcher;
use raul_store::{Answer, Step};
use raul_store_testkit::{
    ACCOUNT, Answered, Asked, CODE, MadeUpPlayer, MadeUpServer, NAME, PASSWORD, secrets_in,
};
use rsa::pkcs1v15::Pkcs1v15Encrypt;
use rsa::traits::PublicKeyParts as _;
use serde_json::Value;

use super::*;

/// The key of the made-up Steam. One for all tests, because it takes a while to make.
fn key() -> &'static rsa::PrivateKey {
    static KEY: OnceLock<rsa::PrivateKey> = OnceLock::new();
    KEY.get_or_init(|| rsa::PrivateKey::new(&mut getrandom::SysRng, 2048).unwrap())
}

/// A token of the made-up Steam: three texts, of which the second says whose it is.
fn token(kind: &str, number: u32) -> String {
    let claims = format!(r#"{{"iss":"made-up","sub":"{ACCOUNT}","aud":["web","mobile"]}}"#);
    let claims = base64::encode(claims.as_bytes())
        .replace('+', "-")
        .replace('/', "_");
    format!("made-up-{kind}-{number}.{}.x", claims.trim_end_matches('='))
}

/// How the made-up Steam behaves. Everything else is as it should be.
#[derive(Clone)]
struct Plan {
    /// The ways to prove who somebody is, by the numbers of Steam.
    proofs: Vec<u32>,
    /// After how many looks the player says yes in the app. None for never.
    yes_after: Option<u32>,
    /// A method that ends with this result instead.
    fails: Option<(&'static str, u32)>,
    games: Vec<u32>,
    /// The address in the QR code.
    scan: &'static str,
    /// Whether somebody in between answers the sign-out, with a page of their own.
    is_cut_off: bool,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            proofs: vec![4],
            yes_after: Some(2),
            fails: None,
            games: vec![400, 22380, 22370],
            scan: "https://example.test/q/1",
            is_cut_off: false,
        }
    }
}

struct MadeUpSteam {
    plan: Plan,
    looks: u32,
    has_code: bool,
}

fn ok(value: &Value) -> Answered {
    let text = json!({"response": value}).to_string();
    Answered::new(200, text).header("X-eresult: 1")
}

fn result(number: u32) -> Answered {
    Answered::new(200, r#"{"response":{}}"#).header(format!("x-eresult: {number}"))
}

impl MadeUpSteam {
    fn answer(&mut self, asked: &Asked) -> Answered {
        let input: Value = serde_json::from_str(asked.value("input_json")).unwrap();
        let method = asked.path.strip_suffix("/v1/").unwrap();
        let method = method.rsplit('/').next().unwrap();
        if let Some((_, number)) = self.plan.fails.filter(|(name, _)| *name == method) {
            return result(number);
        }
        let is_post = asked.method == "POST";
        let is_question = ["GetPasswordRSAPublicKey", "GetOwnedGames"].contains(&method);
        assert_ne!(is_post, is_question, "{method}");
        let begun = |more: Value| {
            let mut begun = json!({"client_id": "9007199254740993", "request_id": "bWFkZS11cA==", "interval": 5.5});
            begun
                .as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            ok(&begun)
        };
        match method {
            "BeginAuthSessionViaQR" => {
                assert_eq!(
                    (&input["platform_type"], &input["device_friendly_name"]),
                    (&json!(3), &json!("Raul"))
                );
                begun(json!({"challenge_url": self.plan.scan, "version": 1}))
            }
            "GetPasswordRSAPublicKey" => {
                assert_eq!(input["account_name"], NAME);
                let (modulus, exponent) = (key().n_bytes(), key().e_bytes());
                ok(&json!({
                    "publickey_mod": hex::encode(modulus),
                    // Without the zero in front, as Steam gives it.
                    "publickey_exp": hex::encode(exponent).trim_start_matches('0'),
                    "timestamp": "123456789012",
                }))
            }
            "BeginAuthSessionViaCredentials" => {
                assert_eq!(input["encryption_timestamp"], "123456789012");
                let hidden = input["encrypted_password"].as_str().unwrap();
                let hidden = hidden.replace('+', "-").replace('/', "_");
                let hidden = base64::decode_url(&hidden).unwrap();
                let password = key().decrypt(Pkcs1v15Encrypt, &hidden).unwrap();
                if password != PASSWORD.as_bytes() {
                    return result(5);
                }
                let proofs = self.plan.proofs.iter().map(
                    |kind| json!({"confirmation_type": kind, "associated_message": "example.test"}),
                );
                begun(
                    json!({"steamid": ACCOUNT, "allowed_confirmations": proofs.collect::<Vec<_>>()}),
                )
            }
            "UpdateAuthSessionWithSteamGuardCode" => {
                assert_eq!(input["steamid"], ACCOUNT);
                assert!(
                    self.plan
                        .proofs
                        .contains(&u32::try_from(input["code_type"].as_u64().unwrap()).unwrap())
                );
                self.has_code = input["code"] == CODE;
                let wrong = if input["code_type"] == 2 { 65 } else { 88 };
                result(if self.has_code { 1 } else { wrong })
            }
            "PollAuthSessionStatus" => {
                assert_eq!(input["request_id"], "bWFkZS11cA==");
                self.looks += 1;
                let said_yes = self.plan.yes_after.is_some_and(|after| self.looks >= after);
                if said_yes || self.has_code {
                    ok(
                        &json!({"refresh_token": token("kept", 1), "access_token": token("access", 1), "account_name": NAME}),
                    )
                } else if self.looks == 1 {
                    ok(
                        &json!({"new_client_id": "9007199254740995", "new_challenge_url": "https://example.test/q/2"}),
                    )
                } else {
                    // The number that came with the look before counts from then on.
                    assert_eq!(input["client_id"], "9007199254740995");
                    ok(&json!({"had_remote_interaction": false}))
                }
            }
            _ => self.with_a_session(method, &input, asked),
        }
    }

    /// What is asked by somebody who has signed in.
    fn with_a_session(&self, method: &str, input: &Value, asked: &Asked) -> Answered {
        match method {
            "GenerateAccessTokenForApp" => {
                assert_eq!(
                    (&input["steamid"], &input["renewal_type"]),
                    (&json!(ACCOUNT), &json!(1))
                );
                if input["refresh_token"] == json!(token("kept", 1)) {
                    ok(
                        &json!({"access_token": token("access", 2), "refresh_token": token("kept", 2)}),
                    )
                } else {
                    ok(&json!({"access_token": token("access", 3)}))
                }
            }
            "GetOwnedGames" => {
                if !asked.value("access_token").starts_with("made-up-access-") {
                    return Answered::new(401, "<html>made up</html>");
                }
                assert_eq!(
                    (&input["steamid"], &input["include_family_licenses"]),
                    (&json!(ACCOUNT), &json!(true))
                );
                let games = self
                    .plan
                    .games
                    .iter()
                    .map(|app| json!({"appid": app, "playtime_forever": 1}));
                ok(
                    &json!({"game_count": self.plan.games.len(), "games": games.collect::<Vec<_>>()}),
                )
            }
            "RevokeToken" if self.plan.is_cut_off => Answered::new(200, "<html>made up</html>"),
            "RevokeToken" => ok(&json!({})),
            other => panic!("nobody asks for {other}"),
        }
    }
}

struct World {
    steam: Steam<CurlFetcher>,
    /// How often each method was asked for.
    asked: Arc<Mutex<BTreeMap<String, u32>>>,
    _server: MadeUpServer,
}

fn world(plan: Plan) -> World {
    let mut made_up = MadeUpSteam {
        plan,
        looks: 0,
        has_code: false,
    };
    let asked = Arc::new(Mutex::new(BTreeMap::new()));
    let log = Arc::clone(&asked);
    let server = MadeUpServer::start(move |question| {
        *log.lock()
            .unwrap()
            .entry(question.path.clone())
            .or_insert(0) += 1;
        made_up.answer(question)
    });
    World {
        steam: Steam::at(CurlFetcher::default(), &server.address()),
        asked,
        _server: server,
    }
}

impl World {
    fn sign_in(&self, way: Way, player: &mut MadeUpPlayer) -> Result<Session, StoreError> {
        self.steam.sign_in(way, player, &CancelToken::new())
    }

    fn times(&self, method: &str) -> u32 {
        let asked = self.asked.lock().unwrap();
        let path = format!("/IAuthenticationService/{method}/v1/");
        asked.get(&path).copied().unwrap_or(0)
    }
}

#[test]
fn a_qr_code_that_is_scanned_begins_a_session() {
    let world = world(Plan::default());
    let mut player = MadeUpPlayer::default();
    let session = world.sign_in(Way::Usual, &mut player).unwrap();
    let scan = |number: u32| Step::Scan {
        address: format!("https://example.test/q/{number}"),
    };
    assert_eq!(
        player.shown,
        [scan(1), scan(2)],
        "a new code is shown as well"
    );
    assert_eq!(
        player.waited,
        Duration::from_secs(11),
        "as often as Steam says"
    );
    assert_eq!(session.account.expose(), ACCOUNT);
    assert_eq!(session.keep.expose(), token("kept", 1));
    assert_eq!(world.times("GetPasswordRSAPublicKey"), 0);
}

#[test]
fn an_address_that_could_do_something_to_a_terminal_is_not_shown() {
    for scan in [
        "",
        "http://example.test/q/1",
        "https://example.test/\u{1b}[2J",
        "https://example.test/a b",
    ] {
        let world = world(Plan {
            scan,
            ..Plan::default()
        });
        let mut player = MadeUpPlayer::default();
        let ended = world
            .steam
            .sign_in(Way::Usual, &mut player, &CancelToken::new());
        assert!(matches!(ended, Err(StoreError::Unexpected(_))), "{scan:?}");
        assert!(player.shown.is_empty(), "{scan:?}");
    }
}

#[test]
fn a_password_and_a_code_of_the_app_begin_a_session() {
    let world = world(Plan {
        proofs: vec![3, 4],
        yes_after: None,
        ..Plan::default()
    });
    let mut player = MadeUpPlayer::typing([
        NAME,
        PASSWORD,
        "wrong",
        "",
        &format!(" {} ", CODE.to_lowercase()),
    ]);
    world.sign_in(Way::Password, &mut player).unwrap();
    let app = Step::CodeOfApp { or_approve: true };
    assert_eq!(player.shown, [Step::Name, Step::Password, app, Step::Again]);
    assert_eq!(world.times("UpdateAuthSessionWithSteamGuardCode"), 2);
}

#[test]
fn a_code_of_a_mail_and_a_yes_in_the_app_do_as_well() {
    let mail = world(Plan {
        proofs: vec![2],
        yes_after: None,
        ..Plan::default()
    });
    let mut player = MadeUpPlayer::typing([NAME, PASSWORD, CODE]);
    mail.sign_in(Way::Password, &mut player).unwrap();
    let domain = Some("example.test".to_owned());
    assert_eq!(player.shown[2], Step::CodeOfMail { domain });

    for (proofs, step) in [
        (vec![4], Some(Step::Approve)),
        (vec![1], None),
        (vec![], None),
    ] {
        let world = world(Plan {
            proofs,
            ..Plan::default()
        });
        let mut player = MadeUpPlayer::typing([NAME, PASSWORD]);
        world.sign_in(Way::Password, &mut player).unwrap();
        assert_eq!(
            player.shown.get(2).filter(|shown| **shown == Step::Approve),
            step.as_ref()
        );
    }
    // Somebody who looks at the app and not at the terminal, whose input has ended.
    let app = world(Plan {
        proofs: vec![3, 4],
        ..Plan::default()
    });
    let mut player = MadeUpPlayer::typing([NAME, PASSWORD]);
    app.sign_in(Way::Password, &mut player).unwrap();
    assert!(player.waited > Duration::ZERO);
}

#[test]
fn whoever_is_wrong_too_often_too_slow_or_stops_is_not_signed_in() {
    let never = Plan {
        proofs: vec![3],
        yes_after: None,
        ..Plan::default()
    };
    let slow = world(never.clone());
    let ended = slow.sign_in(Way::Usual, &mut MadeUpPlayer::default());
    assert_eq!(ended.unwrap_err(), StoreError::TimeOver);
    assert_eq!(
        slow.times("PollAuthSessionStatus"),
        55,
        "five minutes of 5.5 seconds each"
    );
    let wrong = world(never.clone());
    let mut player = MadeUpPlayer::typing([NAME, PASSWORD, "1", "2", "3", CODE]);
    let ended = wrong.sign_in(Way::Password, &mut player);
    assert_eq!(ended.unwrap_err(), StoreError::WrongAnswer);
    let password = world(never.clone());
    let ended = password.sign_in(Way::Password, &mut MadeUpPlayer::typing([NAME, "wrong"]));
    assert_eq!(ended.unwrap_err(), StoreError::WrongPassword);
    let away = MadeUpPlayer::answering([Answer::NotYet]);
    let ended = password.sign_in(Way::Password, &mut { away });
    assert_eq!(ended.unwrap_err(), StoreError::TimeOver);
    let stopped = CancelToken::new();
    stopped.cancel();
    let ended = password
        .steam
        .sign_in(Way::Usual, &mut MadeUpPlayer::default(), &stopped);
    assert_eq!(ended.unwrap_err(), StoreError::Stopped);
}

#[test]
fn what_steam_says_no_with_has_a_meaning_for_the_player() {
    let begin = "BeginAuthSessionViaQR";
    let look = "PollAuthSessionStatus";
    for (method, number, wanted) in [
        (begin, 84, "TooManyTries"),
        (begin, 87, "TooManyTries"),
        (begin, 20, "NoConnection"),
        (begin, 43, "Declined"),
        (begin, 1234, "Unexpected"),
        (look, 9, "TimeOver"),
        (look, 27, "TimeOver"),
        (look, 15, "Declined"),
    ] {
        let world = world(Plan {
            fails: Some((method, number)),
            ..Plan::default()
        });
        let error = world
            .sign_in(Way::Usual, &mut MadeUpPlayer::default())
            .unwrap_err();
        assert!(
            format!("{error:?}").starts_with(wanted),
            "{method} {number}: {error:?}"
        );
    }
}

#[test]
fn a_session_is_renewed_says_the_games_and_ends() {
    let world = world(Plan::default());
    let go = CancelToken::new();
    let first = world
        .sign_in(Way::Usual, &mut MadeUpPlayer::default())
        .unwrap();
    let games = world.steam.owned(&first, &go).unwrap();
    assert_eq!(games, [Game::NewVegas, Game::Fallout3]);
    let second = world.steam.renew(&first.keep, &go).unwrap();
    assert_eq!(
        second.keep.expose(),
        token("kept", 2),
        "the new one is the one to keep"
    );
    let third = world.steam.renew(&second.keep, &go).unwrap();
    assert_eq!(third.keep, second.keep, "Steam gave no new one");
    assert_eq!(third.account, first.account);
    assert_eq!(world.steam.sign_out(&third.keep, &go), Ok(true));
    let old = Session {
        access: Private::new("old"),
        ..third
    };
    assert_eq!(
        world.steam.owned(&old, &go).unwrap_err(),
        StoreError::SignInAgain
    );
}

#[test]
fn only_steam_itself_can_say_that_a_session_is_over() {
    let world = world(Plan {
        is_cut_off: true,
        ..Plan::default()
    });
    let session = world
        .sign_in(Way::Usual, &mut MadeUpPlayer::default())
        .unwrap();
    let told = world.steam.sign_out(&session.keep, &CancelToken::new());
    assert_eq!(told, Ok(false));
}

#[test]
fn a_session_that_steam_ended_asks_for_a_sign_in_and_a_fault_does_not() {
    let kept = Secret::new(&token("kept", 1)).unwrap();
    for (number, wanted) in [(15, true), (5, true), (27, true), (20, false), (84, false)] {
        let world = world(Plan {
            fails: Some(("GenerateAccessTokenForApp", number)),
            ..Plan::default()
        });
        let error = world.steam.renew(&kept, &CancelToken::new()).unwrap_err();
        assert_eq!(
            error == StoreError::SignInAgain,
            wanted,
            "{number}: {error:?}"
        );
    }
    let nonsense = Secret::new("no-token").unwrap();
    let world = world(Plan::default());
    let error = world
        .steam
        .renew(&nonsense, &CancelToken::new())
        .unwrap_err();
    assert_eq!(error, StoreError::SignInAgain);
}

#[test]
fn whatever_the_server_answers_no_error_repeats_it() {
    let secret = format!(
        "{} {} {NAME} {ACCOUNT}",
        token("kept", 1),
        token("access", 1)
    );
    let kept = Secret::new(&token("kept", 1)).unwrap();
    for status in [200, 400, 401, 404, 429, 500] {
        let text = secret.clone();
        let server = MadeUpServer::start(move |_| Answered::new(status, text.clone()));
        let steam = Steam::at(CurlFetcher::default(), &server.address());
        let go = CancelToken::new();
        let renewed = steam.renew(&kept, &go).unwrap_err();
        let mut player = MadeUpPlayer::typing([NAME, PASSWORD]);
        let signed_in = steam.sign_in(Way::Password, &mut player, &go).unwrap_err();
        let texts = [&renewed, &signed_in].map(|error| error.text(Store::Steam));
        let said = format!("{renewed:?} {signed_in:?} {texts:?} {steam:?} {player:?}");
        assert_eq!(secrets_in(&said), [""; 0], "{said}");
    }
}

#[test]
fn an_account_is_read_only_from_a_token_that_says_one() {
    assert_eq!(account_of(&token("kept", 7)).as_deref(), Some(ACCOUNT));
    // {"sub":"made up"} and {}
    for wrong in ["", "a", "a.b.c", "a.eyJzdWIiOiJtYWRlIHVwIn0.c", "a.e30.c"] {
        assert_eq!(account_of(wrong), None, "{wrong}");
    }
}

#[test]
fn a_build_that_somebody_plays_with_asks_steam() {
    let shown = format!("{:?}", Steam::new(CurlFetcher::default()));
    assert!(shown.contains("https://api.steampowered.com"), "{shown}");
}
