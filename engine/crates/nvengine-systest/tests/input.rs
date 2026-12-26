// SPDX-License-Identifier: GPL-3.0-only

//! What a player presses goes the whole way: from the message of a made-up device to a command that
//! the simulation applies in the next tick.
//!
//! Joins `nvengine-input`, `nvengine-settings` and `nvengine-loop` through the plugin list of
//! `nvengine-app`, with a game of `nvsim-game`. The rules of the keys are tested in `nvengine-input`,
//! without an app. Only this test shows that the stages are in the right order, that a tick gets its
//! input once whatever the frame rate is, and that no other crate makes a command from input.

use std::path::{Path, PathBuf};
use std::time::Duration;

use bevy::app::App;
use bevy::ecs::entity::Entity;
use bevy::input::ButtonState;
use bevy::input::gamepad::{
    GamepadAxis, GamepadButton, GamepadConnection, GamepadConnectionEvent,
    RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use bevy::input::keyboard::{Key, KeyCode, KeyboardFocusLost, KeyboardInput};
use bevy::input::mouse::MouseMotion;
use bevy::math::Vec2;
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::TempDir;
use nvengine_app::EnginePlugins;
use nvengine_input::InputContext::{Console, Menu, Play, Text};
use nvengine_input::{
    ActionChange, ActionDef, ActionId, Controls, InputContext, MenuStep, MenuSteps, declare_actions,
};
use nvengine_loop::{Frame, RunningGame};
use nvengine_settings::{Settings, SettingsFile, use_file};
use nvsim_core::{CommandSource, Grants, Origin, Precision, Tick};
use nvsim_game::{Command, Event, Setup, Simulation};
use nvsim_testkit::{Plugins, id, object, placed, schema};
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;

/// Ends right at a tick, so the ticks of a frame are known.
const TICKS_3: Duration = Duration::from_millis(50);

/// The game of a generated plugin with one reference that the made-up actions move.
fn game() -> RunningGame {
    let records = [object(7), placed(0x10, 7, [0.0; 3])];
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Input),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    RunningGame::new(started.unwrap().0)
}

/// The made-up command of an action: the reference stands where the number of the action and what
/// happened to it say.
fn command(action: f32, change: ActionChange) -> Command {
    let [what, how_far] = match change {
        ActionChange::Pressed => [1.0, 0.0],
        ActionChange::Released => [2.0, 0.0],
        ActionChange::At(at) => [3.0, at],
        ActionChange::Moved(by) => [4.0, by],
    };
    let (reference, to) = (id(0, 0x10), [action, what, how_far]);
    WorldCommand::from(move_::Command { reference, to }).into()
}

/// The same key in three contexts, and an axis in the game.
fn actions() -> [ActionDef; 4] {
    let ring = |number: u8, context, name, defaults| {
        ActionDef::button(ActionId::new(name), context, "Ring", "Rings.", defaults)
            .commands(move |change| Some(command(number.into(), change)))
    };
    let turn = ActionId::new("test.turn");
    [
        ring(1, Play, "test.ring", "key:KeyR pad:South"),
        ring(2, Text, "test.text", "key:KeyR"),
        ring(3, Console, "test.console", "key:KeyR"),
        ActionDef::axis(turn, Play, "Turn", "Turns.", "mouse:X pad:LeftStickX")
            .commands(|change| Some(command(4.0, change))),
    ]
}

/// The engine with a game that stands before its first tick, in this context.
fn app(context: InputContext) -> App {
    let mut app = App::new();
    app.add_plugins(EnginePlugins).insert_resource(game());
    declare_actions(&mut app, actions());
    app.world_mut().resource_mut::<Controls>().enter(context);
    frame(&mut app, Duration::ZERO);
    app
}

fn frame(app: &mut App, wall: Duration) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(wall));
    app.update();
}

