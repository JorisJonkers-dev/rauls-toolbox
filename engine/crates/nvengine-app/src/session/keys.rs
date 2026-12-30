// SPDX-License-Identifier: GPL-3.0-only

//! The keys that save and load without a menu, and how many of those saves stay.

use bevy::ecs::message::MessageWriter;
use bevy::ecs::system::Res;
use nvengine_input::{Act, ActionChange, ActionDef, ActionId, Acts, InputContext};
use nvengine_loop::Saves;
use nvengine_settings::{SettingDef, SettingKey, Settings};
use nvengine_ui::screens::load;
use nvengine_ui_bevy::{Answered, Menus};
use nvsim_save::SaveKind;

use super::{Session, shelf};

/// Saves the game while somebody plays.
const QUICKSAVE: &str = "save.quicksave";
/// Loads the newest save of the character that is played.
const QUICKLOAD: &str = "save.quickload";

/// How many quicksaves a character has.
const QUICKSAVES: SettingKey<i64> = SettingKey::new("save.quicksaves");
/// How many autosaves a character has.
const AUTOSAVES: SettingKey<i64> = SettingKey::new("save.autosaves");

/// The two actions. Their keys are a choice of this engine.
pub fn actions() -> [ActionDef; 2] {
    let key = |id, name, about, key| {
        ActionDef::button(ActionId::new(id), InputContext::Play, name, about, key).told()
    };
    [
        key(
            QUICKSAVE,
            "Quicksave",
            "Saves the game without a menu. Every character has quicksaves of its own.",
            "key:F5",
        ),
        key(
            QUICKLOAD,
            "Quickload",
            "Loads the newest save of the character that you play.",
            "key:F9",
        ),
    ]
}

/// The two settings.
pub fn defs() -> [SettingDef; 2] {
    [
        SettingDef::number(
            QUICKSAVES,
            "Quicksaves per character",
            "How many quicksaves a character has. When there are more, the oldest one is replaced.",
            1..=50,
            3,
        ),
        SettingDef::number(
            AUTOSAVES,
            "Autosaves per character",
            "The game saves by itself when you go through a door into another place. This is how many \
             of these saves a character has before the oldest one is replaced. With 0 there are none.",
            0..=50,
            3,
        ),
    ]
}

/// How many saves of this kind a character has. By hand there are as many as the player makes.
pub fn kept(settings: &Settings, kind: SaveKind) -> u32 {
    match kind {
        SaveKind::ByHand => u32::MAX,
        SaveKind::Quick => u32::try_from(settings.get(QUICKSAVES)).unwrap_or(1),
        SaveKind::Auto => autosaves(settings),
    }
}

/// How many autosaves a character has.
pub fn autosaves(settings: &Settings) -> u32 {
    u32::try_from(settings.get(AUTOSAVES)).unwrap_or_default()
}

/// Whether the key for this was pressed.
fn is_pressed(acts: &Acts, name: &'static str) -> bool {
    let pressed = Act::Change(ActionId::new(name), ActionChange::Pressed);
    acts.0.contains(&pressed)
}

/// Whether the player wants a quicksave.
pub fn saves(acts: &Acts) -> bool {
    is_pressed(acts, QUICKSAVE)
}

/// The key that loads does what the entry of the menu does with the newest save, so the player sees the same loading screen.
pub fn load(
    acts: Res<'_, Acts>,
    saves: Res<'_, Saves>,
    session: Res<'_, Session>,
    menus: Res<'_, Menus>,
    mut answers: MessageWriter<'_, Answered>,
) {
    let Some(played) = &session.played else {
        return;
    };
    if is_pressed(&acts, QUICKLOAD)
        && let Some(newest) = shelf::newest(&saves, Some(played.id))
    {
        let wish = load::Wish::Load(newest.to_string());
        answers.write(Answered(wish.answer(menus.0.player())));
    }
}
