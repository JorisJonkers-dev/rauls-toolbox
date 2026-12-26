// SPDX-License-Identifier: GPL-3.0-only

//! What the systems of this crate ask of the menus.

use nvengine_ui::{MenuId, Owner, UiChange, UiModel, UiPatch, UiRequest};
use nvengine_ui_bevy::{Menus, open};

/// Whether a menu of the engine is open, also below others.
pub fn has(menus: &Menus, menu: &MenuId) -> bool {
    menus.0.has(&Owner::Engine, menu)
}

/// Closes a menu of the engine, when it is open.
pub fn close(menus: &mut Menus, menu: MenuId) {
    if has(menus, &menu) {
        ask(menus, UiRequest::Close(menu));
    }
}

/// Shows a menu of the engine as it is now. It comes up when it is not open.
pub fn show(menus: &mut Menus, menu: UiModel) {
    if has(menus, &menu.id) {
        let patch = UiPatch(vec![UiChange::Put(menu.nodes)]);
        ask(menus, UiRequest::Update(menu.id, patch));
    } else {
        open(menus, menu);
    }
}

fn ask(menus: &mut Menus, request: UiRequest) {
    if let Err(why) = menus.0.handle(&Owner::Engine, request) {
        let why = why.to_string();
        tracing::error!(why, "a menu of the engine is not shown");
    }
}
