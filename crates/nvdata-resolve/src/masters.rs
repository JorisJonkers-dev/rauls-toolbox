// SPDX-License-Identifier: GPL-3.0-only

//! [`MasterMap`]: the raw ids of one plugin, resolved against a load order.

use crate::{Error, FormId, LoadOrder, PluginKey, PluginSlot, RawFormId};

/// The most masters one plugin names: the file format counts them in one byte, and the value
/// 255 is kept for the plugin itself in a plugin with 255 masters.
pub const MAX_MASTERS: usize = 255;

/// One plugin's master list, resolved to slots.
///
/// In a plugin file the top byte of a form id counts in the plugin's own master list; the
/// byte equal to the number of masters means the plugin itself. A `MasterMap` holds the slot
/// of each master and of the plugin, so [`MasterMap::resolve`] is one index lookup.
///
/// [`MasterMap::new`] refuses a plugin with a master that is not in the load order.
/// [`MasterMap::with_missing`] takes it, and then only the ids of that master resolve to
/// nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MasterMap {
    plugin: PluginKey,
    /// The slot of each master in the file's order, or its name when the load order lacks it; then
    /// the slot of the plugin itself.
    slots: Vec<Result<PluginSlot, String>>,
}

impl MasterMap {
    /// Resolves the master list of `plugin` against `order`.
    ///
    /// # Errors
    /// [`Error::TooManyMasters`] for more than [`MAX_MASTERS`] names,
    /// [`Error::UnknownPlugin`] when `plugin` is not in `order`, [`Error::MissingMaster`] for a
    /// master that is not, and [`Error::EmptyPluginName`] for a name with no base name.
    pub fn new<S: AsRef<str>>(
        order: &LoadOrder,
        plugin: &PluginKey,
        masters: &[S],
    ) -> Result<Self, Error> {
        Self::build(order, plugin, masters, |name| {
            let key = PluginKey::new(name)?;
            order
                .slot_of(&key)
                .map(Ok)
                .ok_or_else(|| Error::MissingMaster {
                    plugin: plugin.to_string(),
                    master: name.to_owned(),
                })
        })
    }

    /// [`MasterMap::new`] for a plugin that may name masters the load order lacks: a missing
    /// master, or a name that is no plugin name, is kept as missing ([`MasterMap::missing`]), and
    /// [`MasterMap::resolve`] refuses the ids of that master only.
    ///
    /// # Errors
    /// [`Error::TooManyMasters`] and [`Error::UnknownPlugin`], as [`MasterMap::new`].
    pub fn with_missing<S: AsRef<str>>(
        order: &LoadOrder,
        plugin: &PluginKey,
        masters: &[S],
    ) -> Result<Self, Error> {
        Self::build(order, plugin, masters, |name| {
            let slot = PluginKey::new(name)
                .ok()
                .and_then(|key| order.slot_of(&key));
            Ok(slot.ok_or_else(|| name.to_owned()))
        })
    }

    fn build<S: AsRef<str>>(
        order: &LoadOrder,
        plugin: &PluginKey,
        masters: &[S],
        slot_of: impl Fn(&str) -> Result<Result<PluginSlot, String>, Error>,
    ) -> Result<Self, Error> {
        if masters.len() > MAX_MASTERS {
            return Err(Error::TooManyMasters {
                plugin: plugin.to_string(),
                count: masters.len(),
            });
        }
        let own = order.slot_of(plugin).ok_or_else(|| Error::UnknownPlugin {
            plugin: plugin.to_string(),
        })?;
        let mut slots = Vec::with_capacity(masters.len() + 1);
        for master in masters {
            slots.push(slot_of(master.as_ref())?);
        }
        slots.push(Ok(own));
        Ok(Self {
            plugin: plugin.clone(),
            slots,
        })
    }

    /// The plugin this map belongs to.
    #[must_use]
    pub const fn plugin(&self) -> &PluginKey {
        &self.plugin
    }

    /// The number of masters, not counting the plugin itself.
    #[must_use]
    pub fn master_count(&self) -> usize {
        self.slots.len() - 1
    }

    /// The slots of the masters that are in the load order, in the file's order.
    pub fn masters(&self) -> impl Iterator<Item = PluginSlot> {
        self.slots[..self.master_count()]
            .iter()
            .filter_map(|slot| slot.as_ref().ok().copied())
    }

    /// The masters that the load order lacks, as the plugin names them. Always empty for a map
    /// from [`MasterMap::new`].
    pub fn missing(&self) -> impl Iterator<Item = &str> {
        self.slots
            .iter()
            .filter_map(|slot| slot.as_ref().err().map(String::as_str))
    }

