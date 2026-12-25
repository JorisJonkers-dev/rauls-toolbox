// SPDX-License-Identifier: GPL-3.0-only

//! Components for the tests, made from text. [`FRAME`] has everything that a mod needs around its
//! own code: the types of `mod.wit`, what it wants and what it has.

/// A component with places for the module of a test. That module has the memory `memory`, can call
/// `$call`, `$log` and the four functions that give a number, and has to export the four functions
/// of a mod. What the engine hands over is put behind `{heap}`.
const FRAME: &str = include_str!("frame.wat");

/// A component whose module has this body and starts with so many pages of memory.
pub fn component(pages: u32, heap: u32, body: &str) -> Vec<u8> {
    let text = text(pages, heap, body);
    wat::parse_str(&text).unwrap_or_else(|error| panic!("{error}"))
}

/// The same as text.
pub fn text(pages: u32, heap: u32, body: &str) -> String {
    let text = FRAME.replace("{pages}", &pages.to_string());
    let text = text.replace("{heap}", &heap.to_string());
    text.replace("{body}", body)
}
