// SPDX-License-Identifier: GPL-3.0-only

//! Signing in to a store that sold the game, and the record of what the account owns.
//!
//! [`Desk`] has the three things that a player asks for: sign in, check again and sign out. It knows no store: each one is
//! a [`GameStore`] in an adapter crate, and the made-up one of the tests is in `raul-store-testkit`. What the store asks
//! while somebody signs in goes to a [`Player`], which is a terminal, a window or a test. Whether a record allows a start
//! is for `nvplay-ownership` to say, which the engine asks as well.
//!
//! What a player types and what a store hands out are in [`Private`] and in `nvbase_keys::Secret`, which never show
//! themselves. How a player signs in is in `docs/design/sign-in.md`.

#![forbid(unsafe_code)]

mod desk;
mod disk;
mod error;
mod private;
mod qr;
mod seam;

pub use desk::{Checked, Desk, SignedOut};
pub use disk::{Records, folder_id};
pub use error::StoreError;
pub use nvplay_ownership::{RecordFile, Store};
pub use private::Private;
pub use qr::qr_rows;
pub use seam::{Answer, GameStore, Player, Session, Step, Way, name};
