// SPDX-License-Identifier: GPL-3.0-only

//! A made-up store, and a made-up player who signs in to it. No name, code or number here is anybody's.
//!
//! This is the only store without a real one behind it. It must not be in anything that somebody plays with, because it lets
//! everybody in: the crate has the role `testkit`, and `cargo xtask deps` refuses it among the dependencies of a program. It
//! calls itself Steam or GOG, because a record has no name for another store. [`MadeUpServer`] is for the tests of the crates
//! that ask the real ones: they ask it instead.

#![forbid(unsafe_code)]

mod player;
mod server;
mod store;
mod stores;

pub use player::MadeUpPlayer;
pub use server::{Answered, Asked, MadeUpServer};
pub use store::MadeUpStore;
pub use stores::MadeUpStores;

/// The name of the made-up account.
pub const NAME: &str = "made-up-player";
/// Its password.
pub const PASSWORD: &str = "made-up pass=word&1";
/// The code of the made-up app.
pub const CODE: &str = "M4D3U";
/// The number of the account.
pub const ACCOUNT: &str = "76500000000000042";
/// How every secret of a session begins that the made-up store gives to keep.
pub const KEPT: &str = "made-up-kept-";
/// The same for the ones that only one question needs.
pub const ACCESS: &str = "made-up-access-";
/// How the addresses of the made-up store begin. They are shown to the player.
pub const ADDRESS: &str = "https://example.test/sign-in/";
/// What the player pastes at the end of a sign-in in the browser.
pub const PASTED: &str = "https://example.test/done?code=made-up-pasted-code";

/// Everything of a sign-in that nobody may read afterwards.
pub const SECRETS: [&str; 7] = [
    NAME,
    PASSWORD,
    CODE,
    ACCOUNT,
    KEPT,
    ACCESS,
    "made-up-pasted-code",
];

/// The secrets that are in `text`. It is a failed test when there is one.
#[must_use]
pub fn secrets_in(text: &str) -> Vec<&'static str> {
    let is_there = |secret: &&str| text.contains(secret);
    SECRETS.into_iter().filter(is_there).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_is_found_wherever_it_is() {
        assert_eq!(secrets_in("nothing"), [""; 0]);
        let text = format!("a {KEPT}1, {CODE}");
        assert_eq!(secrets_in(&text), [CODE, KEPT]);
    }
}
