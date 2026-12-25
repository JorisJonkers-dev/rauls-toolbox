// SPDX-License-Identifier: GPL-3.0-only
//! Print the features of a package that the TTW installer supports, as JSON. `cargo xtask catalogue` writes it to
//! `target/contracts.json` and compares it with the feature catalogue (`catalogue/ttwright/`).

use ttwright_contract::{Handshake, to_line};

fn main() {
    println!(
        "{}",
        to_line(&Handshake::current(env!("CARGO_PKG_VERSION")))
    );
}
