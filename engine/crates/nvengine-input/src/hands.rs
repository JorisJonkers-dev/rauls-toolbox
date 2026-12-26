// SPDX-License-Identifier: GPL-3.0-only

//! What the player does that is no action: writing, pointing and turning the wheel.

use bevy::app::{App, Plugin, Update};
use bevy::ecs::message::MessageReader;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{ResMut, SystemParam};
use bevy::input::gamepad::GamepadEvent;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseButton, MouseButtonInput, MouseScrollUnit, MouseWheel};
use bevy::window::CursorMoved;
use nvengine_loop::Stage;

use crate::control::Device;
use crate::held::PRESSES;

/// What the player did in this frame for a menu or a field, beside the actions. It is written in [`Stage::Input`] and
/// holds for the rest of the frame.
///
/// None of it becomes a command, whatever the player is doing, and no [`Recording`](crate::Recording) has it. How far
/// the mouse goes, for a view that turns, is an action.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
// state: presentation
pub struct Hands {
    /// The devices that the player used, each once. One that is only there, or a stick that is near the middle, is not
    /// used.
    pub used: Vec<Device>,
    /// What the player wrote, in its order. A key that is held repeats its letter.
    pub typed: Vec<Typed>,
    /// What the player did with the mouse: where it is, then the button, then the wheel. Bevy says nothing about the
    /// order between the three.
    pub mouse: Vec<Pointed>,
}

/// What a key does where the player writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Typed {
    /// It writes this, as the layout of the keyboard has it.
    Text(String),
    /// It takes away the letter before.
    Erase,
    /// It keeps what was written. The key that is still down from before does not.
    Keep,
    /// It leaves what was there before.
    Leave,
}

/// What the player did with the mouse. A place is that in the window from its upper left corner, in the unit of the
/// window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pointed {
    /// It is at this place now.
    At([f32; 2]),
    /// Its first button went down.
    Press,
    /// Its first button went up.
    Release,
    /// Its wheel turned down by so many lines, or up when it is less than nothing.
    Lines(f32),
    /// The same in the unit of the window, from a device that tells it that exactly.
    Way(f32),
}

/// What a device tells Bevy beside its controls.
#[derive(SystemParam)]
struct Told<'w, 's> {
    keys: MessageReader<'w, 's, KeyboardInput>,
    pads: MessageReader<'w, 's, GamepadEvent>,
    places: MessageReader<'w, 's, CursorMoved>,
    buttons: MessageReader<'w, 's, MouseButtonInput>,
    wheel: MessageReader<'w, 's, MouseWheel>,
}

fn look(mut told: Told<'_, '_>, mut hands: ResMut<'_, Hands>) {
    let keys = told.keys.read().filter(|key| key.state.is_pressed());
    let keys: Vec<_> = keys.map(typed).collect();
    let is_pad = told.pads.read().filter(|event| is_used(event)).count() > 0;

    let place = told.places.read().last();
    let place = place.map(|moved| Pointed::At(moved.position.to_array()));
    let buttons = told.buttons.read();
    let buttons = buttons.filter(|button| button.button == MouseButton::Left);
    let buttons = buttons.map(|button| {
        if button.state.is_pressed() {
            Pointed::Press
        } else {
            Pointed::Release
        }
    });
    let wheel = told.wheel.read().map(|wheel| match wheel.unit {
        MouseScrollUnit::Line => Pointed::Lines(-wheel.y),
        MouseScrollUnit::Pixel => Pointed::Way(-wheel.y),
    });
    let mouse: Vec<_> = place.into_iter().chain(buttons).chain(wheel).collect();

    let used = [
        (Device::Key, !keys.is_empty()),
        (Device::Mouse, !mouse.is_empty()),
        (Device::Pad, is_pad),
    ];
    let used = used.into_iter().filter(|(_, is_used)| *is_used);
    *hands = Hands {
        used: used.map(|(device, _)| device).collect(),
        typed: keys.into_iter().flatten().collect(),
        mouse,
    };
}

/// What a key that goes down does in a field.
fn typed(key: &KeyboardInput) -> Option<Typed> {
    match &key.logical_key {
        Key::Enter => (!key.repeat).then_some(Typed::Keep),
        Key::Escape => (!key.repeat).then_some(Typed::Leave),
        Key::Backspace => Some(Typed::Erase),
        _ => key
            .text
            .as_ref()
            .map(|text| Typed::Text(text.as_str().to_owned())),
    }
}

/// Whether the player did something with the controller, and did not only connect it.
fn is_used(event: &GamepadEvent) -> bool {
    match event {
        GamepadEvent::Connection(_) => false,
        GamepadEvent::Button(button) => button.state.is_pressed(),
        GamepadEvent::Axis(axis) => axis.value.abs() > PRESSES,
    }
}

/// Writes [`Hands`] in [`Stage::Input`].
#[derive(Debug, Clone, Copy, Default)]
pub struct HandsPlugin;

