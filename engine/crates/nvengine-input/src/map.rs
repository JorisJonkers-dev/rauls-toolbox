// SPDX-License-Identifier: GPL-3.0-only

//! Which key does which action.

use std::fmt;

use nvengine_settings::{NotSet, SettingValue, Settings};

use crate::action::{ActionDef, ActionDefs, ActionId, InputContext};
use crate::bridge::Gives;
use crate::control::{Binding, NotABinding, read_bindings, write_bindings};

/// Which key does which action, made from the declarations and from what the player chose.
///
/// The settings of the player are what counts, and this follows from them: it is made anew when they
/// change. In one context a key does one action. What the player chose comes first, then the
/// defaults of the engine, then those of the mods in their order. Who comes later and finds a key
/// taken goes without it, and [`InputMap::conflicts`] says so.
#[derive(Debug, Clone, Default)]
pub struct InputMap {
    actions: Vec<(ActionDef, Vec<Binding>)>,
    conflicts: Vec<Conflict>,
}

/// Two actions want the same key in the same context, and one of them has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    /// The action that goes without the key.
    pub action: ActionId,
    /// The key that it wants.
    pub binding: Binding,
    /// The action that has it.
    pub held_by: ActionId,
}

impl fmt::Display for Conflict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            action,
            binding,
            held_by,
        } = self;
        write!(
            f,
            "`{action}` cannot have `{binding}`, because `{held_by}` has it"
        )
    }
}

/// Why a key was not bound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotBound {
    /// There is no such action.
    Unknown(ActionId),
    /// The key cannot do this action.
    DoesNotFit(NotABinding),
    /// Another action has it. Take it from that one first.
    Taken(Conflict),
    /// The settings refuse it, because they do not have the action.
    NotSet(NotSet),
}

impl fmt::Display for NotBound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(action) => write!(f, "there is no action `{action}`"),
            Self::DoesNotFit(error) => error.fmt(f),
            Self::Taken(conflict) => conflict.fmt(f),
            Self::NotSet(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for NotBound {}

impl InputMap {
    /// The map of these actions with what the player chose.
    #[must_use]
    pub fn new(defs: &ActionDefs, settings: &Settings) -> Self {
        Self::of(defs.iter(), settings)
    }

    fn of<'a>(defs: impl Iterator<Item = &'a ActionDef>, settings: &Settings) -> Self {
        let mut map = Self {
            actions: defs.map(|def| (def.clone(), Vec::new())).collect(),
            conflicts: Vec::new(),
        };
        for chosen in [true, false] {
            for at in 0..map.actions.len() {
                let def = &map.actions[at].0;
                let name = def.id.setting_name();
                if settings.is_chosen(&name) == chosen {
                    let wanted = match settings.value(&name) {
                        Some(SettingValue::Text(text)) => text.clone(),
                        _ => def.defaults.clone(),
                    };
                    map.give(at, &wanted);
                }
            }
        }
        map
    }

    /// The same actions with the keys that the settings have now.
    fn as_of(&self, settings: &Settings) -> Self {
        Self::of(self.actions.iter().map(|(def, _)| def), settings)
    }

    /// Gives an action what it wants and nobody has. The text was checked when it was declared or
    /// chosen, so one that cannot be read gives nothing.
    fn give(&mut self, at: usize, wanted: &str) {
        let def = &self.actions[at].0;
        let (action, context) = (def.id.clone(), def.context);
        for binding in read_bindings(wanted, def.kind).unwrap_or_default() {
            match self.holder(context, binding) {
                Some(held_by) if held_by != action => self.conflicts.push(Conflict {
                    action: action.clone(),
                    binding,
                    held_by,
                }),
                _ => self.actions[at].1.push(binding),
            }
        }
    }

    /// The action that has something of this binding in a context.
    fn holder(&self, context: InputContext, binding: Binding) -> Option<ActionId> {
        let mut there = self
            .actions
            .iter()
            .filter(|(def, _)| def.context == context);
        let has = |(_, bindings): &&(ActionDef, Vec<Binding>)| {
            bindings.iter().any(|theirs| theirs.meets(binding))
        };
        there.find(has).map(|(def, _)| def.id.clone())
    }

    /// Every action with what does it, in the order of [`ActionDefs`].
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&ActionDef, &[Binding])> {
        self.actions
            .iter()
            .map(|(def, bindings)| (def, &bindings[..]))
    }

    /// What does this action. An empty list means that nothing does.
    #[must_use]
    pub fn bindings(&self, action: &ActionId) -> &[Binding] {
        let mut all = self.iter();
        all.find(|(def, _)| def.id == *action)
            .map_or(&[], |(_, bindings)| bindings)
    }

    /// What this action becomes.
    pub(crate) fn gives(&self, action: &ActionId) -> Option<&Gives> {
        self.def(action).ok().map(|def| &def.gives)
    }

    /// Whether the same keys do the same actions in both.
    pub(crate) fn has_the_same_keys(&self, other: &Self) -> bool {
        let same = |((one, keys), (other, others)): ((&ActionDef, &[_]), (&ActionDef, &[_]))| {
            one.id == other.id && keys == others
        };
        self.actions.len() == other.actions.len() && self.iter().zip(other.iter()).all(same)
    }

    /// Who goes without a key that somebody else has, such as a mod whose default is taken. The
    /// settings page shows them.
    #[must_use]
    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }

    /// Lets a key do an action too, as a setting of the player. This map stays as it is: make a new
    /// one from the settings. What was bound since this one was made counts here all the same.
    ///
    /// # Errors
    ///
    /// Returns [`NotBound`] when the key is taken or cannot do the action. Then nothing is changed.
    pub fn bind(
        &self,
        settings: &mut Settings,
        action: &ActionId,
        binding: Binding,
    ) -> Result<(), NotBound> {
        let def = self.def(action)?;
        let binding = binding.fits(def.kind).map_err(NotBound::DoesNotFit)?;
        let now = self.as_of(settings);
        match now.holder(def.context, binding) {
            Some(held_by) if held_by != *action => Err(NotBound::Taken(Conflict {
                action: action.clone(),
                binding,
                held_by,
            })),
            _ => {
                let has = now.bindings(action);
                let new = Some(&binding).filter(|new| !has.contains(new));
                choose(settings, action, has.iter().chain(new))
            }
        }
    }

    /// Takes a key from an action, as a setting of the player. It goes back to its default with
    /// [`Settings::reset`] of its [`ActionId::setting_name`].
    ///
    /// # Errors
    ///
    /// Returns [`NotBound`] when there is no such action.
    pub fn unbind(
        &self,
        settings: &mut Settings,
        action: &ActionId,
        binding: Binding,
    ) -> Result<(), NotBound> {
        self.def(action)?;
        let now = self.as_of(settings);
        let left = now.bindings(action).iter().filter(|one| **one != binding);
        choose(settings, action, left)
    }

    fn def(&self, action: &ActionId) -> Result<&ActionDef, NotBound> {
        let mut all = self.iter();
        let found = all.find(|(def, _)| def.id == *action);
        found
            .map(|(def, _)| def)
            .ok_or_else(|| NotBound::Unknown(action.clone()))
    }
}

