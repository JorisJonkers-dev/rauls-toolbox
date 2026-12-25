// SPDX-License-Identifier: GPL-3.0-only

//! The actions that every menu needs.

use crate::action::{ActionDef, ActionId, InputContext};
use crate::bridge::MenuStep;

/// The steps in a menu as actions. Their keys are a choice of this engine.
#[must_use]
pub fn menu_actions() -> [ActionDef; 8] {
    [
        (
            MenuStep::Confirm,
            "menu.confirm",
            ["Confirm", "Uses what is marked in a menu."],
            "key:Enter key:NumpadEnter pad:South",
        ),
        (
            MenuStep::Back,
            "menu.back",
            ["Back", "Leaves a menu, or what is open in it."],
            "key:Escape pad:East",
        ),
        (
            MenuStep::Up,
            "menu.up",
            ["Up", "Marks what is above."],
            "key:ArrowUp pad:DPadUp pad:LeftStickY+",
        ),
        (
            MenuStep::Down,
            "menu.down",
            ["Down", "Marks what is below."],
            "key:ArrowDown pad:DPadDown pad:LeftStickY-",
        ),
        (
            MenuStep::Left,
            "menu.left",
            ["Left", "Marks what is to the left."],
            "key:ArrowLeft pad:DPadLeft pad:LeftStickX-",
        ),
        (
            MenuStep::Right,
            "menu.right",
            ["Right", "Marks what is to the right."],
            "key:ArrowRight pad:DPadRight pad:LeftStickX+",
        ),
        (
            MenuStep::Next,
            "menu.next",
            ["Next page", "Goes to the next page of a menu."],
            "key:PageDown pad:RightTrigger",
        ),
        (
            MenuStep::Previous,
            "menu.previous",
            ["Previous page", "Goes to the page before in a menu."],
            "key:PageUp pad:LeftTrigger",
        ),
    ]
    .map(|(step, name, [label, about], defaults)| {
        let id = ActionId::new(name);
        ActionDef::button(id, InputContext::Menu, label, about, defaults).steps(step)
    })
}