impl Plugin for HandsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hands>()
            // What opens a window has it too. Without a window nobody points.
            .add_message::<CursorMoved>()
            .add_systems(Update, look.in_set(Stage::Input));
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::entity::Entity;
    use bevy::ecs::message::Message;
    use bevy::input::ButtonState;
    use bevy::input::gamepad::{
        GamepadAxis, GamepadAxisChangedEvent, GamepadButton, GamepadButtonChangedEvent,
        GamepadConnection, GamepadConnectionEvent,
    };
    use bevy::input::keyboard::KeyCode;
    use bevy::input::touch::TouchPhase;
    use nvengine_loop::LoopPlugins;

    use super::*;
    use crate::plugin::InputPlugins;

    /// Nobody asks which window or which controller it was.
    const ANY: Entity = Entity::PLACEHOLDER;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((LoopPlugins, InputPlugins));
        app
    }

    /// What the next frame says after a device told this.
    fn after(app: &mut App, told: impl IntoIterator<Item = impl Message>) -> Hands {
        for message in told {
            app.world_mut().write_message(message);
        }
        app.update();
        app.world().resource::<Hands>().clone()
    }

    fn key(logical_key: Key, text: Option<&str>, repeat: bool) -> KeyboardInput {
        KeyboardInput {
            key_code: KeyCode::KeyA,
            logical_key,
            state: ButtonState::Pressed,
            text: text.map(Into::into),
            repeat,
            window: ANY,
        }
    }

    #[test]
    fn a_key_writes_or_ends_the_writing() {
        let mut app = app();
        let letter = || key(Key::Character("a".into()), Some("\u{e4}"), false);
        let up = KeyboardInput {
            state: ButtonState::Released,
            ..letter()
        };
        let keys = [
            letter(),
            up.clone(),
            key(Key::Space, Some(" "), true),
            key(Key::Shift, None, false),
            key(Key::Backspace, Some("\u{8}"), true),
            // The key that began the writing is still down and repeats itself.
            key(Key::Enter, Some("\r"), true),
            key(Key::Enter, Some("\r"), false),
            key(Key::Escape, None, false),
        ];
        let text = |text: &str| Typed::Text(text.to_owned());
        let hands = after(&mut app, keys);
        assert_eq!(
            hands.typed,
            [
                text("\u{e4}"),
                text(" "),
                Typed::Erase,
                Typed::Keep,
                Typed::Leave
            ]
        );
        assert_eq!(hands.used, [Device::Key]);
        // The next frame has nothing of it, and a key that goes up does nothing.
        assert_eq!(after(&mut app, [up]), Hands::default());
        // A key without a letter is used all the same.
        let hands = after(&mut app, [key(Key::ArrowUp, None, false)]);
        assert_eq!((hands.used, hands.typed), (vec![Device::Key], vec![]));
    }

    #[test]
    fn a_mouse_has_one_place_in_a_frame_and_then_its_button_and_its_wheel() {
        let mut app = app();
        let at = |x: f32| CursorMoved {
            window: ANY,
            position: [x, 2.0].into(),
            delta: None,
        };
        let button = |button, state| MouseButtonInput {
            button,
            state,
            window: ANY,
        };
        let turned = |unit, y| MouseWheel {
            unit,
            x: 9.0,
            y,
            window: ANY,
            phase: TouchPhase::Moved,
        };
        let world = app.world_mut();
        world.write_message_batch([
            turned(MouseScrollUnit::Line, 1.0),
            turned(MouseScrollUnit::Pixel, -30.0),
        ]);
        world.write_message_batch([
            button(MouseButton::Left, ButtonState::Pressed),
            button(MouseButton::Right, ButtonState::Pressed),
            button(MouseButton::Left, ButtonState::Released),
        ]);
        let hands = after(&mut app, [at(1.0), at(5.0)]);
        let did = [
            Pointed::At([5.0, 2.0]),
            Pointed::Press,
            Pointed::Release,
            Pointed::Lines(-1.0),
            Pointed::Way(30.0),
        ];
        assert_eq!(
            (hands.mouse, hands.used),
            (did.to_vec(), vec![Device::Mouse])
        );
    }

    #[test]
    fn a_controller_is_used_when_the_player_does_something_with_it() {
        let mut app = app();
        let gone = GamepadConnection::Disconnected;
        let button = |state, value| {
            let button = GamepadButton::South;
            GamepadEvent::Button(GamepadButtonChangedEvent::new(ANY, button, state, value))
        };
        let stick = |at| {
            let axis = GamepadAxis::LeftStickX;
            GamepadEvent::Axis(GamepadAxisChangedEvent::new(ANY, axis, at))
        };
        for (event, is_used) in [
            (
                GamepadEvent::Connection(GamepadConnectionEvent::new(ANY, gone)),
                false,
            ),
            (stick(0.2), false),
            (stick(-0.9), true),
            (button(ButtonState::Pressed, 1.0), true),
            (button(ButtonState::Released, 0.0), false),
        ] {
            let used = after(&mut app, [event]).used;
            assert_eq!(used.contains(&Device::Pad), is_used, "{used:?}");
        }
    }
}
