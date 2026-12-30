// SPDX-License-Identifier: GPL-3.0-only

//! What is written on the keys that do the steps in a menu. The menus know no device, so they get these names.

use nvengine_input::{
    ActionDef, ActionId, ActionKind, Binding, Control, InputContext, Side, read_bindings,
};
use nvengine_settings::{SettingValue, Settings};
use nvengine_ui::{Device, Keys};

/// Gives the option with the focus the value that it has at first.
pub fn put_back_action() -> ActionDef {
    let about = "Gives the option that is marked in a menu its default.";
    let defaults = "key:KeyR pad:West";
    ActionDef::button(
        put_back_id(),
        InputContext::Menu,
        "Reset option",
        about,
        defaults,
    )
    .told()
}

/// The name of that action.
pub fn put_back_id() -> ActionId {
    ActionId::new("menu.put-back")
}

/// Shows the preview of an option on the whole screen, and leads back from there.
pub fn preview_action() -> ActionDef {
    let about = "Shows the preview of a graphics option on the whole screen.";
    let id = ActionId::new(PREVIEW);
    ActionDef::button(
        id,
        InputContext::Menu,
        "Full screen preview",
        about,
        "key:KeyF pad:North",
    )
    .told()
}

/// Keeps the options that the player tries.
pub fn apply_action() -> ActionDef {
    let about = "Keeps the graphics options that you changed in the settings.";
    let id = ActionId::new(APPLY);
    ActionDef::button(
        id,
        InputContext::Menu,
        "Apply options",
        about,
        "key:KeyE pad:Select",
    )
    .told()
}

/// The names of the two actions.
pub const PREVIEW: &str = "menu.preview";
/// See [`PREVIEW`].
pub const APPLY: &str = "menu.apply";

/// The names of the keys that the player chose, on this device. Who uses the mouse has the keyboard beside it.
pub fn keys(settings: &Settings, device: Device) -> Keys {
    let is_pad = device == Device::Pad;
    let key = |action: &'static str| {
        let name = ActionId::new(action).setting_name();
        let Some(SettingValue::Text(keys)) = settings.value(&name) else {
            return String::new();
        };
        let bindings = read_bindings(keys, ActionKind::Button).unwrap_or_default();
        let mut controls = bindings.into_iter().map(|binding| binding.control);
        let device = if is_pad {
            nvengine_input::Device::Pad
        } else {
            nvengine_input::Device::Key
        };
        let control = controls.find(|control| control.device() == device);
        control.map_or_else(String::new, on_it)
    };
    Keys {
        confirm: key("menu.confirm"),
        back: key("menu.back"),
        up: key("menu.up"),
        down: key("menu.down"),
        left: key("menu.left"),
        right: key("menu.right"),
        previous: key("menu.previous"),
        next: key("menu.next"),
        put_back: key("menu.put-back"),
        preview: key(PREVIEW),
        apply: key(APPLY),
        pad: is_pad,
    }
}

/// What the player reads for the key of this action, on the device that he has in his hands. Nothing when it has none there. A
/// menu shows a key as a box with a sign in it; this is for the middle of a sentence.
#[must_use]
pub fn named(settings: &Settings, device: Device, action: &'static str) -> Option<String> {
    let name = ActionId::new(action).setting_name();
    let Some(SettingValue::Text(keys)) = settings.value(&name) else {
        return None;
    };
    let bindings = read_bindings(keys, ActionKind::Button)
        .or_else(|_| read_bindings(keys, ActionKind::Axis))
        .ok()?;
    let is_pad = device == Device::Pad;
    let mut here = bindings.into_iter().filter(|binding| {
        let of_the_pad = binding.control.device() == nvengine_input::Device::Pad;
        of_the_pad == is_pad
    });
    let binding = here.next()?;
    Some(if is_pad {
        on_it(binding.control)
    } else {
        in_a_word(binding)
    })
}

