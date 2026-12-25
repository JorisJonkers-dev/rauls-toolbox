// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The fingerprint of a setup: what a test or a benchmark is matched with.

/// FNV-1a 64-bit offset basis.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64-bit prime.
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// A playable mod setup.
///
/// The order of `mods` and `plugins` matters, and a disabled mod is represented differently
/// from an enabled one. `ttw` records whether Tale of Two Wastelands is active for the setup.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Setup {
    /// Mods in display order, paired with their enabled state.
    pub mods: Vec<(String, bool)>,
    /// Active plugins in their load order.
    pub plugins: Vec<String>,
    /// Whether Tale of Two Wastelands is active.
    pub ttw: bool,
}

/// Returns a stable fingerprint of the parts of `setup` that affect stability.
///
/// The fingerprint covers whether TTW is active, the ordered list of enabled mods, and the
/// ordered list of active plugins. It is computed with a small hand-written FNV-1a 64-bit
/// hash over a canonical string and returned as lowercase hexadecimal.
///
/// This is a fingerprint for matching setups, not a cryptographic hash.
#[must_use]
pub fn signature(setup: &Setup) -> String {
    let mut canonical = String::new();
    if setup.ttw {
        canonical.push('T');
    }
    canonical.push(';');
    let mut first = true;
    for (id, on) in &setup.mods {
        if !on {
            continue;
        }
        if !first {
            canonical.push(',');
        }
        canonical.push_str(id);
        first = false;
    }
    canonical.push('|');
    for (i, plugin) in setup.plugins.iter().enumerate() {
        if i > 0 {
            canonical.push(',');
        }
        canonical.push_str(plugin);
    }
    format!("{:016x}", fnv1a_64(canonical.as_bytes()))
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash = FNV_OFFSET;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::{Setup, signature};

    fn setup_a() -> Setup {
        Setup {
            mods: vec![
                ("mod1".to_string(), true),
                ("mod2".to_string(), true),
                ("mod3".to_string(), false),
            ],
            plugins: vec!["plugin1.esp".to_string(), "plugin2.esp".to_string()],
            ttw: false,
        }
    }

    fn setup_b() -> Setup {
        // Same enabled mod set as setup_a but different order.
        Setup {
            mods: vec![
                ("mod2".to_string(), true),
                ("mod1".to_string(), true),
                ("mod3".to_string(), false),
            ],
            plugins: vec!["plugin1.esp".to_string(), "plugin2.esp".to_string()],
            ttw: false,
        }
    }

    fn setup_disabled() -> Setup {
        // Disabling mod2 instead of enabling it.
        Setup {
            mods: vec![
                ("mod1".to_string(), true),
                ("mod2".to_string(), false),
                ("mod3".to_string(), false),
            ],
            plugins: vec!["plugin1.esp".to_string(), "plugin2.esp".to_string()],
            ttw: false,
        }
    }

    #[test]
    fn same_setup_same_signature() {
        let a = setup_a();
        let b = setup_a();
        assert_eq!(signature(&a), signature(&b));
    }

    #[test]
    fn reordering_mods_changes_signature() {
        assert_ne!(signature(&setup_a()), signature(&setup_b()));
    }

    #[test]
    fn disabling_a_mod_changes_signature() {
        assert_ne!(signature(&setup_a()), signature(&setup_disabled()));
    }
}
