// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! What `settings.toml` remembers about the Nexus account: the name, whether it is premium and when the key was last
//! validated. Never the key (docs/adr/0024).

use std::path::Path;

use serde::{Deserialize, Serialize};
use toml::Value;

use crate::config::{ConfigError, SettingsText};

/// The `[nexus]` table of `settings.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identity {
    /// The account name.
    pub user_name: String,
    /// Whether the account is premium.
    pub is_premium: bool,
    /// When the key was last validated, in seconds since the Unix epoch.
    pub validated_at: u64,
}

const TABLE: &str = "nexus";

impl Identity {
    /// The identity in `path`, or `None` when the file or the table is missing or unreadable.
    #[must_use]
    pub fn load(path: &Path) -> Option<Identity> {
        let table: toml::Table = std::fs::read_to_string(path).ok()?.parse().ok()?;
        table.get(TABLE)?.clone().try_into().ok()
    }

    /// Writes this identity into `path`, keeping every other line, and creating the folder.
    ///
    /// # Errors
    /// When the file cannot be read or changed (it is left as it is) or cannot be written.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let seconds = i64::try_from(self.validated_at).unwrap_or(i64::MAX);
        put(
            path,
            [
                Some(Value::String(self.user_name.clone())),
                Some(Value::Boolean(self.is_premium)),
                Some(Value::Integer(seconds)),
            ],
        )
    }

    /// Removes the identity from `path`, keeping every other line; a missing file is fine.
    ///
    /// # Errors
    /// When the file cannot be read or changed (it is left as it is) or cannot be written.
    pub fn forget(path: &Path) -> std::io::Result<()> {
        put(path, [None, None, None])
    }
}

/// Sets or takes out the three keys of the table, in the order of the fields of [`Identity`].
fn put(path: &Path, values: [Option<Value>; 3]) -> std::io::Result<()> {
    let failed = |error: ConfigError| std::io::Error::other(error.to_string());
    let mut text = SettingsText::read(path, "").map_err(failed)?;
    for (key, value) in ["user_name", "is_premium", "validated_at"]
        .into_iter()
        .zip(values)
    {
        text.put(Some(TABLE), key, value.as_ref()).map_err(failed)?;
    }
    text.write().map(|_| ()).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> Identity {
        Identity {
            user_name: "Courier".into(),
            is_premium: true,
            validated_at: 1_700_000_000,
        }
    }

    #[test]
    fn the_identity_is_saved_beside_the_other_settings_and_read_back() {
        let dir = std::env::temp_dir().join(format!("raul-identity-{}", std::process::id()));
        let file = dir.join("settings.toml");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&file, "# mine\ncheck_for_updates = true\n").unwrap();
        identity().save(&file).unwrap();
        assert_eq!(Identity::load(&file), Some(identity()));
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(
            text.starts_with("# mine\ncheck_for_updates = true\n"),
            "{text}"
        );
        Identity::forget(&file).unwrap();
        assert_eq!(Identity::load(&file), None);
        assert!(
            std::fs::read_to_string(&file)
                .unwrap()
                .contains("check_for_updates")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
