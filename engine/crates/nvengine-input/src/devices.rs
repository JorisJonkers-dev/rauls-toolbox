// SPDX-License-Identifier: GPL-3.0-only

//! What the devices tell Bevy, as [`RawInput`].

use bevy::ecs::message::MessageReader;
use bevy::ecs::system::SystemParam;
use bevy::input::gamepad::GamepadEvent;
use bevy::input::keyboard::{KeyboardFocusLost, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseMotion};

use crate::control::{Control, Device, RawInput};

/// Everything that a device can tell. Bevy keeps what one kind of device tells in its order, and
/// says nothing about the order between two kinds.
#[derive(SystemParam)]
pub struct Devices<'w, 's> {
    keys: MessageReader<'w, 's, KeyboardInput>,
    keyboard_lost: MessageReader<'w, 's, KeyboardFocusLost>,
    mouse_buttons: MessageReader<'w, 's, MouseButtonInput>,
    mouse_moves: MessageReader<'w, 's, MouseMotion>,
    pads: MessageReader<'w, 's, GamepadEvent>,
}

impl Devices<'_, '_> {
    /// What was told since the last call: that of the keyboard first, then the buttons and the way of
    /// the mouse, then that of the controllers. A key that this engine does not know is left out.
    pub fn read(&mut self) -> Vec<RawInput> {
        let mut told = Vec::new();
        for key in self.keys.read() {
            told.extend(button(Device::Key, &key.key_code, key.state.is_pressed()));
        }
        if self.keyboard_lost.read().count() > 0 {
            // Another window has the keyboard, so nobody tells when a key goes up.
            told.extend([Device::Key, Device::Mouse].map(RawInput::Gone));
        }
        for mouse in self.mouse_buttons.read() {
            told.extend(button(
                Device::Mouse,
                &mouse.button,
                mouse.state.is_pressed(),
            ));
        }
        for way in self.mouse_moves.read() {
            for (name, by) in [("X", way.delta.x), ("Y", way.delta.y)] {
                let control = Control::find(Device::Mouse, name);
                told.extend(control.map(|control| RawInput::Moved { control, by }));
            }
        }
        for pad in self.pads.read() {
            told.extend(match pad {
                GamepadEvent::Connection(change) => {
                    change.disconnected().then_some(RawInput::Gone(Device::Pad))
                }
                GamepadEvent::Button(change) => {
                    button(Device::Pad, &change.button, change.state.is_pressed())
                }
                GamepadEvent::Axis(change) => {
                    let control = named(Device::Pad, &change.axis);
                    let at = change.value;
                    control.map(|control| RawInput::Stick { control, at })
                }
            });
        }
        told
    }
}

/// The control with the name that Bevy has for it. The names are the same, and a test holds them to
/// that.
fn named(device: Device, name: &impl std::fmt::Debug) -> Option<Control> {
    Control::find(device, &format!("{name:?}"))
}

fn button(device: Device, name: &impl std::fmt::Debug, down: bool) -> Option<RawInput> {
    let control = named(device, name)?;
    Some(RawInput::Button { control, down })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bevy::input::gamepad::{GamepadAxis, GamepadButton};
    use bevy::input::keyboard::KeyCode;
    use bevy::input::mouse::MouseButton;
    use bevy::reflect::Typed;

    use super::*;

    fn names_of<T: Typed>() -> BTreeSet<&'static str> {
        let of_bevy = T::type_info().as_enum().unwrap().variant_names();
        of_bevy.iter().copied().collect()
    }

    #[test]
    fn bevy_has_every_name_that_a_binding_can_have() {
        let [keys, _] = Device::Key.names();
        let [mouse, _] = Device::Mouse.names();
        let [buttons, axes] = Device::Pad.names();
        for (ours, of_bevy) in [
            (keys, names_of::<KeyCode>()),
            (mouse, names_of::<MouseButton>()),
            (buttons, names_of::<GamepadButton>()),
            (axes, names_of::<GamepadAxis>()),
        ] {
            let unknown: Vec<_> = ours
                .iter()
                .filter(|name| !of_bevy.contains(*name))
                .collect();
            assert_eq!(unknown, [""; 0].iter().collect::<Vec<_>>());
            assert_eq!(ours.iter().collect::<BTreeSet<_>>().len(), ours.len());
        }
    }

    #[test]
    fn a_name_of_bevy_is_the_name_of_a_control() {
        let key = |code: KeyCode| named(Device::Key, &code).map(|control| control.to_string());
        assert_eq!(key(KeyCode::KeyA).as_deref(), Some("key:KeyA"));
        assert_eq!(key(KeyCode::MediaStop), None);
        let button = named(Device::Mouse, &MouseButton::Other(7));
        assert_eq!(button, None);
    }
}