fn choose<'a>(
    settings: &mut Settings,
    action: &ActionId,
    bindings: impl Iterator<Item = &'a Binding>,
) -> Result<(), NotBound> {
    let bindings: Vec<_> = bindings.copied().collect();
    let text = SettingValue::Text(write_bindings(&bindings));
    let set = settings.set(&action.setting_name(), text);
    set.map(drop).map_err(NotBound::NotSet)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAY: InputContext = InputContext::Play;

    fn id(name: &'static str) -> ActionId {
        ActionId::new(name)
    }

    fn of_a_mod(owner: &str) -> ActionId {
        ActionId::of_mod(&owner.parse().unwrap(), "open")
    }

    /// Ring and wave of the engine, confirm in a menu, and two mods that want what is taken.
    fn actions() -> ActionDefs {
        let button = |id, context, defaults| {
            ActionDef::button(id, context, "A", "Does a.", defaults).commands(|_| None)
        };
        let mut defs = ActionDefs::default();
        for def in [
            button(id("play.ring"), PLAY, "key:KeyB pad:South"),
            button(id("play.wave"), PLAY, "key:KeyV"),
            button(id("menu.confirm"), InputContext::Menu, "key:KeyB"),
            button(of_a_mod("doors"), PLAY, "key:KeyO pad:South"),
            button(of_a_mod("lamps"), PLAY, "key:KeyO"),
        ] {
            defs.add(def).unwrap();
        }
        defs
    }

    /// The settings of these actions, with what the player chose for some.
    fn settings(chosen: &[(&ActionId, &str)]) -> Settings {
        let mut settings = Settings::default();
        for def in actions().iter() {
            settings.declare(def.setting()).unwrap();
        }
        for (action, text) in chosen {
            let text = SettingValue::Text((*text).to_owned());
            settings.set(&action.setting_name(), text).unwrap();
        }
        settings
    }

    fn keys(map: &InputMap, action: &ActionId) -> String {
        write_bindings(map.bindings(action))
    }

    #[test]
    fn a_mod_whose_default_is_taken_starts_without_it_and_that_can_be_seen() {
        let map = InputMap::new(&actions(), &settings(&[]));
        assert_eq!(keys(&map, &id("play.ring")), "key:KeyB pad:South");
        assert_eq!(keys(&map, &id("menu.confirm")), "key:KeyB");
        let (doors, lamps) = (of_a_mod("doors"), of_a_mod("lamps"));
        assert_eq!(keys(&map, &doors), "key:KeyO");
        assert_eq!(keys(&map, &lamps), "");
        let told: Vec<_> = map.conflicts().iter().map(ToString::to_string).collect();
        assert_eq!(
            told,
            [
                "`mod.doors.open` cannot have `pad:South`, because `play.ring` has it",
                "`mod.lamps.open` cannot have `key:KeyO`, because `mod.doors.open` has it",
            ]
        );
    }

    #[test]
    fn what_the_player_chose_comes_before_every_default() {
        let lamps = of_a_mod("lamps");
        let settings = settings(&[(&lamps, "key:KeyV key:KeyO")]);
        let map = InputMap::new(&actions(), &settings);
        assert_eq!(keys(&map, &lamps), "key:KeyV key:KeyO");
        assert_eq!(keys(&map, &id("play.wave")), "");
        assert_eq!(keys(&map, &of_a_mod("doors")), "");
        let conflicts = map.conflicts().iter();
        let held: Vec<_> = conflicts.map(|one| (&one.action, &one.held_by)).collect();
        let (wave, doors, ring) = (id("play.wave"), of_a_mod("doors"), id("play.ring"));
        assert_eq!(held, [(&wave, &lamps), (&doors, &lamps), (&doors, &ring)]);
    }

    #[test]
    fn a_key_that_is_taken_is_a_conflict_with_the_name_of_who_has_it() {
        let mut settings = settings(&[]);
        let map = InputMap::new(&actions(), &settings);
        let (ring, wave) = (id("play.ring"), id("play.wave"));
        let bell: Binding = "key:KeyB".parse().unwrap();
        let refused = map.bind(&mut settings, &wave, bell).unwrap_err();
        let told = "`play.wave` cannot have `key:KeyB`, because `play.ring` has it";
        assert_eq!(refused.to_string(), told);
        assert_eq!(
            keys(&InputMap::new(&actions(), &settings), &wave),
            "key:KeyV"
        );

        // It is free once the other one gives it up, also for the same map.
        map.unbind(&mut settings, &ring, bell).unwrap();
        map.bind(&mut settings, &wave, bell).unwrap();
        let map = InputMap::new(&actions(), &settings);
        assert_eq!(keys(&map, &ring), "pad:South");
        assert_eq!(keys(&map, &wave), "key:KeyV key:KeyB");
        // The bindings are settings of the player.
        let chosen = settings.chosen(&wave.setting_name());
        assert_eq!(
            chosen,
            Some(&SettingValue::Text("key:KeyV key:KeyB".to_owned()))
        );
        // What it has already is not written twice.
        let before = settings.clone();
        map.bind(&mut settings, &wave, bell).unwrap();
        let name = wave.setting_name();
        assert_eq!(settings.chosen(&name), before.chosen(&name));
        // Back to the default, which is taken now in part.
        settings.reset(&ring.setting_name()).unwrap();
        let map = InputMap::new(&actions(), &settings);
        assert_eq!(keys(&map, &ring), "pad:South");
        assert_eq!(map.conflicts()[0].held_by, wave);
    }

    #[test]
    fn what_cannot_be_bound_is_named() {
        let mut settings = settings(&[]);
        let map = InputMap::new(&actions(), &settings);
        let stick: Binding = "pad:LeftStickY".parse().unwrap();
        let refused = map.bind(&mut settings, &id("play.ring"), stick);
        assert!(
            matches!(refused, Err(NotBound::DoesNotFit(_))),
            "{refused:?}"
        );
        let refused = map
            .bind(&mut settings, &id("play.sing"), stick)
            .unwrap_err();
        assert_eq!(refused.to_string(), "there is no action `play.sing`");
        assert_eq!(
            map.unbind(&mut settings, &id("play.sing"), stick),
            Err(refused)
        );
        // Settings of another map do not know the action.
        let refused = map.unbind(&mut Settings::default(), &id("play.ring"), stick);
        let told = "there is no setting `input.bind.play.ring`";
        assert_eq!(refused.unwrap_err().to_string(), told);
    }
}
