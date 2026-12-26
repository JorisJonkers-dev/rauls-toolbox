// SPDX-License-Identifier: GPL-3.0-only

//! The input in the app.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::VecDeque;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::input::InputPlugin;
use bevy::time::{Real, Time};
use nvengine_loop::{NoNumberLeft, RunningGame, Stage};
use nvengine_settings::Settings;
use nvsim_core::{CommandSource, Tick};
use nvsim_game::Command;

use crate::action::{ActionDef, ActionDefs, InputContext, NotAnAction};
use crate::bridge::{Act, InputBridge, MenuStep};
use crate::devices::Devices;
use crate::held::InputChange;
use crate::map::InputMap;
use crate::menu::menu_actions;

/// The input of the player: which key does which action, what is held, and in which context.
///
/// Once per frame, in [`Stage::Input`], what the devices told becomes commands for the ticks of the
/// frame, and [`MenuSteps`].
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Controls {
    defs: ActionDefs,
    bridge: InputBridge,
    /// The [`Settings::revision`] from which the keys are.
    keys_of: Option<u64>,
    /// What changed since the last frame that nobody looked at yet.
    heard: Vec<InputChange>,
    replay: VecDeque<(Tick, InputChange)>,
    recording: Option<Recording>,
}

/// The input of a while: what the player held and in which context when it began, and everything
/// that was heard since then, each with the tick for which it counts.
#[derive(Debug, Clone)]
pub struct Recording {
    start: InputBridge,
    changes: Vec<(Tick, InputChange)>,
}

impl Recording {
    /// What was heard, the oldest first.
    #[must_use]
    pub fn changes(&self) -> &[(Tick, InputChange)] {
        &self.changes
    }
}

/// The steps in a menu that the player made in this frame, the oldest first. They are written in
/// [`Stage::Input`] and hold for the rest of the frame.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
// state: presentation
pub struct MenuSteps(pub Vec<MenuStep>);

/// What happened in this frame to the actions that a crate [reads by itself](ActionDef::told), in its order: what counts
/// for the first tick of the frame, that tick, what counts for the next one, and at the end what the next frame's tick
/// gets. They are written in [`Stage::Input`] and hold for the rest of the frame. A replay gives the same ones for the
/// same ticks, whatever the frame rate is.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
// state: presentation
pub struct Acts(pub Vec<Act>);

/// Sends a command of the player for this tick. It is for a crate that makes one command of several [`Acts`]; a command
/// that one action gives is sent here already. Gives the number with which the simulation will answer. There is none when it
/// was not sent.
pub fn send(game: &mut RunningGame, tick: Tick, command: Command) -> Option<u64> {
    let sent = game.send_for(tick, CommandSource::Input, command);
    let not_sent = |error: &NoNumberLeft| {
        let error = error.to_string();
        tracing::warn!(error, "a command of the player was not sent");
    };
    sent.inspect_err(not_sent).ok()
}

impl Controls {
    /// Declares an action, and the setting of the player with its keys. An action of a mod whose
    /// default is taken starts without it, and the [`InputMap`] says so.
    ///
    /// # Errors
    ///
    /// Returns [`NotAnAction`] when something is wrong with it. Then nothing is declared.
    pub fn declare(&mut self, settings: &mut Settings, def: ActionDef) -> Result<(), NotAnAction> {
        let mut defs = self.defs.clone();
        let setting = def.setting();
        defs.add(def)?;
        settings.declare(setting).map_err(NotAnAction::Setting)?;
        self.defs = defs;
        self.keys_of = None;
        Ok(())
    }

    /// Which key does which action. To change it, use [`InputMap::bind`] and [`InputMap::unbind`] on
    /// the [`Settings`]: the next frame has the new map.
    #[must_use]
    pub const fn map(&self) -> &InputMap {
        self.bridge.map()
    }

    /// What the player is doing.
    #[must_use]
    pub const fn context(&self) -> InputContext {
        self.bridge.context()
    }

    /// The player does something else from now on, such as looking at a menu that was just opened. It
    /// counts from the next [`Stage::Input`] on, before everything that a device tells there.
    pub fn enter(&mut self, context: InputContext) {
        self.heard.push(InputChange::Context(context));
    }

    /// Keeps everything that is heard from now on. What was kept before is gone. Who wants the same
    /// game again saves it at the same moment.
    pub fn record(&mut self) {
        self.recording = Some(Recording {
            start: self.bridge.clone(),
            changes: Vec::new(),
        });
    }

    /// What was kept since [`Controls::record`].
    #[must_use]
    pub const fn recording(&self) -> Option<&Recording> {
        self.recording.as_ref()
    }

    /// Hears this recording instead of the devices, until all of it was heard. Every tick gets what
    /// is kept for it, however many ticks a frame makes, so the game has to stand where it stood when
    /// the recording began. The changes of the context are in the recording too, so
    /// [`Controls::enter`] does nothing in the meantime.
    pub fn replay(&mut self, recording: Recording) {
        self.heard.clear();
        self.bridge.go_on_from(&recording.start);
        self.replay = recording.changes.into();
    }

