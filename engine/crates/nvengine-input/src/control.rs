// SPDX-License-Identifier: GPL-3.0-only

//! The keys, buttons, sticks and movements that a player has, and how they are written.

use std::fmt;
use std::str::FromStr;

/// What a player holds in the hands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Device {
    /// The keyboard.
    Key,
    /// The mouse.
    Mouse,
    /// A controller. When there are two, they count as one.
    Pad,
}

/// The keys by their place on the keyboard, whatever is printed on them. The names are those of the
/// W3C recommendation on the `code` values of keyboard events.
const KEYS: &[&str] = &[
    "KeyA",
    "KeyB",
    "KeyC",
    "KeyD",
    "KeyE",
    "KeyF",
    "KeyG",
    "KeyH",
    "KeyI",
    "KeyJ",
    "KeyK",
    "KeyL",
    "KeyM",
    "KeyN",
    "KeyO",
    "KeyP",
    "KeyQ",
    "KeyR",
    "KeyS",
    "KeyT",
    "KeyU",
    "KeyV",
    "KeyW",
    "KeyX",
    "KeyY",
    "KeyZ",
    "Digit0",
    "Digit1",
    "Digit2",
    "Digit3",
    "Digit4",
    "Digit5",
    "Digit6",
    "Digit7",
    "Digit8",
    "Digit9",
    "Backquote",
    "Minus",
    "Equal",
    "BracketLeft",
    "BracketRight",
    "Backslash",
    "Semicolon",
    "Quote",
    "Comma",
    "Period",
    "Slash",
    "IntlBackslash",
    "IntlRo",
    "IntlYen",
    "Enter",
    "Escape",
    "Space",
    "Tab",
    "Backspace",
    "CapsLock",
    "ShiftLeft",
    "ShiftRight",
    "ControlLeft",
    "ControlRight",
    "AltLeft",
    "AltRight",
    "ContextMenu",
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "Insert",
    "Delete",
    "Home",
    "End",
    "PageUp",
    "PageDown",
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "F10",
    "F11",
    "F12",
    "F13",
    "F14",
    "F15",
    "F16",
    "F17",
    "F18",
    "F19",
    "F20",
    "F21",
    "F22",
    "F23",
    "F24",
    "PrintScreen",
    "ScrollLock",
    "Pause",
    "NumLock",
    "Numpad0",
    "Numpad1",
    "Numpad2",
    "Numpad3",
    "Numpad4",
    "Numpad5",
    "Numpad6",
    "Numpad7",
    "Numpad8",
    "Numpad9",
    "NumpadAdd",
    "NumpadSubtract",
    "NumpadMultiply",
    "NumpadDivide",
    "NumpadDecimal",
    "NumpadComma",
    "NumpadEqual",
    "NumpadEnter",
];

const MOUSE_BUTTONS: &[&str] = &["Left", "Right", "Middle", "Back", "Forward"];

/// How far the mouse moved: to the right and down.
const MOUSE_AXES: &[&str] = &["X", "Y"];

/// The buttons of a controller by their place, because every maker prints something else on them.
const PAD_BUTTONS: &[&str] = &[
    "South",
    "East",
    "North",
    "West",
    "LeftTrigger",
    "LeftTrigger2",
    "RightTrigger",
    "RightTrigger2",
    "Select",
    "Start",
    "Mode",
    "LeftThumb",
    "RightThumb",
    "DPadUp",
    "DPadDown",
    "DPadLeft",
    "DPadRight",
];

/// Where a stick stands, from -1 to 1: to the right and up.
const PAD_AXES: &[&str] = &["LeftStickX", "LeftStickY", "RightStickX", "RightStickY"];

impl Device {
    /// Every device.
    pub const ALL: [Self; 3] = [Self::Key, Self::Mouse, Self::Pad];

    const fn word(self) -> &'static str {
        match self {
            Self::Key => "key",
            Self::Mouse => "mouse",
            Self::Pad => "pad",
        }
    }

    /// The names of what the device has: first the buttons, then the axes.
    pub(crate) const fn names(self) -> [&'static [&'static str]; 2] {
        match self {
            Self::Key => [KEYS, &[]],
            Self::Mouse => [MOUSE_BUTTONS, MOUSE_AXES],
            Self::Pad => [PAD_BUTTONS, PAD_AXES],
        }
    }
}

/// A key, a button, a direction of the mouse or a direction of a stick. It is written `key:Enter`,
/// `mouse:X` or `pad:South`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Control {
    device: Device,
    name: &'static str,
    is_axis: bool,
}

