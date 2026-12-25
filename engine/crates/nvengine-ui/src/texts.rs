// SPDX-License-Identifier: GPL-3.0-only

//! The engine's own texts, one table for each language.

/// Every text that the engine itself puts on the screen. A language is one more table, and the compiler
/// says when a text is missing in it. The texts of a mod are in the mod.
#[derive(Debug, PartialEq, Eq)]
#[allow(missing_docs, reason = "each is what its name says")]
pub struct Texts {
    // The pause menu.
    pub paused: &'static str,
    pub go_on: &'static str,
    pub settings: &'static str,
    pub leave: &'static str,
    // The settings page.
    pub back: &'static str,
    pub group_input: &'static str,
    pub group_loop: &'static str,
    pub group_sky: &'static str,
    pub group_ui: &'static str,
    pub use_defaults: &'static str,
    pub use_defaults_about: &'static str,
    pub next_load: &'static str,
    pub next_start: &'static str,
    pub of_a_saved_game: &'static str,
    pub too_long: &'static str,
    pub does_not_fit: &'static str,
    // The keyboard on the screen.
    pub shift: &'static str,
    pub space: &'static str,
    pub erase: &'static str,
    pub done: &'static str,
    pub cancel: &'static str,
    // What a part is and how it stands. The plain text says it, and the screen too where it is not drawn.
    pub on: &'static str,
    pub off: &'static str,
    pub button: &'static str,
    pub switch: &'static str,
    pub slider: &'static str,
    pub choice: &'static str,
    pub field: &'static str,
    pub page: &'static str,
    pub empty: &'static str,
    pub cannot_be_used: &'static str,
    /// Stands before the name of the mod whose menu it is.
    pub of_mod: &'static str,
}

/// English, which every other language falls back to.
pub const ENGLISH: Texts = Texts {
    paused: "Paused",
    go_on: "Go on",
    settings: "Settings",
    leave: "Leave the game",
    back: "Back",
    group_input: "Keys",
    group_loop: "Speed",
    group_sky: "Sky",
    group_ui: "Menus",
    use_defaults: "Use the defaults",
    use_defaults_about: "Sets everything on this page back to how it was at first.",
    next_load: "Counts from the next load of a game.",
    next_start: "Counts from the next start.",
    of_a_saved_game: "It belongs to a saved game.",
    too_long: "It is too long to be changed here.",
    does_not_fit: "This does not fit",
    shift: "Shift",
    space: "Space",
    erase: "Erase",
    done: "Done",
    cancel: "Cancel",
    on: "On",
    off: "Off",
    button: "button",
    switch: "switch",
    slider: "slider",
    choice: "choice",
    field: "text field",
    page: "page",
    empty: "empty",
    cannot_be_used: "cannot be used now",
    of_mod: "Mod",
};
