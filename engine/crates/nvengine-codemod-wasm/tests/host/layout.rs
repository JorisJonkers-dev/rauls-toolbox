// SPDX-License-Identifier: GPL-3.0-only

//! Where things are in the memory of the made-up programs of the suite, and the code that works on
//! them.

pub const PAGE: u64 = 64 * 1024;

/// The pages that a program starts with, and those for one byte of the tests.
pub const PAGES: u32 = 3;
pub const PAGES_PER_BYTE: u32 = 4;

/// The steps of one turn of the loop that takes time.
pub const TURN: u64 = 7;

// Where things are in the memory of a program. A value takes 16 bytes and what is kept takes 32.
pub const RESULT: u32 = 0;
pub const GIVEN: u32 = 32;
pub const REPLY: u32 = 64;
pub const NUMBER: u32 = 96;
pub const LAST: u32 = 128;
pub const INPUT: u32 = 160;
pub const REMEMBERED: u32 = 192;
pub const TEXTS: u32 = 1024;
pub const ARGS: u32 = 8 * 1024;
pub const NEW: u32 = 16 * 1024;
/// So much of the memory is empty that the longest text of the tests is there without a copy.
pub const LONG: u32 = 64 * 1024;
pub const HEAP: u32 = 132 * 1024;

/// The code for the lines of a program, before [`placed`].
pub const HELPERS: &str = include_str!("helpers.wat");

/// This code with the places in it.
pub fn placed(code: &str) -> String {
    let places = [
        ("{RESULT}", RESULT),
        ("{GIVEN}", GIVEN),
        ("{REPLY}", REPLY),
        ("{NUMBER}", NUMBER),
        ("{LAST}", LAST),
        ("{INPUT}", INPUT),
        ("{REMEMBERED}", REMEMBERED),
        ("{TEXTS}", TEXTS),
        ("{ARGS}", ARGS),
        ("{NEW}", NEW),
    ];
    let fill = |code: String, (name, at): (&str, u32)| code.replace(name, &at.to_string());
    places.into_iter().fold(code.to_owned(), fill)
}