impl Control {
    /// The control of a device with this name, when it has one.
    #[must_use]
    pub fn find(device: Device, name: &str) -> Option<Self> {
        let [buttons, axes] = device.names();
        let named = |list: &'static [&'static str], is_axis| {
            let name = list.iter().find(|known| **known == name)?;
            Some(Self {
                device,
                name,
                is_axis,
            })
        };
        named(buttons, false).or_else(|| named(axes, true))
    }

    /// The device that has it.
    #[must_use]
    pub const fn device(self) -> Device {
        self.device
    }

    /// Whether it is an axis: a direction of the mouse or of a stick, and nothing that is pressed.
    #[must_use]
    pub const fn is_axis(self) -> bool {
        self.is_axis
    }
}

impl fmt::Display for Control {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.device.word(), self.name)
    }
}

impl FromStr for Control {
    type Err = NotABinding;

    fn from_str(text: &str) -> Result<Self, NotABinding> {
        let not_one = || NotABinding::Unknown(text.to_owned());
        let (word, name) = text.split_once(':').ok_or_else(not_one)?;
        let device = Device::ALL.into_iter().find(|device| device.word() == word);
        Self::find(device.ok_or_else(not_one)?, name).ok_or_else(not_one)
    }
}

/// One of the two directions of an axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    /// Below the middle, written `-`.
    Less,
    /// Above the middle, written `+`.
    More,
}

/// What does an action: a [`Control`], and a [`Side`] where a button and an axis meet.
///
/// - `key:Enter` presses a button action.
/// - `pad:LeftStickY` moves an axis action.
/// - `pad:LeftStickY+` presses a button action while the stick is up.
/// - `key:KeyW+` moves an axis action to its upper end while the key is down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Binding {
    /// What the player uses.
    pub control: Control,
    /// Which direction, of the stick that presses or of the axis that a button moves.
    pub side: Option<Side>,
}

/// What an action is: something that is pressed, or something that has a direction and a strength.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActionKind {
    /// Pressed and released.
    Button,
    /// From -1 to 1, or as far as the mouse goes.
    Axis,
}

/// Why something is no binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotABinding {
    /// There is no such key, button or axis.
    Unknown(String),
    /// It cannot do an action of this kind.
    Kind(Binding, ActionKind),
}

impl fmt::Display for NotABinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(text) => write!(f, "`{text}` is no key, button or axis"),
            Self::Kind(binding, ActionKind::Button) if binding.control.device == Device::Mouse => {
                write!(
                    f,
                    "`{binding}` cannot press something, because the mouse has no rest"
                )
            }
            Self::Kind(binding, ActionKind::Button) if binding.control.is_axis => write!(
                f,
                "`{binding}` cannot press something without a direction, `+` or `-`"
            ),
            Self::Kind(binding, ActionKind::Axis) if !binding.control.is_axis => write!(
                f,
                "`{binding}` cannot move something without a direction, `+` or `-`"
            ),
            Self::Kind(binding, _) => write!(f, "`{binding}` has a direction too many"),
        }
    }
}

impl std::error::Error for NotABinding {}

impl Binding {
    /// Looks whether this can do an action of a kind.
    ///
    /// # Errors
    ///
    /// Returns [`NotABinding::Kind`] when it cannot.
    pub fn fits(self, kind: ActionKind) -> Result<Self, NotABinding> {
        let needs_side = self.control.is_axis != (kind == ActionKind::Axis);
        // The mouse stands nowhere, so there is no side on which it stays.
        let has_no_rest = self.control.is_axis
            && self.control.device == Device::Mouse
            && kind == ActionKind::Button;
        if has_no_rest || needs_side != self.side.is_some() {
            Err(NotABinding::Kind(self, kind))
        } else {
            Ok(self)
        }
    }

    /// Whether both need the same thing from the player: the same button, or a side of a stick that
    /// the other one needs too.
    #[must_use]
    pub fn meets(self, other: Self) -> bool {
        let apart = self.control.is_axis
            && matches!((self.side, other.side), (Some(one), Some(two)) if one != two);
        self.control == other.control && !apart
    }
}

impl fmt::Display for Binding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.control.fmt(f)?;
        f.write_str(match self.side {
            None => "",
            Some(Side::Less) => "-",
            Some(Side::More) => "+",
        })
    }
}

impl FromStr for Binding {
    type Err = NotABinding;

    fn from_str(text: &str) -> Result<Self, NotABinding> {
        let sides = [('-', Side::Less), ('+', Side::More)];
        let with_side = |(sign, side)| Some((text.strip_suffix(sign)?, Some(side)));
        let (control, side) = sides
            .into_iter()
            .find_map(with_side)
            .unwrap_or((text, None));
        let control = control.parse();
        let control = control.map_err(|_| NotABinding::Unknown(text.to_owned()))?;
        Ok(Self { control, side })
    }
}

