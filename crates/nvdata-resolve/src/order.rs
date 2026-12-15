// SPDX-License-Identifier: GPL-3.0-only

//! [`LoadOrder`]: the plugins in order, each with its slot.

use std::collections::HashMap;

use crate::{Error, FormId, FormKey, PluginKey, PluginSlot};

/// An ordered list of plugins, each at one slot.
///
/// There is no table of fixed size: the list is a `Vec` and an index by folded name, so a
/// lookup of a slot by key or of a key by slot is O(1) on average. The list is refused when it
/// is longer than the slots allow ([`LoadOrder::MAX_PLUGINS`]). The n-th plugin (0-based) is at
/// slot n below 255 and at slot n + 1 from there on ([`PluginSlot::from_position`]), so no
/// plugin holds [`PluginSlot::RUN_TIME`].
#[derive(Debug, Clone, Default)]
pub struct LoadOrder {
    keys: Vec<PluginKey>,
    slots: HashMap<PluginKey, PluginSlot>,
}

impl LoadOrder {
    /// The most plugins a load order holds: the number of slots minus the run-time place.
    pub const MAX_PLUGINS: usize = PluginSlot::MAX.get() as usize;

    /// The load order of these plugin names, in order.
    ///
    /// # Errors
    /// [`Error::TooManyPlugins`] when the list is longer than [`LoadOrder::MAX_PLUGINS`] (an
    /// iterator that says it is longer is refused before anything is read from it),
    /// [`Error::EmptyPluginName`] for a name with no base name, and
    /// [`Error::DuplicatePlugin`] for two names that fold to the same key.
    pub fn from_names<I, S>(names: I) -> Result<Self, Error>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let names = names.into_iter();
        let hint = names.size_hint().0;
        Self::check_len(hint)?;
        let mut order = Self {
            keys: Vec::with_capacity(hint),
            slots: HashMap::with_capacity(hint),
        };
        for name in names {
            order.push(PluginKey::new(name.as_ref())?)?;
        }
        Ok(order)
    }

    /// Checks a length against [`LoadOrder::MAX_PLUGINS`] without building anything.
    ///
    /// # Errors
    /// [`Error::TooManyPlugins`] when `len` is too long.
    pub const fn check_len(len: usize) -> Result<(), Error> {
        if len > Self::MAX_PLUGINS {
            Err(Error::TooManyPlugins {
                len,
                max: Self::MAX_PLUGINS,
            })
        } else {
            Ok(())
        }
    }

    fn push(&mut self, key: PluginKey) -> Result<(), Error> {
        Self::check_len(self.keys.len() + 1)?;
        if let Some(&slot) = self.slots.get(&key) {
            return Err(Error::DuplicatePlugin {
                first: slot
                    .position()
                    .map_or_else(String::new, |at| self.keys[at].to_string()),
                second: key.to_string(),
            });
        }
        let slot = PluginSlot::from_position(self.keys.len())?;
        self.slots.insert(key.clone(), slot);
        self.keys.push(key);
        Ok(())
    }

    /// The number of plugins.
    #[must_use]
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Whether there are no plugins.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// The slot of a plugin, if it is in the load order.
    #[must_use]
    pub fn slot_of(&self, key: &PluginKey) -> Option<PluginSlot> {
        self.slots.get(key).copied()
    }

    /// The plugin at a slot, if one holds it. The run-time place holds none.
    #[must_use]
    pub fn key_of(&self, slot: PluginSlot) -> Option<&PluginKey> {
        self.keys.get(slot.position()?)
    }

    /// The plugins in order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &PluginKey> {
        self.keys.iter()
    }

    /// The key of a session id: the plugin that holds its slot, and the local id.
    ///
    /// # Errors
    /// [`Error::RunTimeForm`] for a form made at run time, which belongs to no plugin, and
    /// [`Error::UnknownSlot`] for a slot beyond the load order.
    pub fn to_key(&self, id: FormId) -> Result<FormKey, Error> {
        if id.is_run_time() {
            return Err(Error::RunTimeForm { id: id.as_u64() });
        }
        let plugin = self.key_of(id.slot()).ok_or(Error::UnknownSlot {
            slot: id.slot().get(),
        })?;
        Ok(FormKey::new(plugin.clone(), id.local()))
    }

    /// The session id of a key in this load order.
    ///
    /// # Errors
    /// [`Error::UnknownPlugin`] when the plugin is not in the load order.
    pub fn from_key(&self, key: &FormKey) -> Result<FormId, Error> {
        let slot = self
            .slot_of(&key.plugin)
            .ok_or_else(|| Error::UnknownPlugin {
                plugin: key.plugin.to_string(),
            })?;
        Ok(FormId::new(slot, key.local))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LocalId;

    fn order(names: &[&str]) -> LoadOrder {
        LoadOrder::from_names(names).unwrap()
    }

    #[test]
    fn slots_follow_the_order() {
        let order = order(&["A.esm", "B.esp", "c.esp"]);
        assert_eq!(order.len(), 3);
        assert!(!order.is_empty());
        let a = PluginKey::new("a.ESM").unwrap();
        assert_eq!(order.slot_of(&a).map(PluginSlot::get), Some(0));
        assert_eq!(
            order
                .slot_of(&PluginKey::new("C.ESP").unwrap())
                .map(PluginSlot::get),
            Some(2)
        );
        assert_eq!(order.slot_of(&PluginKey::new("d.esp").unwrap()), None);
        assert_eq!(
            order.key_of(PluginSlot::new(1).unwrap()).unwrap().as_str(),
            "B.esp"
        );
        assert_eq!(order.key_of(PluginSlot::new(3).unwrap()), None);
        assert_eq!(order.iter().len(), 3);
        assert!(LoadOrder::default().is_empty());
    }

    #[test]
    fn a_duplicate_after_folding_is_refused_naming_both() {
        let error = LoadOrder::from_names(["A.esm", "b.esp", "Data\\a.ESM"]).unwrap_err();
        assert_eq!(
            error,
            Error::DuplicatePlugin {
                first: "A.esm".into(),
                second: "a.ESM".into()
            }
        );
    }

    #[test]
    fn an_empty_name_is_refused() {
        assert!(matches!(
            LoadOrder::from_names(["A.esm", ""]),
            Err(Error::EmptyPluginName { .. })
        ));
    }

    #[test]
    fn the_length_limit_is_the_slots_minus_the_run_time_place() {
        assert_eq!(LoadOrder::MAX_PLUGINS, (1 << 29) - 1);
        assert!(LoadOrder::check_len(LoadOrder::MAX_PLUGINS).is_ok());
        // The last plugin sits in the last slot.
        assert_eq!(
            PluginSlot::from_position(LoadOrder::MAX_PLUGINS - 1).unwrap(),
            PluginSlot::MAX
        );
    }

    #[test]
    fn no_plugin_holds_slot_255() {
        let all: Vec<String> = (0..300).map(|n| format!("p{n}.esp")).collect();
        let order = LoadOrder::from_names(&all).unwrap();
        let slot = |n: usize| {
            order
                .slot_of(&PluginKey::new(&all[n]).unwrap())
                .unwrap()
                .get()
        };
        assert_eq!(
            (slot(253), slot(254), slot(255), slot(256)),
            (253, 254, 256, 257)
        );
        assert_eq!(slot(299), 300);
        assert!(
            order
                .iter()
                .all(|key| !order.slot_of(key).unwrap().is_run_time())
        );
        assert_eq!(order.key_of(PluginSlot::RUN_TIME), None);
        let key_at = |slot: u32| {
            order
                .key_of(PluginSlot::new(slot).unwrap())
                .unwrap()
                .as_str()
        };
        assert_eq!(key_at(254), "p254.esp");
        assert_eq!(key_at(256), "p255.esp");
        assert_eq!(key_at(300), "p299.esp");
        assert_eq!(order.key_of(PluginSlot::new(301).unwrap()), None);
    }

    #[test]
    fn one_plugin_more_than_the_slots_allow_is_refused_without_building_it() {
        let too_long = LoadOrder::MAX_PLUGINS + 1;
        assert_eq!(
            LoadOrder::check_len(too_long),
            Err(Error::TooManyPlugins {
                len: too_long,
                max: LoadOrder::MAX_PLUGINS
            })
        );
        // The iterator says how long it is, so the refusal comes before any entry is made.
        let names = std::iter::repeat_n("same.esp", too_long);
        assert_eq!(
            LoadOrder::from_names(names).unwrap_err(),
            Error::TooManyPlugins {
                len: too_long,
                max: LoadOrder::MAX_PLUGINS
            }
        );
    }

    #[test]
    fn keys_and_ids_convert_both_ways() {
        let order = order(&["A.esm", "B.esp"]);
        let key = FormKey::new(
            PluginKey::new("b.ESP").unwrap(),
            LocalId::new(0x42).unwrap(),
        );
        let id = order.from_key(&key).unwrap();
        assert_eq!(id.as_u64(), 0x0100_0042);
        assert_eq!(order.to_key(id).unwrap(), key);
        assert_eq!(order.to_key(id).unwrap().plugin.as_str(), "B.esp");
    }

    #[test]
    fn unknown_plugins_slots_and_run_time_forms_have_no_conversion() {
        let order = order(&["A.esm"]);
        let stranger = FormKey::new(PluginKey::new("z.esp").unwrap(), LocalId::MAX);
        assert_eq!(
            order.from_key(&stranger),
            Err(Error::UnknownPlugin {
                plugin: "z.esp".into()
            })
        );
        assert_eq!(
            order.to_key(FormId::from_parts(5, 1).unwrap()),
            Err(Error::UnknownSlot { slot: 5 })
        );
        let made = FormId::run_time(LocalId::new(1).unwrap());
        assert_eq!(
            order.to_key(made),
            Err(Error::RunTimeForm { id: made.as_u64() })
        );
    }
}