    /// Uses the keys that the settings have now, and says in the run log who goes without one since
    /// then.
    fn follow(&mut self, settings: &Settings) {
        let revision = Some(settings.revision());
        if self.keys_of == revision {
            return;
        }
        self.keys_of = revision;
        let map = InputMap::new(&self.defs, settings);
        for conflict in map.conflicts() {
            if !self.map().conflicts().contains(conflict) {
                let conflict = conflict.to_string();
                tracing::warn!(conflict, "an action goes without a key");
            }
        }
        self.bridge.set_map(map);
    }

    /// Does the input of one frame, which makes `due` ticks from `next` on. What was heard counts for
    /// the first of them, or for a later frame when this one makes none.
    fn frame(
        &mut self,
        next: Tick,
        due: u32,
        mut send: impl FnMut(Tick, Command),
    ) -> Vec<MenuStep> {
        let mut steps = Vec::new();
        for change in std::mem::take(&mut self.heard) {
            if self.replay.is_empty() {
                steps.extend(self.hear(next, change));
            }
        }
        let mut tick = next;
        for _ in 0..due {
            while let Some((_, change)) = self.replay.pop_front_if(|(at, _)| *at <= tick) {
                steps.extend(self.hear(tick, change));
            }
            for command in self.bridge.for_tick() {
                send(tick, command);
            }
            self.bridge.mark(tick);
            tick = tick.next();
        }
        steps
    }

    fn hear(&mut self, tick: Tick, change: InputChange) -> Vec<MenuStep> {
        if let Some(recording) = &mut self.recording {
            recording.changes.push((tick, change));
        }
        self.bridge.hear(change)
    }
}

/// Declares actions of the engine. Call it in the plugin of the crate that owns the commands which
/// they become.
///
/// # Panics
///
/// Panics when there is an action with one of the names already, when two want the same key by
/// default, or when something is wrong with one. All are faults in the code, so the engine does not
/// start with them.
pub fn declare_actions(app: &mut App, defs: impl IntoIterator<Item = ActionDef>) {
    app.init_resource::<Controls>().init_resource::<Settings>();
    app.world_mut()
        .resource_scope(|world, mut settings: bevy::ecs::world::Mut<'_, Settings>| {
            let mut controls = world.resource_mut::<Controls>();
            for def in defs {
                if let Err(fault) = controls.declare(&mut settings, def) {
                    panic!("{fault}");
                }
            }
        });
}

/// The one system that turns input into commands. It asks how many ticks the frame will make, so
/// that the commands of a tick are made once and right before it, whatever the frame rate is.
fn take_input(
    mut devices: Devices<'_, '_>,
    mut controls: ResMut<'_, Controls>,
    mut steps: ResMut<'_, MenuSteps>,
    mut acts: ResMut<'_, Acts>,
    settings: Res<'_, Settings>,
    time: Res<'_, Time<Real>>,
    game: Option<ResMut<'_, RunningGame>>,
) {
    controls.follow(&settings);
    let told = devices.read().into_iter().map(InputChange::Device);
    controls.heard.extend(told);
    let Some(mut game) = game else {
        // The menus work without a game. A command for a game that is not there goes nowhere.
        steps.0 = controls.frame(Tick::default(), 0, |_, _| ());
        controls.bridge.for_tick();
        acts.0 = controls.bridge.take_acts();
        return;
    };
    let due = game.ticks_due(time.delta());
    steps.0 = controls.frame(game.next_tick(), due, |tick, command| {
        send(&mut game, tick, command);
    });
    acts.0 = controls.bridge.take_acts();
}

/// Hears the devices in [`Stage::Input`], and declares the actions of the menus.
#[derive(Debug, Clone, Copy, Default)]
pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuSteps>()
            .init_resource::<Acts>()
            .add_systems(Update, take_input.in_set(Stage::Input));
        declare_actions(app, menu_actions());
    }
}

/// The plugin group of this crate, with the input of Bevy. No other crate of the engine adds that. It
/// opens no window and no device.
#[derive(Debug, Clone, Copy, Default)]
pub struct InputPlugins;

impl PluginGroup for InputPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(InputPlugin)
            .add(ControlsPlugin)
            .add(crate::hands::HandsPlugin)
    }
}

#[cfg(test)]
mod tests {
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
    use nvengine_loop::LoopPlugins;
    use nvsim_core::{CommandEnvelope, Grants, ModId};
    use nvsim_game::{Setup, Simulation};
    use nvsim_testkit::{Plugins, id, object, schema};
    use nvsim_world::WorldCommand;
    use nvsim_world::commands::move_;

    use super::*;
    use crate::action::ActionId;
    use crate::control::RawInput;

    fn key(name: &str, down: bool) -> InputChange {
        let control = format!("key:{name}").parse().unwrap();
        InputChange::Device(RawInput::Button { control, down })
    }

