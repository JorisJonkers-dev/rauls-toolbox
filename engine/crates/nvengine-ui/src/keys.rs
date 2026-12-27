// SPDX-License-Identifier: GPL-3.0-only

//! What is written on the keys that do the steps in a menu, for whoever tells the player which one to press.

/// The name of the key for each step, as it is on the device that the player used last. A step without a key has an empty one.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(missing_docs, reason = "each is what its name says")]
pub struct Keys {
    pub confirm: String,
    pub back: String,
    pub up: String,
    pub down: String,
    pub left: String,
    pub right: String,
    pub previous: String,
    pub next: String,
    pub put_back: String,
    pub preview: String,
    pub apply: String,
    /// Whether that device is a controller.
    pub pad: bool,
}

impl Keys {
    /// None has a name yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            confirm: String::new(),
            back: String::new(),
            up: String::new(),
            down: String::new(),
            left: String::new(),
            right: String::new(),
            previous: String::new(),
            next: String::new(),
            put_back: String::new(),
            preview: String::new(),
            apply: String::new(),
            pad: false,
        }
    }
}

impl Default for Keys {
    fn default() -> Self {
        Self::new()
    }
}