/// Reads the bindings of an action, with spaces between them. No binding at all is right too: then
/// nothing does the action.
///
/// # Errors
///
/// Returns [`NotABinding`] for the first word that is none or does not fit the kind.
pub fn read_bindings(text: &str, kind: ActionKind) -> Result<Vec<Binding>, NotABinding> {
    let words = text.split_whitespace();
    let mut bindings = Vec::new();
    for word in words {
        let binding = word.parse::<Binding>()?.fits(kind)?;
        if !bindings.contains(&binding) {
            bindings.push(binding);
        }
    }
    Ok(bindings)
}

/// Writes bindings as [`read_bindings`] reads them.
#[must_use]
pub fn write_bindings(bindings: &[Binding]) -> String {
    let words: Vec<_> = bindings.iter().map(ToString::to_string).collect();
    words.join(" ")
}

/// What a device tells.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RawInput {
    /// A key or a button goes down or up. Down again without up between says nothing.
    Button {
        /// Which one.
        control: Control,
        /// Whether it is down now.
        down: bool,
    },
    /// A stick stands somewhere else now, from -1 to 1.
    Stick {
        /// Which direction of which stick.
        control: Control,
        /// Where it stands.
        at: f32,
    },
    /// The mouse moved.
    Moved {
        /// In which direction.
        control: Control,
        /// How far, since it last told.
        by: f32,
    },
    /// The device is not heard any more: a controller was taken off, or another window has the
    /// keyboard. Nothing of it is held then.
    Gone(Device),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding(text: &str) -> Binding {
        text.parse().unwrap()
    }

    #[test]
    fn every_control_is_read_as_it_is_written() {
        for device in Device::ALL {
            let [buttons, axes] = device.names();
            for (name, is_axis) in [(buttons, false), (axes, true)]
                .into_iter()
                .flat_map(|(names, is_axis)| names.iter().map(move |name| (name, is_axis)))
            {
                let control = Control::find(device, name).unwrap();
                assert_eq!((control.device(), control.is_axis()), (device, is_axis));
                for side in [None, Some(Side::Less), Some(Side::More)] {
                    let binding = Binding { control, side };
                    assert_eq!(binding.to_string().parse(), Ok(binding));
                }
            }
        }
    }

    #[test]
    fn what_is_no_control_is_named() {
        for text in [
            "",
            "Enter",
            "key:",
            "key:enter",
            "keys:Enter",
            "pad:Enter",
            "key:Enter++",
        ] {
            let refused = text.parse::<Binding>().unwrap_err();
            assert_eq!(refused, NotABinding::Unknown(text.to_owned()));
            let told = format!("`{text}` is no key, button or axis");
            assert_eq!(refused.to_string(), told);
        }
    }

    #[test]
    fn a_binding_has_a_direction_where_a_button_and_an_axis_meet() {
        use ActionKind::{Axis, Button};
        for (text, kind, refused) in [
            ("key:KeyW", Button, ""),
            (
                "key:KeyW",
                Axis,
                "cannot move something without a direction",
            ),
            ("key:KeyW+", Button, "has a direction too many"),
            ("key:KeyW+", Axis, ""),
            (
                "pad:LeftStickY",
                Button,
                "cannot press something without a direction",
            ),
            ("pad:LeftStickY", Axis, ""),
            ("pad:LeftStickY-", Button, ""),
            ("pad:LeftStickY-", Axis, "has a direction too many"),
            ("mouse:X", Axis, ""),
            ("mouse:X", Button, "because the mouse has no rest"),
            ("mouse:X+", Button, "because the mouse has no rest"),
            ("mouse:Left", Button, ""),
        ] {
            let read = read_bindings(text, kind);
            match read {
                Ok(read) => assert_eq!((refused, write_bindings(&read)), ("", text.to_owned())),
                Err(error) => {
                    let error = error.to_string();
                    assert!(!refused.is_empty() && error.contains(refused), "{error}");
                }
            }
        }
        let twice = read_bindings("  key:KeyW pad:South key:KeyW", Button).unwrap();
        assert_eq!(write_bindings(&twice), "key:KeyW pad:South");
        assert_eq!(read_bindings(" ", Axis), Ok(Vec::new()));
    }

    #[test]
    fn two_sides_of_a_stick_are_apart_and_a_key_is_one_whatever_it_does() {
        for (one, other, meets) in [
            ("key:KeyW", "key:KeyW", true),
            ("key:KeyW", "key:KeyS", false),
            ("key:KeyW+", "key:KeyW-", true),
            ("key:KeyW", "key:KeyW-", true),
            ("pad:LeftStickY+", "pad:LeftStickY-", false),
            ("pad:LeftStickY+", "pad:LeftStickY+", true),
            ("pad:LeftStickY", "pad:LeftStickY-", true),
            ("pad:LeftStickY", "pad:LeftStickX", false),
        ] {
            let (one, other) = (binding(one), binding(other));
            assert_eq!(one.meets(other), meets, "{one} {other}");
            assert_eq!(other.meets(one), meets, "{other} {one}");
        }
    }
}