    /// The game of a made-up plugin, in which the player sent a command with this number already.
    fn game_after(number: u64) -> RunningGame {
        let plugins = Plugins::new(&[("Base.esm", &[], &[object(7)])]);
        let setup = Setup {
            order: plugins.order().clone(),
            records: plugins.records(),
            schema: schema(),
            plan_digest: [7; 32].into(),
            mods: Vec::new(),
            grants: Grants::new(),
            systems: Vec::new(),
        };
        let started = Simulation::start(setup, |plugin| plugins.open(plugin));
        let mut simulation = started.unwrap().0;
        let sent = simulation.sim_mut().queue(CommandEnvelope {
            source: CommandSource::Input,
            seq: number,
            tick: Tick(1),
            command: anything(),
        });
        sent.unwrap();
        RunningGame::new(simulation)
    }

    fn anything() -> Command {
        let (reference, to) = (id(0, 9), [0.0; 3]);
        WorldCommand::from(move_::Command { reference, to }).into()
    }

    #[test]
    fn whoever_sends_a_command_gets_the_number_of_its_answer_and_none_when_it_was_not_sent() {
        let mut game = game_after(u64::MAX - 1);
        assert_eq!(send(&mut game, Tick(1), anything()), Some(u64::MAX));
        assert_eq!(send(&mut game, Tick(1), anything()), None);
        assert_eq!(send(&mut game_after(4), Tick(1), anything()), Some(5));
    }

    #[test]
    fn a_menu_works_without_a_game() {
        let mut app = App::new();
        app.add_plugins((LoopPlugins, InputPlugins));
        for (state, repeat, steps) in [
            (ButtonState::Pressed, false, vec![MenuStep::Confirm]),
            // The key repeats itself while it is down, and that is no second press.
            (ButtonState::Pressed, true, vec![]),
            (ButtonState::Released, false, vec![]),
            (ButtonState::Pressed, false, vec![MenuStep::Confirm]),
        ] {
            app.world_mut().write_message(KeyboardInput {
                key_code: KeyCode::Enter,
                logical_key: Key::Enter,
                state,
                text: None,
                repeat,
                window: bevy::ecs::entity::Entity::PLACEHOLDER,
            });
            app.update();
            assert_eq!(app.world().resource::<MenuSteps>().0, steps);
        }
    }

    #[test]
    fn a_recording_has_the_tick_of_every_change_and_is_heard_instead_of_the_devices() {
        let (down, up) = (key("Enter", true), key("Enter", false));
        let mut settings = Settings::default();
        let mut live = Controls::default();
        for def in menu_actions() {
            live.declare(&mut settings, def).unwrap();
        }
        live.follow(&settings);
        // The key is down before the recording begins.
        live.heard.push(down);
        assert_eq!(live.frame(Tick(3), 1, |_, _| ()), [MenuStep::Confirm]);
        live.record();
        live.heard.push(down);
        assert_eq!(live.frame(Tick(4), 0, |_, _| ()), []);
        live.heard.push(up);
        assert_eq!(live.frame(Tick(4), 3, |_, _| ()), []);
        live.heard.push(down);
        assert_eq!(live.frame(Tick(7), 1, |_, _| ()), [MenuStep::Confirm]);
        let recording = live.recording().unwrap().clone();
        assert_eq!(
            recording.changes(),
            [(Tick(4), down), (Tick(4), up), (Tick(7), down)]
        );

        // In the meantime the player plays, and lets go of the key.
        live.enter(InputContext::Play);
        live.heard.push(up);
        live.frame(Tick(8), 1, |_, _| ());
        live.replay(recording);
        live.heard.push(key("Escape", true));
        assert_eq!(live.frame(Tick(4), 3, |_, _| ()), []);
        assert_eq!(live.context(), InputContext::Menu);
        assert_eq!(live.frame(Tick(7), 1, |_, _| ()), [MenuStep::Confirm]);
        // All of it was heard, so the devices count again.
        live.heard.push(key("Escape", true));
        assert_eq!(live.frame(Tick(8), 0, |_, _| ()), [MenuStep::Back]);
    }

    #[test]
    fn an_action_that_is_refused_leaves_no_setting() {
        let mut settings = Settings::default();
        let mut controls = Controls::default();
        let of_mod = |name, defaults| {
            let id = ActionId::of_mod(&"bells".parse::<ModId>().unwrap(), name);
            ActionDef::button(id, InputContext::Play, "Ring", "Rings.", defaults)
        };
        let ring = of_mod("ring", "key:KeyR");
        controls.declare(&mut settings, ring.clone()).unwrap();
        for (def, told) in [
            (ring, "two actions are called `mod.bells.ring`"),
            (of_mod("Ring me", "key:KeyR"), "Ring me"),
            (of_mod("wave", "key:Nowhere"), "Nowhere"),
        ] {
            let refused = controls.declare(&mut settings, def).unwrap_err();
            assert!(refused.to_string().contains(told), "{refused}");
        }
        assert_eq!(settings.defs().iter().count(), 1);
        controls.follow(&settings);
        assert_eq!(controls.map().iter().count(), 1);
    }
}
