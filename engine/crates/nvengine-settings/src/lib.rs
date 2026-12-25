// SPDX-License-Identifier: GPL-3.0-only

//! The settings of the engine.
//!
//! A crate declares a setting where it uses it, as a [`SettingDef`]: its name, what it is called and
//! what it does in plain words, which values it has, its default, when a new value counts, and
//! whether it belongs to the player or to the game that is saved. [`SettingDefs`] has all of them,
//! and [`SettingDefs::document`] gives them to whoever shows them.
//!
//! [`Settings`] has the value of every setting. What the player chose is in one file, the
//! [`SettingsFile`].
//!
//! In the app the [`Settings`] are a resource. A plugin [`declare`]s what it uses and reads the value
//! when it needs it. [`SettingsPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod def;
mod defs;
mod file;
mod plugin;
mod settings;
#[cfg(test)]
mod testing;

pub use def::{Owner, SettingDef, SettingKey, SettingType, TakesEffect, TextCheck};
pub use defs::{NotDeclared, SettingDefs, SettingsDocument};
pub use file::{DAMAGED, SettingsFile, SettingsFileError};
pub use nvplay_contract::describe::{Setting, SettingKind, SettingValue};
pub use plugin::{KeepSettingsPlugin, SettingsPlugins, declare, use_file};
pub use settings::{LeftAside, NotSet, Settings, WhyAside};