fn key(app: &mut App, key_code: KeyCode, state: ButtonState) {
    app.world_mut().write_message(KeyboardInput {
        key_code,
        logical_key: Key::Enter,
        state,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
}

/// A made-up controller, connected as the crate that reads real ones does it.
fn connect(app: &mut App) -> Entity {
    let pad = app.world_mut().spawn_empty().id();
    let connected = GamepadConnection::Connected {
        name: "made up".to_owned(),
        vendor_id: None,
        product_id: None,
    };
    tell_connection(app, pad, connected);
    frame(app, Duration::ZERO);
    pad
}

fn tell_connection(app: &mut App, pad: Entity, connection: GamepadConnection) {
    let event = GamepadConnectionEvent::new(pad, connection);
    app.world_mut()
        .write_message(RawGamepadEvent::Connection(event.clone()));
    app.world_mut().write_message(event);
}

fn press(app: &mut App, pad: Entity, button: GamepadButton, value: f32) {
    let event = RawGamepadButtonChangedEvent::new(pad, button, value);
    app.world_mut()
        .write_message(RawGamepadEvent::Button(event));
}

fn stick(app: &mut App, pad: Entity, axis: GamepadAxis, value: f32) {
    let event = RawGamepadAxisChangedEvent::new(pad, axis, value);
    app.world_mut().write_message(RawGamepadEvent::Axis(event));
}

/// What the player did in the last frame: the tick, and the command that the simulation applied.
fn done(app: &App) -> Vec<(Tick, Command)> {
    let events = &app.world().resource::<Frame>().events;
    let done = events.iter().map(|record| {
        let Origin::Command { source, .. } = &record.origin else {
            panic!("{record:?}");
        };
        assert_eq!(*source, CommandSource::Input);
        let Event::World(nvsim_world::WorldEvent::Moved(moved)) = &record.event else {
            panic!("{record:?}");
        };
        let (reference, to) = (id(0, 0x10), moved.to.xyz());
        let command = WorldCommand::from(move_::Command { reference, to });
        (record.tick, command.into())
    });
    done.collect()
}

fn steps(app: &App) -> &[MenuStep] {
    &app.world().resource::<MenuSteps>().0
}

#[test]
fn a_key_gives_the_simulation_a_command_in_the_next_tick() {
    let mut app = app(Play);
    frame(&mut app, TICKS_3);
    assert_eq!(done(&app), []);
    key(&mut app, KeyCode::KeyR, ButtonState::Pressed);
    frame(&mut app, TICKS_3);
    let pressed = command(1.0, ActionChange::Pressed);
    assert_eq!(done(&app), [(Tick(4), pressed)]);
    // A frame without a tick keeps what it hears for the next one that has one.
    key(&mut app, KeyCode::KeyR, ButtonState::Released);
    frame(&mut app, Duration::from_millis(1));
    assert_eq!(done(&app), []);
    frame(&mut app, TICKS_3);
    let released = command(1.0, ActionChange::Released);
    assert_eq!(done(&app), [(Tick(7), released)]);
}

/// Plays a second in frames of these lengths, in milliseconds. It gives what was done in every tick,
/// and the hash of the game at the end.
fn a_second(
    app: &mut App,
    frames: &[u64],
    before: impl Fn(&mut App, u16),
) -> (Vec<(Tick, Command)>, String) {
    let mut all = Vec::new();
    for (number, length) in (0..).zip(frames.iter().cycle()) {
        before(app, number);
        frame(app, Duration::from_millis(*length));
        all.extend(done(app));
        let world = app.world().resource::<RunningGame>().world();
        if world.tick() == Tick(60) {
            return (all, world.hash(Precision::Exact).to_string());
        }
    }
    unreachable!("the frames go on for ever")
}

/// Before a frame the mouse and the stick move, a key goes up or down now and then, and the player
/// looks at a menu for a while.
fn a_busy_player(app: &mut App, pad: Entity, number: u16) {
    let far = f32::from(number);
    let delta = Vec2::new(far * 0.3 - 4.0, 1.0);
    app.world_mut().write_message(MouseMotion { delta });
    stick(app, pad, GamepadAxis::LeftStickX, (far * 0.7).sin());
    if number.is_multiple_of(7) {
        let state = [ButtonState::Released, ButtonState::Pressed];
        key(app, KeyCode::KeyR, state[usize::from(number / 7 % 2)]);
    }
    let mut controls = app.world_mut().resource_mut::<Controls>();
    match number {
        20 => controls.enter(Menu),
        30 => controls.enter(Play),
        _ => {}
    }
}

#[test]
fn the_same_input_gives_the_same_game_at_every_frame_rate() {
    let mut live = app(Play);
    let pad = connect(&mut live);
    // The recording begins while something is held already.
    key(&mut live, KeyCode::KeyR, ButtonState::Pressed);
    frame(&mut live, Duration::ZERO);
    live.world_mut().resource_mut::<Controls>().record();
    let played = a_second(&mut live, &[20], |app, number| {
        a_busy_player(app, pad, number);
    });
    // Every kind of change was there, so that the rest of the test means something.
    let is = |number, change| {
        let wanted = command(number, change);
        played.0.iter().any(|(_, command)| *command == wanted)
    };
    assert!(is(1.0, ActionChange::Pressed) && is(1.0, ActionChange::Released));
    assert!(is(4.0, ActionChange::At(0.0)));
    assert!(played.0.len() > 60, "{}", played.0.len());

    let recording = live.world().resource::<Controls>().recording().cloned();
    for frames in [&[20][..], &[5], &[50], &[1, 70, 9, 20]] {
        let mut again = app(Menu);
        let mut controls = again.world_mut().resource_mut::<Controls>();
        controls.replay(recording.clone().unwrap());
        let replayed = a_second(&mut again, frames, |_, _| ());
        assert_eq!(replayed, played, "{frames:?}");
    }
    let mut idle = app(Play);
    assert_ne!(a_second(&mut idle, &[50], |_, _| ()).1, played.1);
}

#[test]
fn a_key_goes_where_the_context_says() {
    for (context, action) in [(Play, 1.0), (Text, 2.0), (Console, 3.0)] {
        let mut app = app(context);
        key(&mut app, KeyCode::KeyR, ButtonState::Pressed);
        key(&mut app, KeyCode::Enter, ButtonState::Pressed);
        frame(&mut app, TICKS_3);
        let pressed = command(action, ActionChange::Pressed);
        assert_eq!(done(&app), [(Tick(1), pressed)], "{context:?}");
        assert_eq!(steps(&app), []);
    }
    let mut app = app(Menu);
    key(&mut app, KeyCode::KeyR, ButtonState::Pressed);
    key(&mut app, KeyCode::Enter, ButtonState::Pressed);
    frame(&mut app, TICKS_3);
    assert_eq!(done(&app), []);
    assert_eq!(steps(&app), [MenuStep::Confirm]);
    // A step holds for one frame.
    frame(&mut app, TICKS_3);
    assert_eq!(steps(&app), []);

    // The menu closes with the key still down, and the game does not see it.
    key(&mut app, KeyCode::KeyR, ButtonState::Pressed);
    app.world_mut().resource_mut::<Controls>().enter(Play);
    frame(&mut app, TICKS_3);
    assert_eq!(done(&app), []);
    // Another window took the keyboard, so nothing is held any more and the key counts again.
    app.world_mut().write_message(KeyboardFocusLost);
    frame(&mut app, TICKS_3);
    key(&mut app, KeyCode::KeyR, ButtonState::Pressed);
    frame(&mut app, TICKS_3);
    let pressed = command(1.0, ActionChange::Pressed);
    assert_eq!(done(&app), [(Tick(13), pressed)]);
}

#[test]
fn a_controller_is_enough_without_a_keyboard() {
    let mut app = app(Menu);
    let pad = connect(&mut app);
    for (button, step) in [
        (GamepadButton::DPadDown, MenuStep::Down),
        (GamepadButton::South, MenuStep::Confirm),
        (GamepadButton::East, MenuStep::Back),
    ] {
        press(&mut app, pad, button, 1.0);
        frame(&mut app, Duration::ZERO);
        assert_eq!(steps(&app), [step]);
        press(&mut app, pad, button, 0.0);
        frame(&mut app, Duration::ZERO);
        assert_eq!(steps(&app), []);
    }
    stick(&mut app, pad, GamepadAxis::LeftStickY, 1.0);
    frame(&mut app, Duration::ZERO);
    assert_eq!(steps(&app), [MenuStep::Up]);

    app.world_mut().resource_mut::<Controls>().enter(Play);
    press(&mut app, pad, GamepadButton::South, 1.0);
    stick(&mut app, pad, GamepadAxis::LeftStickX, 1.0);
    frame(&mut app, TICKS_3);
    let pressed = command(1.0, ActionChange::Pressed);
    let turned = command(4.0, ActionChange::At(1.0));
    assert_eq!(done(&app), [(Tick(1), pressed), (Tick(1), turned)]);

    // Its battery is empty, and nobody holds anything any more.
    tell_connection(&mut app, pad, GamepadConnection::Disconnected);
    frame(&mut app, TICKS_3);
    let released = command(1.0, ActionChange::Released);
    let turned = command(4.0, ActionChange::At(0.0));
    assert_eq!(done(&app), [(Tick(4), released), (Tick(4), turned)]);
}

#[test]
fn another_key_does_the_action_from_the_next_frame_on() {
    let mut app = app(Play);
    let ring = ActionId::new("test.ring");
    let map = app.world().resource::<Controls>().map().clone();
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let taken = map.bind(&mut settings, &ring, "mouse:X".parse().unwrap());
    assert!(taken.is_err());
    let other = "key:KeyO".parse().unwrap();
    map.bind(&mut settings, &ring, other).unwrap();
    key(&mut app, KeyCode::KeyO, ButtonState::Pressed);
    frame(&mut app, TICKS_3);
    let pressed = command(1.0, ActionChange::Pressed);
    assert_eq!(done(&app), [(Tick(1), pressed)]);
}

#[test]
fn what_the_player_wrote_into_the_file_counts_from_the_start() {
    let folder = TempDir::new("engine-input-file");
    let file = SettingsFile::new(folder.path());
    // The example of docs/features/engine-settings.md.
    let chosen = "schema_version = 1\n\
                  \"input.bind.menu.confirm\" = \"key:Space pad:South\"\n\
                  \"loop.most-ticks-per-frame\" = 3\n";
    std::fs::write(file.path(), chosen).unwrap();
    let mut app = app(Menu);
    use_file(&mut app, file);
    let settings = app.world().resource::<Settings>();
    assert_eq!(settings.left_aside(), []);

    key(&mut app, KeyCode::Enter, ButtonState::Pressed);
    frame(&mut app, Duration::from_secs(1));
    assert_eq!(steps(&app), []);
    assert_eq!(app.world().resource::<Frame>().ticks, 3);
    key(&mut app, KeyCode::Space, ButtonState::Pressed);
    frame(&mut app, Duration::ZERO);
    assert_eq!(steps(&app), [MenuStep::Confirm]);
}

/// The source files of the crates of the engine, without their tests.
fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs")
            && !["tests.rs", "testing.rs", "drawn.rs"].contains(&name)
        {
            found.push(path);
        }
    }
}

#[test]
fn nothing_but_the_bridge_makes_a_command_from_input() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let marks = [
        "CommandSource::Input",
        "bevy::input",
        "ButtonInput",
        "KeyCode",
    ];
    let mut with_input = Vec::new();
    for folder in std::fs::read_dir(crates).unwrap() {
        let folder = folder.unwrap();
        let mut files = Vec::new();
        let source = folder.path().join("src");
        if source.is_dir() {
            sources(&source, &mut files);
        }
        let has = |file: &PathBuf| {
            let text = std::fs::read_to_string(file).unwrap();
            let code = text.split("#[cfg(test)]\nmod ").next().unwrap();
            marks.iter().any(|mark| code.contains(mark))
        };
        if files.iter().any(has) {
            with_input.push(folder.file_name().into_string().unwrap());
        }
    }
    assert_eq!(with_input, ["nvengine-input"]);
}
