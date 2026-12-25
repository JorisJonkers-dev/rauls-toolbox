// SPDX-License-Identifier: GPL-3.0-only

//! The pause menu of the engine.

use nvengine_ui::parts::{button, column, text};
use nvengine_ui::{Look, MenuId, Texts, UiAction, UiModel};

/// Closes the menu.
pub const GO_ON: &str = "pause.go-on";
/// Opens the settings page.
pub const SETTINGS: &str = "pause.settings";
/// Ends the engine.
pub const LEAVE: &str = "pause.leave";

/// The name of the menu.
#[must_use]
pub fn id() -> MenuId {
    "pause".into()
}

/// The menu.
#[must_use]
pub fn menu(texts: &Texts) -> UiModel {
    let act = |id: &str, on_it: &str| button(id, on_it, UiAction::new(id));
    let all = [
        text("title", Look::Title, texts.paused),
        act(GO_ON, texts.go_on),
        act(SETTINGS, texts.settings),
        act(LEAVE, texts.leave),
    ];
    UiModel::new(id(), column("all", all))
}