/// What is on a key or on a button. The names of the buttons of a controller are by their place, because what is on them is not
/// the same on each; the letters are those of the ones that most players of a computer have.
fn on_it(control: Control) -> String {
    let all = control.to_string();
    let name = all.split_once(':').map_or(&*all, |(_, name)| name);
    let short = match name {
        "Enter" | "NumpadEnter" => "\u{21b5}",
        "Escape" => "Esc",
        "ArrowUp" | "DPadUp" => "\u{2191}",
        "ArrowDown" | "DPadDown" => "\u{2193}",
        "ArrowLeft" | "DPadLeft" => "\u{2190}",
        "ArrowRight" | "DPadRight" => "\u{2192}",
        "PageUp" => "PgUp",
        "PageDown" => "PgDn",
        "Delete" => "Del",
        "Backspace" => "Bksp",
        _ => on_a_pad(name).unwrap_or_else(|| bare(name).unwrap_or(name)),
    };
    short.to_owned()
}

/// What is on a key with a letter or a digit.
fn bare(name: &str) -> Option<&str> {
    let mut kinds = ["Key", "Digit"].iter();
    kinds.find_map(|kind| name.strip_prefix(kind))
}

/// What is on a button of a controller, when it is a short word.
fn on_a_pad(name: &str) -> Option<&'static str> {
    let short = match name {
        "South" => "A",
        "East" => "B",
        "West" => "X",
        "North" => "Y",
        "LeftTrigger" => "LB",
        "RightTrigger" => "RB",
        "LeftTrigger2" => "LT",
        "RightTrigger2" => "RT",
        "LeftThumb" => "LS",
        "RightThumb" => "RS",
        _ => return None,
    };
    Some(short)
}

/// The keys of a setting as a player reads them, such as "Enter, Numpad Enter, Pad A". There is nothing to say when the text has
/// something else in it.
pub fn in_words(keys: &str) -> Option<String> {
    let bindings = read_bindings(keys, ActionKind::Axis);
    let bindings = bindings.or_else(|_| read_bindings(keys, ActionKind::Button));
    let words = bindings.ok()?.into_iter().map(in_a_word);
    let words: Vec<_> = words.collect();
    (!words.is_empty()).then(|| words.join(", "))
}

fn in_a_word(binding: Binding) -> String {
    let all = binding.control.to_string();
    let name = all.split_once(':').map_or(&*all, |(_, name)| name);
    let device = binding.control.device();
    let words = match (device, name) {
        (nvengine_input::Device::Pad, name) => in_words_of_a_pad(name, binding.side),
        (nvengine_input::Device::Mouse, name) => format!("Mouse {}", name.to_lowercase()),
        (nvengine_input::Device::Key, "Escape") => "Esc".to_owned(),
        (nvengine_input::Device::Key, name) => on_a_keyboard(name),
    };
    match (device, binding.side) {
        (nvengine_input::Device::Pad, _) | (_, None) => words,
        (_, Some(side)) => format!("{words} {}", sign(side)),
    }
}

/// The words that other games have for a key.
fn on_a_keyboard(name: &str) -> String {
    if let Some(way) = name.strip_prefix("Arrow") {
        return format!("{way} arrow");
    }
    if let Some(key) = name.strip_prefix("Numpad") {
        return format!("Num {key}");
    }
    // There are two of these.
    let mut twice = ["Shift", "Control", "Alt"].into_iter();
    let twice = twice.find_map(|word| Some((word, name.strip_prefix(word)?)));
    match twice {
        Some((word, side)) => format!("{side} {word}"),
        None => apart(bare(name).unwrap_or(name)),
    }
}

