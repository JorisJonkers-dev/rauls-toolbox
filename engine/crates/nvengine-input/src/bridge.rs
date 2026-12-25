// SPDX-License-Identifier: GPL-3.0-only

//! From actions to commands and to steps in a menu.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use nvsim_core::Tick;
use nvsim_game::Command;

use crate::action::{ActionId, InputContext};
use crate::held::{ActionChange, Events, Held, InputChange};
use crate::map::InputMap;

/// A step in a menu. The menus get these and know nothing of keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuStep {
    /// Use what has the focus.
    Confirm,
    /// Leave the menu, or what is open in it.
    Back,
    /// The focus goes up.
    Up,
    /// The focus goes down.
    Down,
    /// The focus goes to the left.
    Left,
    /// The focus goes to the right.
    Right,
    /// The next page.
    Next,
    /// The page before.
    Previous,
}

/// The way from an action to a command of the simulation, which the crate that owns the command
/// declares. It gets nothing but what happened to the action, so the same input always gives the same
/// commands. It gives none for what does not matter, such as the release of a key.
pub type Way = Arc<dyn Fn(ActionChange) -> Option<Command> + Send + Sync>;

/// What an action becomes.
#[derive(Clone, Default)]
pub enum Gives {
    /// Nothing that the engine does. An action of a mod is one of these.
    #[default]
    Nothing,
    /// A step in a menu, when it is pressed.
    Step(MenuStep),
    /// A command of the player.
    Command(Way),
    /// What the crate that declared it makes of it. It reads the action in [`Acts`](crate::Acts).
    Told,
}

/// What happened to the actions that [give nothing here](Gives::Told), and which tick it counts for.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// It was pressed or released, or the mouse moved it so far. This comes at once, also in a frame without a tick.
    Change(ActionId, ActionChange),
    /// The player does something else from now on, such as looking at a menu. Right before this, everything that was
    /// held was let go. A crate that keeps something for the next tick, such as a jump, forgets it now.
    Context(InputContext),
    /// Everything before this counts for this tick, and so does where the actions stand: 1 for one that is pressed,
    /// and from -1 to 1 for one that has a direction. One that is at rest is left out.
    Tick(Tick, BTreeMap<ActionId, f32>),
}

impl fmt::Debug for Gives {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nothing => f.write_str("Nothing"),
            Self::Step(step) => write!(f, "Step({step:?})"),
            Self::Command(_) => f.write_str("Command"),
            Self::Told => f.write_str("Told"),
        }
    }
}

/// The one place where the input of the player becomes commands and steps in a menu. Nothing else in
/// the engine makes either from input, but for the crates that read [`Act`]s.
///
/// It is a plain value: it knows no window, no device and no clock. The same list of
/// [`InputChange`]s, with the ticks at the same places in it, always gives the same.
#[derive(Debug, Clone, Default)]
pub struct InputBridge {
    map: InputMap,
    held: Held,
    /// The commands for the next tick, each with its action.
    waiting: Vec<(ActionId, Command)>,
    acts: Vec<Act>,
}

impl InputBridge {
    /// Which key does which action.
    #[must_use]
    pub const fn map(&self) -> &InputMap {
        &self.map
    }

    /// Uses other keys from now on. When something is different, everything that is held lets go
    /// first.
    pub fn set_map(&mut self, map: InputMap) {
        if !self.map.has_the_same_keys(&map) {
            let events = self.held.let_go();
            self.give(events);
        }
        self.map = map;
    }

    /// Holds what the other one holds, with the keys of this one.
    pub(crate) fn go_on_from(&mut self, other: &Self) {
        self.held = other.held.clone();
        self.waiting.clone_from(&other.waiting);
    }

    /// What the player is doing.
    #[must_use]
    pub const fn context(&self) -> InputContext {
        self.held.context()
    }

    /// Takes a change in. It returns the steps in a menu that follow from it, and keeps the commands
    /// for the next tick.
    ///
    /// When the context changes, everything that is held lets go: what was pressed is released, and
    /// what is still down does nothing until the player lets it go and presses again.
    pub fn hear(&mut self, change: InputChange) -> Vec<MenuStep> {
        let before = self.context();
        let events = self.held.hear(&self.map, change);
        let steps = self.give(events);
        if self.context() != before {
            self.acts.push(Act::Context(self.context()));
        }
        steps
    }

