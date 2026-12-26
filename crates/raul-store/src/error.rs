// SPDX-License-Identifier: GPL-3.0-only

//! Why nobody is signed in, or nothing was checked.

use nvbase_fetch::FetchError;
use nvplay_ownership::Store;

use crate::name;

/// What went wrong. It never holds what somebody typed or what a store handed out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// It was cancelled.
    Stopped,
    /// Nobody answered in time.
    TimeOver,
    /// This store has no sign-in with a password that Raul can use.
    NoPassword,
    /// The store does not take the name and the password.
    WrongPassword,
    /// The code or the address was wrong three times.
    WrongAnswer,
    /// The player, or the store, said no.
    Declined,
    /// The store wants some time to pass before the next try.
    TooManyTries,
    /// Nobody is signed in, or the store ended the session.
    SignInAgain,
    /// The store cannot be reached. The text says why.
    NoConnection(String),
    /// The store gave an answer that Raul does not know. The text says to what, and the number it gave.
    Unexpected(String),
    /// What came of it cannot be saved, or what was saved before cannot be read.
    NotKept(String),
}

impl StoreError {
    /// What the player reads when `store` said this.
    #[must_use]
    pub fn text(&self, store: Store) -> String {
        let name = name(store);
        let login = match store {
            Store::Steam => "`raul account login --steam`",
            Store::Gog => "`raul account login --gog`",
        };
        match self {
            Self::Stopped => "the sign-in was stopped, and nothing was saved".to_owned(),
            Self::TimeOver => {
                "the time for this sign-in is over, and nothing was saved. Start it again"
                    .to_owned()
            }
            Self::NoPassword => format!(
                "{name} takes no password from another program. Leave --password out, and sign in on the page of {name}"
            ),
            Self::WrongPassword => format!(
                "{name} does not take this name and password, and nothing was saved. Look at both and try again"
            ),
            Self::WrongAnswer => format!(
                "{name} did not take the answer three times, and nothing was saved. Start again, and answer with \
                 what {name} shows then"
            ),
            Self::Declined => format!(
                "{name} says that the sign-in was refused, and nothing was saved. If that was not you, change your \
                 password at {name}"
            ),
            Self::TooManyTries => format!(
                "{name} wants you to wait before the next try, because there were too many. Nothing was changed; try \
                 again in an hour"
            ),
            Self::SignInAgain => format!(
                "nobody is signed in to {name}, or {name} ended the session. Sign in with {login}"
            ),
            Self::NoConnection(why) => format!(
                "{name} cannot be reached: {why}. An earlier check stays valid until its last day"
            ),
            Self::Unexpected(what) => format!(
                "{name} gave an answer that Raul does not know: {what}. An earlier check stays valid until its last \
                 day. Try again later, and report it when it stays"
            ),
            Self::NotKept(why) => why.clone(),
        }
    }
}

impl From<FetchError> for StoreError {
    fn from(error: FetchError) -> Self {
        match error {
            FetchError::Stopped => Self::Stopped,
            error => Self::NoConnection(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_message_names_the_store_or_says_what_to_do() {
        for error in [
            StoreError::TimeOver,
            StoreError::NoPassword,
            StoreError::WrongPassword,
            StoreError::WrongAnswer,
            StoreError::Declined,
            StoreError::TooManyTries,
            StoreError::SignInAgain,
            StoreError::NoConnection("made up".to_owned()),
            StoreError::Unexpected("made up".to_owned()),
        ] {
            let text = error.text(Store::Gog);
            assert!(!text.contains("Steam") && !text.contains("  "), "{text}");
            let helps = ["again", "GOG"].iter().any(|word| text.contains(word));
            assert!(helps, "{text}");
        }
        let text = StoreError::SignInAgain.text(Store::Steam);
        assert!(text.contains("raul account login --steam"), "{text}");
    }

    #[test]
    fn a_cancelled_question_is_no_lost_connection() {
        assert_eq!(StoreError::from(FetchError::Stopped), StoreError::Stopped);
        let lost = StoreError::from(FetchError::Offline("made up".to_owned()));
        assert!(matches!(lost, StoreError::NoConnection(_)));
    }
}