    /// The session id of a raw id read from this plugin.
    ///
    /// # Errors
    /// [`Error::MasterIndexOutOfRange`] when the top byte is larger than the number of
    /// masters, and [`Error::MissingMaster`] when it names a master that the load order lacks.
    pub fn resolve(&self, raw: RawFormId) -> Result<FormId, Error> {
        match self.slots.get(usize::from(raw.master_index())) {
            Some(Ok(slot)) => Ok(FormId::new(*slot, raw.local())),
            Some(Err(master)) => Err(Error::MissingMaster {
                plugin: self.plugin.to_string(),
                master: master.clone(),
            }),
            None => Err(Error::MasterIndexOutOfRange {
                plugin: self.plugin.to_string(),
                raw: raw.as_u32(),
                masters: self.master_count(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (LoadOrder, PluginKey) {
        let order = LoadOrder::from_names(["Base.esm", "Dlc.esm", "Mod.esp", "Patch.esp"]).unwrap();
        (order, PluginKey::new("Patch.esp").unwrap())
    }

    #[test]
    fn the_master_byte_picks_the_slot_of_that_master() {
        let (order, plugin) = setup();
        // The file lists its masters in its own order, not in load order.
        let map = MasterMap::new(&order, &plugin, &["mod.esp", "BASE.ESM"]).unwrap();
        assert_eq!(map.master_count(), 2);
        assert_eq!(map.plugin(), &plugin);
        assert_eq!(
            map.resolve(RawFormId::new(0x0000_0010)).unwrap().as_u64(),
            0x0200_0010
        );
        assert_eq!(
            map.resolve(RawFormId::new(0x0100_0011)).unwrap().as_u64(),
            0x0000_0011
        );
    }

    #[test]
    fn the_byte_equal_to_the_master_count_is_the_plugin_itself() {
        let (order, plugin) = setup();
        let map = MasterMap::new(&order, &plugin, &["Base.esm"]).unwrap();
        assert_eq!(
            map.resolve(RawFormId::new(0x0100_0abc)).unwrap().as_u64(),
            0x0300_0ABC
        );
        let alone = MasterMap::new(&order, &plugin, &[] as &[&str]).unwrap();
        assert_eq!(
            alone.resolve(RawFormId::new(0x0000_0001)).unwrap().as_u64(),
            0x0300_0001
        );
    }

    #[test]
    fn a_larger_byte_is_an_error_naming_the_plugin_and_the_value() {
        let (order, plugin) = setup();
        let map = MasterMap::new(&order, &plugin, &["Base.esm"]).unwrap();
        let error = map.resolve(RawFormId::new(0x0200_0001)).unwrap_err();
        assert_eq!(
            error,
            Error::MasterIndexOutOfRange {
                plugin: "Patch.esp".into(),
                raw: 0x0200_0001,
                masters: 1
            }
        );
        assert!(map.resolve(RawFormId::new(0xFF00_0001)).is_err());
    }

    #[test]
    fn a_master_missing_from_the_load_order_is_an_error() {
        let (order, plugin) = setup();
        let error = MasterMap::new(&order, &plugin, &["Base.esm", "Gone.esm"]).unwrap_err();
        assert_eq!(
            error,
            Error::MissingMaster {
                plugin: "Patch.esp".into(),
                master: "Gone.esm".into()
            }
        );
    }

    #[test]
    fn a_map_with_a_missing_master_refuses_the_ids_of_that_master_only() {
        let (order, plugin) = setup();
        let names = ["Gone.esm", "", "Dlc.esm"];
        let map = MasterMap::with_missing(&order, &plugin, &names).unwrap();
        assert_eq!(map.missing().collect::<Vec<_>>(), ["Gone.esm", ""]);
        assert_eq!(map.master_count(), 3);
        assert_eq!(map.masters().map(PluginSlot::get).collect::<Vec<_>>(), [1]);
        assert_eq!(
            map.resolve(RawFormId::new(0x0000_0010)),
            Err(Error::MissingMaster {
                plugin: "Patch.esp".into(),
                master: "Gone.esm".into()
            })
        );
        assert!(map.resolve(RawFormId::new(0x0100_0010)).is_err());
        let resolved = |raw| map.resolve(RawFormId::new(raw)).unwrap().as_u64();
        assert_eq!(resolved(0x0200_0010), 0x0100_0010);
        assert_eq!(resolved(0x0300_0010), 0x0300_0010);
    }

    #[test]
    fn a_map_with_no_missing_master_is_the_strict_one() {
        let (order, plugin) = setup();
        let names = ["mod.esp", "Base.esm"];
        assert_eq!(
            MasterMap::with_missing(&order, &plugin, &names),
            MasterMap::new(&order, &plugin, &names)
        );
        let too_many = vec!["Base.esm"; 256];
        assert!(matches!(
            MasterMap::with_missing(&order, &plugin, &too_many),
            Err(Error::TooManyMasters { count: 256, .. })
        ));
    }

    #[test]
    fn a_plugin_outside_the_load_order_is_an_error() {
        let (order, _) = setup();
        let stranger = PluginKey::new("Other.esp").unwrap();
        assert!(matches!(
            MasterMap::new(&order, &stranger, &["Base.esm"]),
            Err(Error::UnknownPlugin { .. })
        ));
    }

    #[test]
    fn at_most_255_masters_are_allowed() {
        let names: Vec<String> = (0..257).map(|n| format!("m{n}.esm")).collect();
        let mut all = names.clone();
        all.push("p.esp".into());
        let order = LoadOrder::from_names(&all).unwrap();
        let plugin = PluginKey::new("p.esp").unwrap();
        let full = MasterMap::new(&order, &plugin, &names[..255]).unwrap();
        assert_eq!(full.master_count(), 255);
        // The byte 255 is the plugin itself (position 257, slot 258: slot 255 is skipped);
        // 254 the last master.
        assert_eq!(
            full.resolve(RawFormId::new(0xFF00_0001))
                .unwrap()
                .slot()
                .get(),
            258
        );
        assert_eq!(
            full.resolve(RawFormId::new(0xFE00_0001))
                .unwrap()
                .slot()
                .get(),
            254
        );
        assert_eq!(
            MasterMap::new(&order, &plugin, &names[..256]).unwrap_err(),
            Error::TooManyMasters {
                plugin: "p.esp".into(),
                count: 256
            }
        );
    }
}
