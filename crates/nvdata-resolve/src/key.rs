// SPDX-License-Identifier: GPL-3.0-only

//! [`PluginKey`] and [`FormKey`]: the names that survive a change of load order.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::str::FromStr;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{Error, LocalId};

/// A plugin's name, folded by one rule so that two spellings of a name are the same plugin.
///
/// The rule: take the base name (everything after the last `\` or `/`, both are separators on
/// every platform), then the Unicode lower case of it (`str::to_lowercase`, which also picks the final sigma by its place in the name). Comparison and
/// hashing use the folded name; [`PluginKey::as_str`] and `Display` keep the spelling the key
/// was made with, without the folder. A key is cheap to clone.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PluginKey {
    shown: Arc<str>,
    folded: Arc<str>,
}

impl PluginKey {
    /// A key for this plugin name or path.
    ///
    /// # Errors
    /// [`Error::EmptyPluginName`] when nothing is left after the last separator.
    pub fn new(name: &str) -> Result<Self, Error> {
        let base = name.rsplit(['\\', '/']).next().unwrap_or(name);
        if base.is_empty() {
            return Err(Error::EmptyPluginName {
                name: name.to_owned(),
            });
        }
        let shown: Arc<str> = Arc::from(base);
        let lower = base.to_lowercase();
        let folded = if *lower == *base {
            Arc::clone(&shown)
        } else {
            Arc::from(lower)
        };
        Ok(Self { shown, folded })
    }

    /// The name as it was written, without its folder.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.shown
    }

    /// The folded name that comparison uses.
    #[must_use]
    pub fn folded(&self) -> &str {
        &self.folded
    }
}

impl PartialEq for PluginKey {
    fn eq(&self, other: &Self) -> bool {
        self.folded == other.folded
    }
}

impl Eq for PluginKey {}

impl Hash for PluginKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.folded.hash(state);
    }
}

impl PartialOrd for PluginKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PluginKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.folded.cmp(&other.folded)
    }
}

impl fmt::Display for PluginKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.shown)
    }
}

impl FromStr for PluginKey {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        Self::new(text)
    }
}

impl TryFrom<String> for PluginKey {
    type Error = Error;

    fn try_from(text: String) -> Result<Self, Error> {
        Self::new(&text)
    }
}

impl From<PluginKey> for String {
    fn from(key: PluginKey) -> Self {
        key.shown.as_ref().to_owned()
    }
}

/// The id that survives a change of load order: a plugin and a local id in it.
///
/// Saves, the launch plan, co-op and logs meant for later reading use it. Text and serde form:
/// `Plugin.esm:00ABCDEF`, the plugin as written, a colon, six hex digits. Reading accepts one
/// to six digits in either case, and splits at the last colon.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct FormKey {
    /// The plugin that owns the form.
    pub plugin: PluginKey,
    /// The form's id inside that plugin.
    pub local: LocalId,
}

impl FormKey {
    /// A key from its parts.
    #[must_use]
    pub const fn new(plugin: PluginKey, local: LocalId) -> Self {
        Self { plugin, local }
    }
}

impl fmt::Display for FormKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.plugin, self.local)
    }
}

impl FromStr for FormKey {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let bad = |reason| Error::BadText {
            text: text.to_owned(),
            reason,
        };
        let (plugin, local) = text.rsplit_once(':').ok_or_else(|| bad("no `:`"))?;
        if local.is_empty() || local.len() > 6 || !local.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(bad("the local id is one to six hex digits"));
        }
        let local = u32::from_str_radix(local, 16).map_err(|_| bad("not a number"))?;
        Ok(Self::new(PluginKey::new(plugin)?, LocalId::new(local)?))
    }
}

impl TryFrom<String> for FormKey {
    type Error = Error;

    fn try_from(text: String) -> Result<Self, Error> {
        text.parse()
    }
}

impl From<FormKey> for String {
    fn from(key: FormKey) -> Self {
        key.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn key(name: &str) -> PluginKey {
        PluginKey::new(name).unwrap()
    }

    #[test]
    fn names_fold_by_case_and_ignore_the_folder() {
        assert_eq!(key("FalloutNV.esm"), key("falloutnv.ESM"));
        assert_eq!(key("Data\\Mod.esp"), key("mod.esp"));
        assert_eq!(key("Data/Sub\\Mod.esp"), key("MOD.ESP"));
        assert_ne!(key("a.esp"), key("b.esp"));
        assert_ne!(key("a.esp"), key("a.esm"));
    }

    #[test]
    fn folding_is_by_unicode_lower_case_not_ascii_only() {
        assert_eq!(key("ÄÖÜ.esp"), key("äöü.esp"));
        assert_eq!(key("ΟΔΟΣ").folded(), "οδος");
        assert_eq!(key("ÉCOLE.esp"), key("école.ESP"));
    }

    #[test]
    fn the_original_spelling_is_kept_for_display() {
        let k = key("C:\\Games\\Data\\MyMod.ESP");
        assert_eq!(k.as_str(), "MyMod.ESP");
        assert_eq!(k.to_string(), "MyMod.ESP");
        assert_eq!(k.folded(), "mymod.esp");
    }

    #[test]
    fn equal_names_hash_alike_and_order_by_the_folded_name() {
        let set: HashSet<_> = [key("A.esp"), key("a.ESP"), key("b.esp")].into();
        assert_eq!(set.len(), 2);
        assert!(key("A.esp") < key("b.esp"));
        assert_eq!(key("A.esp").cmp(&key("a.esp")), std::cmp::Ordering::Equal);
    }

    #[test]
    fn a_name_with_no_base_is_refused() {
        for name in ["", "Data\\", "x/", "/"] {
            assert_eq!(
                PluginKey::new(name),
                Err(Error::EmptyPluginName { name: name.into() })
            );
        }
    }

    #[test]
    fn a_form_key_is_written_and_read_as_name_colon_six_digits() {
        let k = FormKey::new(key("My Mod.esp"), LocalId::new(0xAB).unwrap());
        assert_eq!(k.to_string(), "My Mod.esp:0000AB");
        assert_eq!("My Mod.esp:0000AB".parse::<FormKey>().unwrap(), k);
        assert_eq!("my mod.ESP:ab".parse::<FormKey>().unwrap(), k);
        // A colon inside the name is kept: the split is at the last one.
        let odd = "a:b.esp:000001".parse::<FormKey>().unwrap();
        assert_eq!(odd.plugin.as_str(), "a:b.esp");
        assert_eq!(odd.to_string().parse::<FormKey>().unwrap(), odd);
    }

    #[test]
    fn bad_form_keys_are_refused() {
        for text in [
            "",
            "a.esp",
            "a.esp:",
            "a.esp:1234567",
            "a.esp:zz",
            ":000001",
            "a.esp:+1",
        ] {
            assert!(text.parse::<FormKey>().is_err(), "{text}");
        }
    }

    #[test]
    fn serde_form_is_a_plain_string_and_reads_back() {
        let k = FormKey::new(key("A.esm"), LocalId::new(0x12_3456).unwrap());
        let json = serde_json::to_string(&k).unwrap();
        assert_eq!(json, "\"A.esm:123456\"");
        assert_eq!(serde_json::from_str::<FormKey>(&json).unwrap(), k);
        assert_eq!(serde_json::to_string(&k.plugin).unwrap(), "\"A.esm\"");
        assert!(serde_json::from_str::<FormKey>("\"A.esm\"").is_err());
        assert!(serde_json::from_str::<PluginKey>("\"dir\\\\\"").is_err());
    }
}
