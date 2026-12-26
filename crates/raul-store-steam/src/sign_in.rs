// SPDX-License-Identifier: GPL-3.0-only

//! The two ways to sign in, up to the moment that Steam hands out a session.
//!
//! Both begin a sign-in at Steam and then ask again and again how it stands, as often as Steam says. The player says yes in
//! the app, or types the code that Steam Guard wants to see.

use std::fmt::Debug;
use std::time::Duration;

use nvbase_fetch::Asker;
use nvbase_jobs::CancelToken;
use raul_store::{Answer, Player, Private, Session, Step, StoreError, Way};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::password::{Key, encrypted};
use crate::service::{Method, Number, Service, code, refused, unknown};
use crate::session;

/// What Steam shows the player for this program: in the question of the app, and in the list of their devices.
const DEVICE: &str = "Raul";
/// The kind of program that this is to Steam: the app for a phone. It is the only kind whose session can be renewed over
/// HTTPS.
const PLATFORM: u32 = 3;
/// The session outlasts the program.
const PERSISTENT: u32 = 1;

/// How long somebody has for one question.
const PATIENCE: Duration = Duration::from_mins(5);
/// How often a wrong code may be typed.
const TRIES: usize = 3;
/// The shortest and the longest time between two looks at how a sign-in stands, whatever Steam says.
const LOOK: (f32, f32) = (1.0, 10.0);

/// The ways in which Steam lets a player prove who they are: `EAuthSessionGuardType`.
mod guard {
    pub const NONE: u32 = 1;
    pub const MAIL_CODE: u32 = 2;
    pub const APP_CODE: u32 = 3;
    pub const APP_YES: u32 = 4;
    pub const MAIL_YES: u32 = 5;
}

/// A sign-in that has begun.
#[derive(Deserialize)]
struct Begun {
    client_id: Number,
    request_id: String,
    #[serde(default)]
    interval: f32,
    /// Only with a QR code.
    #[serde(default)]
    challenge_url: String,
    /// Only with a password.
    #[serde(default)]
    steamid: Number,
    #[serde(default)]
    allowed_confirmations: Vec<Confirmation>,
}

#[derive(Deserialize)]
struct Confirmation {
    #[serde(default)]
    confirmation_type: u32,
    /// Of a mail, the part of the address after the `@`.
    #[serde(default)]
    associated_message: String,
}

/// How a sign-in stands.
#[derive(Deserialize)]
struct Stands {
    #[serde(default)]
    new_client_id: Option<Number>,
    #[serde(default)]
    new_challenge_url: String,
    #[serde(default)]
    refresh_token: String,
    #[serde(default)]
    access_token: String,
}

/// A code that somebody may type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Code {
    kind: u32,
}

/// Signs somebody in.
pub fn sign_in<A: Asker + Debug>(
    service: &Service<A>,
    way: Way,
    player: &mut dyn Player,
    cancel: &CancelToken,
) -> Result<Session, StoreError> {
    let device = json!({"device_friendly_name": DEVICE, "platform_type": PLATFORM});
    match way {
        Way::Usual => {
            let asked = json!({
                "device_friendly_name": DEVICE,
                "platform_type": PLATFORM,
                "device_details": device,
            });
            let method = Method::Post("IAuthenticationService/BeginAuthSessionViaQR");
            let begun = begin(service, method, &asked, cancel)?;
            show_code(&begun, player)?;
            until_done(service, begun, None, player, cancel)
        }
        Way::Password => {
            let begun = with_password(service, &device, player, cancel)?;
            let code = guarded(&begun, player)?;
            until_done(service, begun, code, player, cancel)
        }
    }
}

/// Shows the address of `begun` to the player. It comes from a server and ends up on a terminal, so it has to be one.
fn show_code(begun: &Begun, player: &mut dyn Player) -> Result<(), StoreError> {
    let address = begun.challenge_url.clone();
    if !address.starts_with("https://") || !address.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(unknown("a sign-in", "no address for a code"));
    }
    player.show(&Step::Scan { address });
    Ok(())
}

fn begin<A: Asker + Debug>(
    service: &Service<A>,
    method: Method,
    asked: &Value,
    cancel: &CancelToken,
) -> Result<Begun, StoreError> {
    let answer = service.ask(method, asked, None, cancel)?;
    match answer.code {
        code::OK => answer.read("a sign-in"),
        code::INVALID_PASSWORD => Err(StoreError::WrongPassword),
        code::ACCESS_DENIED => Err(StoreError::Declined),
        other => Err(refused(other, "a sign-in")),
    }
}

/// What the player types to `step`.
fn asked(
    step: &Step,
    player: &mut dyn Player,
    cancel: &CancelToken,
) -> Result<Private, StoreError> {
    player.show(step);
    let answer = player.typed(PATIENCE);
    if cancel.is_cancelled() {
        return Err(StoreError::Stopped);
    }
    match answer {
        Answer::Typed(typed) => Ok(typed),
        Answer::NotYet | Answer::Nobody => Err(StoreError::TimeOver),
    }
}

/// Begins a sign-in with the name and the password of the account.
fn with_password<A: Asker + Debug>(
    service: &Service<A>,
    device: &Value,
    player: &mut dyn Player,
    cancel: &CancelToken,
) -> Result<Begun, StoreError> {
    let name = asked(&Step::Name, player, cancel)?;
    let password = asked(&Step::Password, player, cancel)?;
    let method = Method::Get("IAuthenticationService/GetPasswordRSAPublicKey");
    let question = json!({"account_name": name.trimmed()});
    let answer = service.ask(method, &question, None, cancel)?;
    if answer.code != code::OK {
        return Err(refused(answer.code, "the question for a key"));
    }
    let key: Key = answer.read("the question for a key")?;
    let question = json!({
        "account_name": name.trimmed(),
        "encrypted_password": encrypted(&password, &key)?,
        "encryption_timestamp": key.timestamp,
        "device_friendly_name": DEVICE,
        "platform_type": PLATFORM,
        "persistence": PERSISTENT,
        "remember_login": true,
        "device_details": device,
    });
    let method = Method::Post("IAuthenticationService/BeginAuthSessionViaCredentials");
    begin(service, method, &question, cancel)
}