fn in_words_of_a_pad(name: &str, side: Option<Side>) -> String {
    let sticks = [("LeftStick", "Left stick"), ("RightStick", "Right stick")];
    let mut sticks = sticks.into_iter();
    let stick = sticks.find_map(|(stick, words)| Some((words, name.strip_prefix(stick)?)));
    if let Some((stick, axis)) = stick {
        let way = match (axis, side) {
            ("Y", Some(Side::More)) => "up",
            ("Y", Some(Side::Less)) => "down",
            ("X", Some(Side::More)) => "right",
            ("X", Some(Side::Less)) => "left",
            (other, _) => other,
        };
        return format!("{stick} {way}");
    }
    let short = on_a_pad(name);
    let short = short.map_or_else(|| apart(name), str::to_owned);
    let sided = side.map_or_else(String::new, |side| format!(" {}", sign(side)));
    match name.strip_prefix("DPad") {
        Some(way) => format!("D-pad {}{sided}", way.to_lowercase()),
        None => format!("Pad {short}{sided}"),
    }
}

const fn sign(side: Side) -> &'static str {
    match side {
        Side::Less => "\u{2212}",
        Side::More => "+",
    }
}

/// The words of a name that begin with a capital letter, with a space between them.
fn apart(name: &str) -> String {
    let mut words = String::new();
    for letter in name.chars() {
        if letter.is_uppercase() && !words.is_empty() {
            words.push(' ');
        }
        words.push(letter);
    }
    words
}

#[cfg(test)]
mod tests {
    use bevy::app::App;
    use nvengine_input::ControlsPlugin;

    use super::*;

    #[test]
    fn the_keys_of_a_setting_are_words() {
        for (keys, words) in [
            (
                "key:Enter key:NumpadEnter pad:South",
                "Enter, Num Enter, Pad A",
            ),
            ("key:Escape pad:Start", "Esc, Pad Start"),
            (
                "key:ArrowUp pad:DPadUp pad:LeftStickY+",
                "Up arrow, D-pad up, Left stick up",
            ),
            ("key:KeyR key:Digit4 key:F10", "R, 4, F10"),
            (
                "key:PageDown key:CapsLock key:Numpad5",
                "Page Down, Caps Lock, Num 5",
            ),
            ("mouse:Left key:ShiftLeft", "Mouse left, Left Shift"),
        ] {
            assert_eq!(in_words(keys).as_deref(), Some(words), "{keys}");
        }
        assert_eq!(in_words(""), None);
        assert_eq!(in_words("key:Nothing"), None);
    }

    #[test]
    fn a_key_has_the_name_that_is_on_it_and_it_is_the_one_that_the_player_chose() {
        let mut app = App::new();
        app.add_plugins(ControlsPlugin);
        nvengine_input::declare_actions(&mut app, [put_back_action()]);
        let mut settings = app.world_mut().resource_mut::<Settings>();
        let on_the_keyboard = keys(&settings, Device::Mouse);
        assert_eq!(on_the_keyboard, keys(&settings, Device::Keyboard));
        assert_eq!(on_the_keyboard.confirm, "\u{21b5}");
        assert_eq!(on_the_keyboard.back, "Esc");
        assert_eq!(on_the_keyboard.left, "\u{2190}");
        assert_eq!(on_the_keyboard.next, "PgDn");
        assert_eq!(on_the_keyboard.put_back, "R");
        let on_the_pad = keys(&settings, Device::Pad);
        assert_eq!(on_the_pad.confirm, "A");
        assert_eq!(on_the_pad.previous, "LB");
        let chosen = SettingValue::Text("key:Digit4 pad:Start".to_owned());
        settings.set("input.bind.menu.put-back", chosen).unwrap();
        assert_eq!(keys(&settings, Device::Keyboard).put_back, "4");
        // A step without a key on this device has no name.
        let chosen = SettingValue::Text("pad:Start".to_owned());
        settings.set("input.bind.menu.put-back", chosen).unwrap();
        assert_eq!(keys(&settings, Device::Keyboard).put_back, "");
        assert_eq!(keys(&settings, Device::Pad).put_back, "Start");
    }
}