    /// The commands of the player for one tick. Call it once for each tick, right before it.
    ///
    /// They come in the order of the names of their actions, and those of one action in the order in
    /// which they happened. So the order does not depend on which device or which system told first.
    pub fn for_tick(&mut self) -> Vec<Command> {
        let events = self.held.for_tick(&self.map);
        self.give(events);
        let mut commands = std::mem::take(&mut self.waiting);
        commands.sort_by(|(one, _), (other, _)| one.cmp(other));
        commands.into_iter().map(|(_, command)| command).collect()
    }

    /// Everything that was heard counts for this tick. Call it once for each tick, after [`InputBridge::for_tick`].
    pub(crate) fn mark(&mut self, tick: Tick) {
        let standing = self.held.standing(&self.map);
        self.acts.push(Act::Tick(tick, standing));
    }

    /// What happened since the last call to the actions that other crates read.
    pub(crate) fn take_acts(&mut self) -> Vec<Act> {
        std::mem::take(&mut self.acts)
    }

    fn give(&mut self, events: Events) -> Vec<MenuStep> {
        let mut steps = Vec::new();
        for (action, change) in events {
            match self.map.gives(&action) {
                Some(Gives::Step(step)) if change == ActionChange::Pressed => steps.push(*step),
                Some(Gives::Command(way)) => {
                    let command = way(change);
                    self.waiting
                        .extend(command.map(|command| (action, command)));
                }
                // Where it stands is told with the tick.
                Some(Gives::Told) if !matches!(change, ActionChange::At(_)) => {
                    self.acts.push(Act::Change(action, change));
                }
                _ => {}
            }
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use nvengine_settings::Settings;
    use nvsim_testkit::id;
    use nvsim_world::WorldCommand;
    use nvsim_world::commands::move_;

    use super::*;
    use crate::action::{
        ActionDef, ActionDefs,
        InputContext::{Console, Menu, Play, Text},
    };
    use crate::control::{Binding, Control, Device, RawInput};
    use crate::menu::menu_actions;

    /// The number of a change, so that a test sees in a command what the action was told.
    fn number(change: ActionChange) -> [f32; 2] {
        match change {
            ActionChange::Pressed => [1.0, 0.0],
            ActionChange::Released => [2.0, 0.0],
            ActionChange::At(at) => [3.0, at],
            ActionChange::Moved(by) => [4.0, by],
        }
    }

    /// A made-up command: the reference with the number of the action stands where the change says.
    fn way(action: u32) -> impl Fn(ActionChange) -> Option<Command> + Send + Sync {
        move |change| {
            let [what, how_far] = number(change);
            let (reference, to) = (id(0, action), [what, how_far, 0.0]);
            Some(WorldCommand::from(move_::Command { reference, to }).into())
        }
    }

    /// What the simulation gets: the number of the action and what it was told.
    type Told = Vec<(u32, ActionChange)>;

    fn commands(told: &[(u32, ActionChange)]) -> Vec<Command> {
        told.iter()
            .map(|(action, change)| way(*action)(*change).unwrap())
            .collect()
    }

    /// In every context a button and an axis, and in the menus the steps of the engine.
    fn bridge() -> InputBridge {
        let mut defs = ActionDefs::default();
        for def in menu_actions() {
            defs.add(def).unwrap();
        }
        for (number, context, name) in [
            (1, Play, "play"),
            (2, Text, "text"),
            (3, Console, "console"),
        ] {
            let ring = ActionId::new(format!("{name}.ring").leak());
            let turn = ActionId::new(format!("{name}.turn").leak());
            for def in [
                ActionDef::axis(turn, context, "Turn", "Turns.", AXIS).commands(way(10 * number)),
                ActionDef::button(ring, context, "Ring", "Rings.", BUTTON).commands(way(number)),
            ] {
                defs.add(def).unwrap();
            }
        }
        let mut bridge = InputBridge::default();
        bridge.set_map(InputMap::new(&defs, &Settings::default()));
        bridge
    }

    const BUTTON: &str = "key:Enter key:KeyR mouse:Left pad:South pad:RightStickY-";
    const AXIS: &str = "key:KeyL- key:KeyM+ mouse:X pad:LeftStickX";

    /// `key:Enter`, `pad:LeftStickX 0.5`, `mouse:X 3`; a `!` in front means that it goes up.
    fn raw(text: &str) -> InputChange {
        let (text, down) = text
            .strip_prefix('!')
            .map_or((text, true), |text| (text, false));
        let (control, far) = text.split_once(' ').unwrap_or((text, "0"));
        let control: Control = control.parse().unwrap();
        let far: f32 = far.parse().unwrap();
        InputChange::Device(match (control, down) {
            (control, _) if !control.is_axis() => RawInput::Button { control, down },
            (control, _) if control.device() == Device::Mouse => {
                RawInput::Moved { control, by: far }
            }
            (control, _) => RawInput::Stick { control, at: far },
        })
    }

    /// Hears these and gives what the tick after them gets.
    fn tick(bridge: &mut InputBridge, input: &[&str]) -> Vec<Command> {
        for text in input {
            assert_eq!(bridge.hear(raw(text)), [], "{text}");
        }
        bridge.for_tick()
    }

    const PRESSED: ActionChange = ActionChange::Pressed;
    const RELEASED: ActionChange = ActionChange::Released;
    const fn at(at: f32) -> ActionChange {
        ActionChange::At(at)
    }
    const fn moved(by: f32) -> ActionChange {
        ActionChange::Moved(by)
    }

    #[test]
    fn each_input_gives_the_commands_of_its_actions() {
        // Each line is a game of its own, with a tick after every list.
        let cases: &[&[(&[&str], Told)]] = &[
            // A button goes down and up. Down again says nothing.
            &[
                (&["key:KeyR"], vec![(1, PRESSED)]),
                (&["key:KeyR"], vec![]),
                (&["!key:KeyR"], vec![(1, RELEASED)]),
            ],
            // Both in one tick.
            &[(
                &["mouse:Left", "!mouse:Left"],
                vec![(1, PRESSED), (1, RELEASED)],
            )],
            // Two keys for one action: it is held until both are up.
            &[
                (&["key:KeyR", "pad:South"], vec![(1, PRESSED)]),
                (&["!key:KeyR"], vec![]),
                (&["!pad:South"], vec![(1, RELEASED)]),
            ],
            // A key that nobody uses here.
            &[(&["key:KeyZ", "!key:KeyZ", "pad:RightStickX 1"], vec![])],
            // A stick presses when it is far enough, and lets go when it is well back.
            &[
                (&["pad:RightStickY -0.45"], vec![]),
                (&["pad:RightStickY -0.55"], vec![(1, PRESSED)]),
                (&["pad:RightStickY -0.45"], vec![]),
                (&["pad:RightStickY -0.35"], vec![(1, RELEASED)]),
                (&["pad:RightStickY 1"], vec![]),
            ],
            // Of a stick a tick gets the last place, and only when it is a new one.
            &[
                (
                    &["pad:LeftStickX 0.25", "pad:LeftStickX 0.75"],
                    vec![(10, at(0.75))],
                ),
                (&[], vec![]),
                (&["pad:LeftStickX 0.5", "pad:LeftStickX 0.75"], vec![]),
                (&["pad:LeftStickX 7"], vec![(10, at(1.0))]),
                (&["pad:LeftStickX 0.05"], vec![(10, at(0.0))]),
            ],
            // Of the mouse a tick gets the whole way since the tick before.
            &[
                (
                    &["mouse:X 3", "mouse:X -1", "mouse:Y 9"],
                    vec![(10, moved(2.0))],
                ),
                (&[], vec![]),
                (&["mouse:X 3", "mouse:X -3"], vec![]),
                (&["mouse:X inf", "mouse:X 1"], vec![(10, moved(1.0))]),
            ],
            // Two keys pull at one axis.
            &[
                (&["key:KeyM"], vec![(10, at(1.0))]),
                (&["key:KeyL"], vec![(10, at(0.0))]),
                (&["!key:KeyM"], vec![(10, at(-1.0))]),
                (&["!key:KeyL", "pad:LeftStickX NaN"], vec![(10, at(0.0))]),
            ],
        ];
        for (number, case) in cases.iter().enumerate() {
            let mut bridge = bridge();
            assert_eq!(bridge.hear(InputChange::Context(Play)), []);
            for (input, told) in *case {
                let got = tick(&mut bridge, input);
                assert_eq!(got, commands(told), "case {number}: {input:?}");
            }
        }
    }

    #[test]
    fn a_key_does_what_the_context_says() {
        let mut bridge = bridge();
        assert_eq!(bridge.context(), Menu);
        assert_eq!(bridge.hear(raw("key:Enter")), [MenuStep::Confirm]);
        assert_eq!(bridge.for_tick(), []);
        bridge.hear(raw("!key:Enter"));
        for (context, action) in [(Play, 1), (Text, 2), (Console, 3)] {
            assert_eq!(bridge.hear(InputChange::Context(context)), []);
            assert_eq!(bridge.context(), context);
            let got = tick(&mut bridge, &["key:Enter", "!key:Enter", "mouse:X 2"]);
            let told = [
                (action, PRESSED),
                (action, RELEASED),
                (10 * action, moved(2.0)),
            ];
            assert_eq!(got, commands(&told), "{context:?}");
        }
    }

    #[test]
    fn what_is_held_over_a_change_of_the_context_lets_go() {
        let mut bridge = bridge();
        bridge.hear(InputChange::Context(Play));
        let held = ["key:Enter", "pad:LeftStickX 1"];
        let got = tick(&mut bridge, &held);
        assert_eq!(got, commands(&[(1, PRESSED), (10, at(1.0))]));

        // The mouse moved before the menu opened, and that still counts.
        bridge.hear(raw("mouse:X 5"));
        assert_eq!(bridge.hear(InputChange::Context(Menu)), []);
        let let_go = [(1, RELEASED), (10, moved(5.0)), (10, at(0.0))];
        assert_eq!(bridge.for_tick(), commands(&let_go));
        // The key is still down. It confirms nothing, and rings nothing back in the game.
        assert_eq!(bridge.hear(raw("key:Enter")), []);
        bridge.hear(InputChange::Context(Play));
        assert_eq!(tick(&mut bridge, &["key:Enter", "pad:LeftStickX 0.9"]), []);
        // It was let go, so it counts again.
        let again = [
            "!key:Enter",
            "key:Enter",
            "pad:LeftStickX 0",
            "pad:LeftStickX 1",
        ];
        let got = tick(&mut bridge, &again);
        assert_eq!(got, commands(&[(1, PRESSED), (10, at(1.0))]));
        // The context that is there already changes nothing.
        bridge.hear(InputChange::Context(Play));
        assert_eq!(bridge.for_tick(), []);
    }

    #[test]
    fn a_device_that_is_gone_holds_nothing() {
        let mut bridge = bridge();
        bridge.hear(InputChange::Context(Play));
        tick(&mut bridge, &["key:KeyR", "pad:South", "pad:LeftStickX 1"]);
        bridge.hear(InputChange::Device(RawInput::Gone(Device::Pad)));
        assert_eq!(bridge.for_tick(), commands(&[(10, at(0.0))]));
        bridge.hear(InputChange::Device(RawInput::Gone(Device::Key)));
        assert_eq!(bridge.for_tick(), commands(&[(1, RELEASED)]));
        assert_eq!(tick(&mut bridge, &["key:KeyR"]), commands(&[(1, PRESSED)]));
    }

    #[test]
    fn the_commands_of_a_tick_do_not_depend_on_which_device_told_first() {
        let input = ["pad:South", "key:KeyM", "mouse:X 2", "!pad:South"];
        let orders = [[0, 1, 2, 3], [1, 0, 3, 2], [2, 0, 3, 1], [0, 3, 2, 1]];
        let told = [(1, PRESSED), (1, RELEASED), (10, at(1.0)), (10, moved(2.0))];
        for order in orders {
            let mut bridge = bridge();
            bridge.hear(InputChange::Context(Play));
            let got = tick(&mut bridge, &order.map(|at| input[at]));
            assert_eq!(got, commands(&told), "{order:?}");
        }
    }

    #[test]
    fn an_action_that_another_crate_reads_is_told_at_once_and_with_every_tick() {
        let (turn, ring) = (ActionId::new("play.turn"), ActionId::new("play.ring"));
        let mut defs = ActionDefs::default();
        for def in [
            ActionDef::axis(turn.clone(), Play, "Turn", "Turns.", AXIS),
            ActionDef::button(ring.clone(), Play, "Ring", "Rings.", "key:KeyR"),
        ] {
            defs.add(def.told()).unwrap();
        }
        let mut bridge = InputBridge::default();
        bridge.set_map(InputMap::new(&defs, &Settings::default()));
        bridge.hear(InputChange::Context(Play));
        let is = |action: &ActionId, change| Act::Change(action.clone(), change);
        let ticked = |tick, standing: &[(&ActionId, f32)]| {
            let standing = standing.iter().map(|(id, at)| ((*id).clone(), *at));
            Act::Tick(Tick(tick), standing.collect())
        };
        let tick = |bridge: &mut InputBridge, input: &[&str], number| {
            assert_eq!(tick(bridge, input), [], "no command is made here");
            bridge.mark(Tick(number));
            bridge.take_acts()
        };

        // No tick is needed to hear of the mouse and of a key. A way of no length is none.
        for text in ["mouse:X 3", "mouse:X 0", "mouse:X inf", "key:KeyR"] {
            bridge.hear(raw(text));
        }
        let heard = [
            Act::Context(Play),
            is(&turn, moved(3.0)),
            is(&ring, PRESSED),
        ];
        assert_eq!(bridge.take_acts(), heard);
        // A stick is told with each tick, for as long as it is held.
        let held = [(&ring, 1.0), (&turn, 0.5)];
        assert_eq!(
            tick(&mut bridge, &["pad:LeftStickX 0.5"], 1),
            [ticked(1, &held)]
        );
        assert_eq!(tick(&mut bridge, &[], 2), [ticked(2, &held)]);
        // A menu opens: all of it lets go at once, and what is still held does nothing after it.
        bridge.hear(InputChange::Context(Menu));
        assert_eq!(
            tick(&mut bridge, &["mouse:X 9"], 3),
            [is(&ring, RELEASED), Act::Context(Menu), ticked(3, &[])]
        );
        bridge.hear(InputChange::Context(Play));
        let still = ["key:KeyR", "pad:LeftStickX 0.6"];
        assert_eq!(
            tick(&mut bridge, &still, 4),
            [Act::Context(Play), ticked(4, &[])]
        );
        // It was let go, so it counts again.
        let again = [
            "!key:KeyR",
            "key:KeyR",
            "pad:LeftStickX 0",
            "pad:LeftStickX 0.5",
        ];
        assert_eq!(
            tick(&mut bridge, &again, 5),
            [is(&ring, PRESSED), ticked(5, &held)]
        );
    }

    #[test]
    fn a_controller_goes_through_a_menu_without_a_keyboard() {
        use MenuStep::{Back, Confirm, Down, Left, Next, Previous, Right, Up};
        let mut bridge = bridge();
        for (input, steps) in [
            ("pad:DPadDown", vec![Down]),
            ("pad:LeftStickY -1", vec![]),
            ("!pad:DPadDown", vec![]),
            ("pad:LeftStickY 1", vec![Up]),
            ("pad:LeftStickY 0", vec![]),
            ("pad:DPadLeft", vec![Left]),
            ("pad:LeftStickX 1", vec![Right]),
            ("pad:RightTrigger", vec![Next]),
            ("pad:LeftTrigger", vec![Previous]),
            ("pad:South", vec![Confirm]),
            ("!pad:South", vec![]),
            ("pad:East", vec![Back]),
        ] {
            assert_eq!(bridge.hear(raw(input)), steps, "{input}");
        }
        assert_eq!(bridge.for_tick(), []);
    }

    #[test]
    fn other_keys_let_go_of_the_old_ones_and_the_same_keys_do_not() {
        let mut bridge = bridge();
        bridge.hear(InputChange::Context(Play));
        tick(&mut bridge, &["key:KeyR"]);
        let same = bridge.map().clone();
        bridge.set_map(same.clone());
        assert_eq!(bridge.for_tick(), []);

        let defs = {
            let mut defs = ActionDefs::default();
            for (def, _) in same.iter() {
                defs.add(def.clone()).unwrap();
            }
            defs
        };
        let mut settings = Settings::default();
        for def in defs.iter() {
            settings.declare(def.setting()).unwrap();
        }
        let ring = ActionId::new("play.ring");
        let key: Binding = "key:KeyR".parse().unwrap();
        same.unbind(&mut settings, &ring, key).unwrap();
        bridge.set_map(InputMap::new(&defs, &settings));
        assert_eq!(bridge.for_tick(), commands(&[(1, RELEASED)]));
        assert_eq!(tick(&mut bridge, &["!key:KeyR", "key:KeyR"]), []);
    }
}
