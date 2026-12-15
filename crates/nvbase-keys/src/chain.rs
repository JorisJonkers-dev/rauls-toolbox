// SPDX-License-Identifier: GPL-3.0-only

//! Stores tried in order.

use crate::secret::{KeyError, Secret};
use crate::store::KeyStore;

/// What an error in one store of a [`Chain`] means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnError {
    /// The store is passed over, as if it held nothing (a keyring that cannot be reached: that is what the next
    /// store is for).
    Skip,
    /// The error ends the lookup (an unreadable key file, a variable that is not a key).
    Fail,
}

struct Link<'a, L> {
    label: L,
    store: &'a dyn KeyStore,
    on_error: OnError,
}

/// Stores tried in order; the first that holds a key wins and comes back with its label.
pub struct Chain<'a, L> {
    links: Vec<Link<'a, L>>,
}

impl<L> Default for Chain<'_, L> {
    fn default() -> Self {
        Self { links: Vec::new() }
    }
}

impl<'a, L: Copy> Chain<'a, L> {
    /// A chain with no store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `store` after the ones already there, known as `label`.
    #[must_use]
    pub fn then(mut self, label: L, store: &'a dyn KeyStore, on_error: OnError) -> Self {
        self.links.push(Link {
            label,
            store,
            on_error,
        });
        self
    }

    /// The first key found, with the label of the store that held it; `None` when no store holds one.
    ///
    /// # Errors
    /// The error of a store added with [`OnError::Fail`].
    pub fn get(&self) -> Result<Option<(Secret, L)>, KeyError> {
        for link in &self.links {
            match link.store.get() {
                Ok(Some(secret)) => return Ok(Some((secret, link.label))),
                Err(e) if link.on_error == OnError::Fail => return Err(e),
                Ok(None) | Err(_) => {}
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{EnvStore, MemoryStore};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Where {
        Env,
        Keyring,
        File,
    }

    fn secret(text: &str) -> Secret {
        Secret::new(text).unwrap()
    }

    #[test]
    fn the_first_store_with_a_key_wins_and_names_itself() {
        let env = EnvStore::new("K", Some("fromenv"));
        let keyring = MemoryStore::holding("fromkeyring");
        let file = MemoryStore::holding("fromfile");
        let chain = Chain::new()
            .then(Where::Env, &env, OnError::Fail)
            .then(Where::Keyring, &keyring, OnError::Skip)
            .then(Where::File, &file, OnError::Fail);
        assert_eq!(chain.get().unwrap(), Some((secret("fromenv"), Where::Env)));
        let blank = EnvStore::new("K", Some("  "));
        let chain = Chain::new()
            .then(Where::Env, &blank, OnError::Fail)
            .then(Where::Keyring, &keyring, OnError::Skip)
            .then(Where::File, &file, OnError::Fail);
        assert_eq!(
            chain.get().unwrap(),
            Some((secret("fromkeyring"), Where::Keyring))
        );
        keyring.clear().unwrap();
        assert_eq!(
            chain.get().unwrap(),
            Some((secret("fromfile"), Where::File))
        );
        file.clear().unwrap();
        assert_eq!(chain.get().unwrap(), None);
    }

    #[test]
    fn an_empty_chain_finds_nothing() {
        let chain: Chain<'_, Where> = Chain::default();
        assert_eq!(chain.get().unwrap(), None);
    }

    #[test]
    fn a_skipped_store_that_fails_falls_through_and_a_failing_one_stops_the_lookup() {
        let keyring = MemoryStore::broken();
        let file = MemoryStore::holding("fromfile");
        let skipping = Chain::new()
            .then(Where::Keyring, &keyring, OnError::Skip)
            .then(Where::File, &file, OnError::Fail);
        assert_eq!(
            skipping.get().unwrap(),
            Some((secret("fromfile"), Where::File))
        );
        let failing = Chain::new()
            .then(Where::Keyring, &keyring, OnError::Fail)
            .then(Where::File, &file, OnError::Fail);
        assert_eq!(
            failing.get().unwrap_err(),
            KeyError::Unavailable("no secret service".into())
        );
    }

    #[test]
    fn a_value_that_is_not_a_key_is_an_error_and_not_replaced_by_the_next_store() {
        let env = EnvStore::new("K", Some("has space"));
        let file = MemoryStore::holding("fromfile");
        let chain = Chain::new().then(Where::Env, &env, OnError::Fail).then(
            Where::File,
            &file,
            OnError::Fail,
        );
        assert!(matches!(chain.get(), Err(KeyError::Invalid(_))));
        assert_eq!(file.reads(), 0);
    }

    #[test]
    fn a_custom_store_can_stand_anywhere_in_the_chain() {
        struct Fixed;
        impl KeyStore for Fixed {
            fn get(&self) -> Result<Option<Secret>, KeyError> {
                Ok(Some(Secret::new("custom").unwrap()))
            }
            fn set(&self, _: &Secret) -> Result<(), KeyError> {
                Ok(())
            }
            fn clear(&self) -> Result<(), KeyError> {
                Ok(())
            }
        }
        let empty = MemoryStore::new();
        let chain = Chain::new().then("memory", &empty, OnError::Skip).then(
            "custom",
            &Fixed,
            OnError::Skip,
        );
        assert_eq!(chain.get().unwrap(), Some((secret("custom"), "custom")));
        assert!(Fixed.set(&secret("x")).is_ok() && Fixed.clear().is_ok());
    }
}
