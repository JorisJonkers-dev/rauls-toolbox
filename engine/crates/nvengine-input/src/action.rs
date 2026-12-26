// SPDX-License-Identifier: GPL-3.0-only

//! The actions: what a player does, without the key that does it.

use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

use nvengine_settings::{NotDeclared, SettingDef, TextCheck};
use nvsim_core::ModId;
use nvsim_game::Command;

use crate::bridge::{Gives, MenuStep};
use crate::control::{ActionKind, Binding, NotABinding, read_bindings};
use crate::held::ActionChange;

/// The first word of the id of an action of a mod.
const OF_A_MOD: &str = "mod.";

/// The name of an action. One of the engine is fixed in the code, such as `menu.confirm`. One of a
/// code mod has the id of the mod in it, such as `mod.better-doors.open-all`, so it never is one of
/// the engine or of another mod.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActionId(Cow<'static, str>);

impl ActionId {
    /// An action of the engine.
    ///
    /// # Panics
    ///
    /// Panics when the name begins with `mod.`, which is a fault in the code.
    #[must_use]
    pub fn new(name: &'static str) -> Self {
        assert!(!name.starts_with(OF_A_MOD), "`{name}` is a name of a mod");
        Self(Cow::Borrowed(name))
    }

    /// An action of a mod, with the name that its manifest has.
    #[must_use]
    pub fn of_mod(owner: &ModId, name: &str) -> Self {
        Self(Cow::Owned(format!("{OF_A_MOD}{owner}.{name}")))
    }

    /// Whether it is an action of a mod.
    #[must_use]
    pub fn is_of_a_mod(&self) -> bool {
        self.0.starts_with(OF_A_MOD)
    }

    /// The name of the setting that has the keys of this action.
    #[must_use]
    pub fn setting_name(&self) -> String {
        format!("input.bind.{self}")
    }
}

impl fmt::Display for ActionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What the player is doing, which decides what a key means. One key can do another action in each.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum InputContext {
    /// In the world.
    Play,
    /// In a menu. The engine starts in one.
    #[default]
    Menu,
    /// In a field that takes text.
    Text,
    /// In the console.
    Console,
    /// In front of a film. No menu hears a key meanwhile.
    Film,
}

/// An action, as the crate that needs it declares it.
#[derive(Debug, Clone)]
pub struct ActionDef {
    /// Its name.
    pub id: ActionId,
    /// When it can be done.
    pub context: InputContext,
    /// Whether it is pressed or moved.
    pub kind: ActionKind,
    /// What it is called, for the player.
    pub label: String,
    /// What it does, in plain words for the player.
    pub about: String,
    /// What does it as long as the player chose nothing else, as [`read_bindings`] reads it. It is a
    /// choice of this engine and says nothing about any other.
    pub defaults: String,
    /// What it becomes.
    pub gives: Gives,
}

impl ActionDef {
    fn new(
        id: ActionId,
        context: InputContext,
        kind: ActionKind,
        [label, about, defaults]: [&str; 3],
    ) -> Self {
        Self {
            id,
            context,
            kind,
            label: label.to_owned(),
            about: about.to_owned(),
            defaults: defaults.to_owned(),
            gives: Gives::Nothing,
        }
    }

    /// The action, as a step in a menu.
    #[must_use]
    pub fn steps(self, step: MenuStep) -> Self {
        let gives = Gives::Step(step);
        Self { gives, ..self }
    }

    /// The action, as a command of the player. The crate that owns the command says which one what
    /// happens to the action becomes, and whether it becomes one.
    #[must_use]
    pub fn commands(
        self,
        way: impl Fn(ActionChange) -> Option<Command> + Send + Sync + 'static,
    ) -> Self {
        let gives = Gives::Command(Arc::new(way));
        Self { gives, ..self }
    }

    /// The action, for the crate that declares it to read by itself in [`Acts`](crate::Acts). It is for several
    /// actions that make one command together, and for what a player sees before the next tick.
    #[must_use]
    pub fn told(self) -> Self {
        let gives = Gives::Told;
        Self { gives, ..self }
    }

    /// An action that is pressed.
    #[must_use]
    pub fn button(
        id: ActionId,
        context: InputContext,
        label: &str,
        about: &str,
        defaults: &str,
    ) -> Self {
        Self::new(id, context, ActionKind::Button, [label, about, defaults])
    }

    /// An action that has a direction and a strength.
    #[must_use]
    pub fn axis(
        id: ActionId,
        context: InputContext,
        label: &str,
        about: &str,
        defaults: &str,
    ) -> Self {
        Self::new(id, context, ActionKind::Axis, [label, about, defaults])
    }

    /// The setting of the player that has the keys of this action.
    #[must_use]
    pub fn setting(&self) -> SettingDef {
        let check: TextCheck = match self.kind {
            ActionKind::Button => |text| check(text, ActionKind::Button),
            ActionKind::Axis => |text| check(text, ActionKind::Axis),
        };
        let name = self.id.setting_name();
        SettingDef::text(&name, &self.label, &self.about, &self.defaults, check)
    }
}

fn check(text: &str, kind: ActionKind) -> Result<(), String> {
    let read = read_bindings(text, kind);
    read.map(drop).map_err(|error| error.to_string())
}

/// Every action, those of the engine in the order of their names and then those of the mods in the
/// order of the mods. That is also who gets a key first when two want it.
#[derive(Debug, Clone, Default)]
pub struct ActionDefs(Vec<ActionDef>);