/// Says what Steam Guard wants, and gives the code that somebody may type for it.
fn guarded(begun: &Begun, player: &mut dyn Player) -> Result<Option<Code>, StoreError> {
    let ways = &begun.allowed_confirmations;
    let way = |kind: u32| ways.iter().find(|way| way.confirmation_type == kind);
    let or_approve = way(guard::APP_YES).is_some();
    let code = |kind: u32| Ok(Some(Code { kind }));
    if ways.is_empty() || way(guard::NONE).is_some() {
        Ok(None)
    } else if way(guard::APP_CODE).is_some() {
        player.show(&Step::CodeOfApp { or_approve });
        code(guard::APP_CODE)
    } else if let Some(mail) = way(guard::MAIL_CODE) {
        let domain = Some(mail.associated_message.clone()).filter(|domain| is_domain(domain));
        player.show(&Step::CodeOfMail { domain });
        code(guard::MAIL_CODE)
    } else if or_approve || way(guard::MAIL_YES).is_some() {
        player.show(&Step::Approve);
        Ok(None)
    } else {
        Err(unknown("a sign-in", "a kind of proof that is new"))
    }
}

/// Whether `text` can be the end of an address of a mail. It comes from a server and is shown to the player.
fn is_domain(text: &str) -> bool {
    let fits = |byte: u8| byte.is_ascii_alphanumeric() || b"-.*".contains(&byte);
    (1..=253).contains(&text.len()) && text.bytes().all(fits)
}

/// Asks how the sign-in `begun` stands until it has ended, and passes on the codes that the player types meanwhile.
fn until_done<A: Asker + Debug>(
    service: &Service<A>,
    mut begun: Begun,
    code: Option<Code>,
    player: &mut dyn Player,
    cancel: &CancelToken,
) -> Result<Session, StoreError> {
    let every = Duration::from_secs_f32(begun.interval.clamp(LOOK.0, LOOK.1));
    let (mut left, mut wrong) = (PATIENCE, 0);
    loop {
        match code {
            None => player.wait(every),
            Some(code) => match player.typed(every) {
                Answer::Typed(typed) if typed.trimmed().is_empty() => {}
                Answer::Typed(typed) => {
                    if !takes(service, &begun, code, &typed, cancel)? {
                        wrong += 1;
                        if wrong == TRIES {
                            return Err(StoreError::WrongAnswer);
                        }
                        player.show(&Step::Again);
                        continue;
                    }
                }
                Answer::NotYet => {}
                // The app may still say yes.
                Answer::Nobody => player.wait(every),
            },
        }
        if cancel.is_cancelled() {
            return Err(StoreError::Stopped);
        }
        if let Some(session) = look(service, &mut begun, player, cancel)? {
            return Ok(session);
        }
        left = left.checked_sub(every).ok_or(StoreError::TimeOver)?;
    }
}

/// Gives Steam the code that the player `typed`, and says whether it was right.
fn takes<A: Asker + Debug>(
    service: &Service<A>,
    begun: &Begun,
    code: Code,
    typed: &Private,
    cancel: &CancelToken,
) -> Result<bool, StoreError> {
    let asked = json!({
        "client_id": begun.client_id.0,
        "steamid": begun.steamid.0,
        "code": typed.trimmed().to_uppercase(),
        "code_type": code.kind,
    });
    let method = Method::Post("IAuthenticationService/UpdateAuthSessionWithSteamGuardCode");
    let answer = service.ask(method, &asked, None, cancel)?;
    match answer.code {
        // The second one: somebody said yes in the app in the meantime.
        code::OK | code::DUPLICATE_REQUEST => Ok(true),
        code::WRONG_MAIL_CODE | code::LATE_MAIL_CODE | code::WRONG_APP_CODE => Ok(false),
        code::EXPIRED | code::FILE_NOT_FOUND => Err(StoreError::TimeOver),
        other => Err(refused(other, "a code")),
    }
}

/// Asks once how the sign-in stands. Gives the session when it has ended well.
fn look<A: Asker + Debug>(
    service: &Service<A>,
    begun: &mut Begun,
    player: &mut dyn Player,
    cancel: &CancelToken,
) -> Result<Option<Session>, StoreError> {
    let what = "the question how a sign-in stands";
    let asked = json!({"client_id": begun.client_id.0, "request_id": begun.request_id});
    let method = Method::Post("IAuthenticationService/PollAuthSessionStatus");
    let answer = service.ask(method, &asked, None, cancel)?;
    match answer.code {
        code::OK => {}
        code::EXPIRED | code::FILE_NOT_FOUND => return Err(StoreError::TimeOver),
        code::ACCESS_DENIED => return Err(StoreError::Declined),
        other => return Err(refused(other, what)),
    }
    let stands: Stands = answer.read(what)?;
    if !stands.refresh_token.is_empty() {
        return session(stands.access_token, &stands.refresh_token).map(Some);
    }
    if let Some(client) = stands.new_client_id {
        begun.client_id = client;
    }
    // A QR code is good for some seconds only. A sign-in with a password has none.
    let is_new =
        !stands.new_challenge_url.is_empty() && stands.new_challenge_url != begun.challenge_url;
    if is_new && !begun.challenge_url.is_empty() {
        begun.challenge_url = stands.new_challenge_url;
        show_code(begun, player)?;
    }
    Ok(None)
}