/// Why an action cannot be declared. For one of the engine that is a fault in the code, and for one
/// of a mod a fault in its manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotAnAction {
    /// Two actions have one name.
    Twice(ActionId),
    /// The default is none.
    Default(ActionId, NotABinding),
    /// An action of the engine becomes nothing.
    Nothing(ActionId),
    /// Two actions of the engine have the same default in the same context.
    SameDefault(Binding, [ActionId; 2]),
    /// The setting with its keys cannot be declared, for example because the name is none.
    Setting(NotDeclared),
}

impl fmt::Display for NotAnAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Twice(id) => write!(f, "two actions are called `{id}`"),
            Self::Default(id, error) => write!(f, "the default of the action `{id}`: {error}"),
            Self::Nothing(id) => write!(f, "the action `{id}` does nothing"),
            Self::SameDefault(binding, [one, other]) => {
                write!(f, "`{binding}` is the default of `{one}` and of `{other}`")
            }
            Self::Setting(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for NotAnAction {}

impl ActionDefs {
    /// Adds an action. An action of a mod can have a default that is taken: it starts without that
    /// one then ([`InputMap::conflicts`](crate::InputMap::conflicts)).
    ///
    /// # Errors
    ///
    /// Returns [`NotAnAction`] when something is wrong with it. Then nothing is added.
    pub fn add(&mut self, def: ActionDef) -> Result<(), NotAnAction> {
        let read = |def: &ActionDef| {
            let bindings = read_bindings(&def.defaults, def.kind);
            bindings.map_err(|error| NotAnAction::Default(def.id.clone(), error))
        };
        let wanted = read(&def)?;
        if matches!(def.gives, Gives::Nothing) && !def.id.is_of_a_mod() {
            return Err(NotAnAction::Nothing(def.id));
        }
        for other in &self.0 {
            if other.id == def.id {
                return Err(NotAnAction::Twice(def.id));
            }
            let of_a_mod = def.id.is_of_a_mod() || other.id.is_of_a_mod();
            if of_a_mod || other.context != def.context {
                continue;
            }
            for taken in read(other)? {
                if let Some(same) = wanted.iter().find(|wanted| wanted.meets(taken)) {
                    let both = [other.id.clone(), def.id];
                    return Err(NotAnAction::SameDefault(*same, both));
                }
            }
        }
        let place = if def.id.is_of_a_mod() {
            self.0.len()
        } else {
            let before = |other: &ActionDef| !other.id.is_of_a_mod() && other.id < def.id;
            self.0.partition_point(before)
        };
        self.0.insert(place, def);
        Ok(())
    }

    /// The actions in their order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &ActionDef> {
        self.0.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action(name: &'static str, context: InputContext, defaults: &str) -> ActionDef {
        ActionDef::button(ActionId::new(name), context, "A", "Does a.", defaults).commands(|_| None)
    }

    fn of_a_mod(owner: &str, name: &str) -> ActionDef {
        let id = ActionId::of_mod(&owner.parse().unwrap(), name);
        ActionDef::button(id, InputContext::Play, "A", "Does a.", "key:KeyA")
    }

    #[test]
    fn the_actions_of_the_engine_come_by_name_and_those_of_the_mods_as_the_mods_do() {
        let mut defs = ActionDefs::default();
        for def in [
            of_a_mod("lamps", "a"),
            action("play.b", InputContext::Play, ""),
            of_a_mod("doors", "a"),
            action("play.a", InputContext::Play, ""),
        ] {
            defs.add(def).unwrap();
        }
        let names: Vec<_> = defs.iter().map(|def| def.id.to_string()).collect();
        assert_eq!(names, ["play.a", "play.b", "mod.lamps.a", "mod.doors.a"]);
    }

    #[test]
    fn a_fault_in_a_declaration_is_refused_with_the_names() {
        let mut defs = ActionDefs::default();
        let play = InputContext::Play;
        defs.add(action("play.ring", play, "key:KeyB pad:South"))
            .unwrap();
        for (def, told) in [
            (
                action("play.ring", play, ""),
                "two actions are called `play.ring`",
            ),
            (
                action("play.clap", play, "key:Shift"),
                "the default of the action `play.clap`: `key:Shift` is no key, button or axis",
            ),
            (
                action("play.wave", play, "key:KeyV pad:South"),
                "`pad:South` is the default of `play.ring` and of `play.wave`",
            ),
        ] {
            assert_eq!(defs.add(def).unwrap_err().to_string(), told);
        }
        assert_eq!(defs.iter().len(), 1);
        // In another context the button is free, and a mod may want what is taken.
        defs.add(action("menu.confirm", InputContext::Menu, "pad:South"))
            .unwrap();
        let mut greedy = of_a_mod("lamps", "a");
        greedy.defaults = "key:KeyB".to_owned();
        defs.add(greedy).unwrap();
    }

    #[test]
    #[should_panic(expected = "`mod.lamps.a` is a name of a mod")]
    fn the_engine_cannot_take_a_name_of_a_mod() {
        let _ = ActionId::new("mod.lamps.a");
    }

    #[test]
    fn the_keys_of_an_action_are_a_setting_that_takes_only_bindings_of_its_kind() {
        let setting = action("play.ring", InputContext::Play, "key:KeyB").setting();
        assert_eq!(setting.name(), "input.bind.play.ring");
        let value = |text: &str| nvengine_settings::SettingValue::Text(text.to_owned());
        assert_eq!(setting.accepts(&value("key:KeyJ pad:LeftStickY+")), Ok(()));
        let refused = setting.accepts(&value("pad:LeftStickY"));
        assert!(refused.unwrap_err().contains("without a direction"));
    }
}
