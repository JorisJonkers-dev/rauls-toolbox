// SPDX-License-Identifier: GPL-3.0-only

//! The store trait, and the stores that need no outside system.

use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::secret::{KeyError, Secret};

/// One place a key can be kept.
pub trait KeyStore {
    /// The stored key, or `None` when there is none.
    ///
    /// # Errors
    /// [`KeyError::Unavailable`] when the store cannot be reached or its content is not a key.
    fn get(&self) -> Result<Option<Secret>, KeyError>;
    /// Stores `secret`, replacing any earlier one.
    ///
    /// # Errors
    /// [`KeyError::Unavailable`] when the store cannot be written.
    fn set(&self, secret: &Secret) -> Result<(), KeyError>;
    /// Removes the stored key; having none is fine.
    ///
    /// # Errors
    /// [`KeyError::Unavailable`] when the store cannot be reached.
    fn clear(&self) -> Result<(), KeyError>;
}

/// A key read from the environment by the caller: the text of the variable, or `None` when it is not set. The
/// store is read-only. A blank value counts as not set.
#[derive(Debug, Clone)]
pub struct EnvStore {
    name: String,
    value: Option<String>,
}

impl EnvStore {
    /// The variable `name` held `value`. `name` is used in the error for a value that is not a key.
    #[must_use]
    pub fn new(name: &str, value: Option<&str>) -> EnvStore {
        EnvStore {
            name: name.to_owned(),
            value: value.map(str::to_owned),
        }
    }
}

impl KeyStore for EnvStore {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        match self.value.as_deref().filter(|t| !t.trim().is_empty()) {
            None => Ok(None),
            Some(text) => Secret::new(text)
                .map(Some)
                .map_err(|e| KeyError::Invalid(format!("{}: {e}", self.name))),
        }
    }

    fn set(&self, _: &Secret) -> Result<(), KeyError> {
        Err(KeyError::Unavailable(format!(
            "{} is read from the environment and cannot be saved",
            self.name
        )))
    }

    fn clear(&self) -> Result<(), KeyError> {
        Err(KeyError::Unavailable(format!(
            "{} is read from the environment and cannot be cleared",
            self.name
        )))
    }
}

/// A store whose first answer is kept: [`KeyStore::get`] reaches the inner store once, and later reads return the same
/// answer, a failure included (a keychain the person did not allow is not asked again in the same run). A successful
/// [`KeyStore::set`] or [`KeyStore::clear`] replaces the kept answer.
#[derive(Debug)]
pub struct CachedStore<S> {
    inner: S,
    kept: Mutex<Option<Result<Option<Secret>, KeyError>>>,
}

impl<S: KeyStore> CachedStore<S> {
    /// `inner`, not read yet.
    pub fn new(inner: S) -> CachedStore<S> {
        CachedStore {
            inner,
            kept: Mutex::new(None),
        }
    }

    /// `inner` with the answer already known: [`KeyStore::get`] returns it and never reads `inner`, which is how a
    /// child process uses the key its parent read.
    pub fn preloaded(inner: S, answer: Option<Secret>) -> CachedStore<S> {
        CachedStore {
            inner,
            kept: Mutex::new(Some(Ok(answer))),
        }
    }

    /// The store behind the cache.
    pub fn inner(&self) -> &S {
        &self.inner
    }

    fn kept(&self) -> MutexGuard<'_, Option<Result<Option<Secret>, KeyError>>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<S: KeyStore> KeyStore for CachedStore<S> {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        let mut kept = self.kept();
        kept.get_or_insert_with(|| self.inner.get()).clone()
    }

    fn set(&self, secret: &Secret) -> Result<(), KeyError> {
        let mut kept = self.kept();
        self.inner.set(secret)?;
        *kept = Some(Ok(Some(secret.clone())));
        Ok(())
    }

    fn clear(&self) -> Result<(), KeyError> {
        let mut kept = self.kept();
        self.inner.clear()?;
        *kept = Some(Ok(None));
        Ok(())
    }
}

/// A store in memory, for tests of every crate that takes a [`KeyStore`]. It counts its reads, and can be broken so
/// that every call fails like a keyring with no Secret Service.
#[derive(Debug, Default)]
pub struct MemoryStore {
    state: Mutex<MemoryState>,
}

#[derive(Debug, Default)]
struct MemoryState {
    value: Option<Secret>,
    broken: bool,
    reads: usize,
}

impl MemoryStore {
    /// An empty, working store.
    #[must_use]
    pub fn new() -> MemoryStore {
        MemoryStore::default()
    }

    /// A store that already holds `key` (which must be a valid key).
    ///
    /// # Panics
    /// When `key` is not a valid key.
    #[must_use]
    pub fn holding(key: &str) -> MemoryStore {
        let store = MemoryStore::new();
        store.state().value = Some(Secret::new(key).expect("a valid key"));
        store
    }

    /// A store that fails on every call.
    #[must_use]
    pub fn broken() -> MemoryStore {
        let store = MemoryStore::new();
        store.state().broken = true;
        store
    }

    /// The key held now, without counting as a read.
    #[must_use]
    pub fn peek(&self) -> Option<Secret> {
        self.state().value.clone()
    }

    /// How many times [`KeyStore::get`] was called.
    #[must_use]
    pub fn reads(&self) -> usize {
        self.state().reads
    }

    fn state(&self) -> MutexGuard<'_, MemoryState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn check(state: &MemoryState) -> Result<(), KeyError> {
        if state.broken {
            return Err(KeyError::Unavailable("no secret service".into()));
        }
        Ok(())
    }
}

impl KeyStore for MemoryStore {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        let mut state = self.state();
        state.reads += 1;
        Self::check(&state)?;
        Ok(state.value.clone())
    }

    fn set(&self, secret: &Secret) -> Result<(), KeyError> {
        let mut state = self.state();
        Self::check(&state)?;
        state.value = Some(secret.clone());
        Ok(())
    }

    fn clear(&self) -> Result<(), KeyError> {
        let mut state = self.state();
        Self::check(&state)?;
        state.value = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(text: &str) -> Secret {
        Secret::new(text).unwrap()
    }

    #[test]
    fn the_memory_store_holds_replaces_and_clears_a_key_and_counts_reads() {
        let store = MemoryStore::new();
        assert_eq!(store.get().unwrap(), None);
        store.set(&secret("k1")).unwrap();
        store.set(&secret("k2")).unwrap();
        assert_eq!(store.get().unwrap(), Some(secret("k2")));
        assert_eq!(store.peek(), Some(secret("k2")));
        store.clear().unwrap();
        store.clear().unwrap();
        assert_eq!(store.get().unwrap(), None);
        assert_eq!(store.reads(), 3);
        assert_eq!(MemoryStore::holding("h").peek(), Some(secret("h")));
    }

    #[test]
    fn a_broken_memory_store_fails_every_call_and_keeps_its_content() {
        let store = MemoryStore::broken();
        let why = KeyError::Unavailable("no secret service".into());
        assert_eq!(store.get().unwrap_err(), why);
        assert_eq!(store.set(&secret("k")).unwrap_err(), why);
        assert_eq!(store.clear().unwrap_err(), why);
        assert_eq!(store.peek(), None);
        assert_eq!(store.reads(), 1);
    }

    #[test]
    fn the_environment_store_gives_a_valid_value_and_nothing_for_a_blank_or_missing_one() {
        assert_eq!(
            EnvStore::new("K", Some(" abc ")).get().unwrap(),
            Some(secret("abc"))
        );
        assert_eq!(EnvStore::new("K", Some("  ")).get().unwrap(), None);
        assert_eq!(EnvStore::new("K", None).get().unwrap(), None);
    }

    #[test]
    fn a_value_that_is_not_a_key_is_an_invalid_error_that_names_the_variable() {
        let err = EnvStore::new("NEXUS_API_KEY", Some("has space"))
            .get()
            .unwrap_err();
        assert!(matches!(err, KeyError::Invalid(_)));
        assert!(err.to_string().starts_with("NEXUS_API_KEY: "), "{err}");
        assert!(!err.to_string().contains("has space"));
    }

    #[test]
    fn the_environment_store_cannot_be_written_or_cleared() {
        let store = EnvStore::new("K", Some("abc"));
        assert!(
            store
                .set(&secret("x"))
                .unwrap_err()
                .to_string()
                .contains("cannot be saved")
        );
        assert!(
            store
                .clear()
                .unwrap_err()
                .to_string()
                .contains("cannot be cleared")
        );
    }

    #[test]
    fn the_cached_store_reads_its_store_once() {
        let cached = CachedStore::new(MemoryStore::holding("k1"));
        for _ in 0..5 {
            assert_eq!(cached.get().unwrap(), Some(secret("k1")));
        }
        assert_eq!(cached.inner().reads(), 1);
    }

    #[test]
    fn a_save_and_a_removal_update_the_kept_answer_without_reading_again() {
        let cached = CachedStore::new(MemoryStore::new());
        assert_eq!(cached.get().unwrap(), None);
        cached.set(&secret("k2")).unwrap();
        assert_eq!(cached.get().unwrap(), Some(secret("k2")));
        assert_eq!(cached.inner().peek(), Some(secret("k2")));
        cached.clear().unwrap();
        assert_eq!(cached.get().unwrap(), None);
        assert_eq!(cached.inner().reads(), 1);
    }

    #[test]
    fn a_failed_read_is_kept_and_a_failed_save_or_removal_keeps_the_answer() {
        let cached = CachedStore::new(MemoryStore::broken());
        assert!(cached.get().is_err());
        assert!(cached.get().is_err());
        assert_eq!(cached.inner().reads(), 1);
        assert!(cached.set(&secret("k3")).is_err());
        assert!(cached.clear().is_err());
        assert!(cached.get().is_err());
        assert_eq!(cached.inner().reads(), 1);
    }

    #[test]
    fn a_preloaded_store_never_reads_the_store_behind_it() {
        let with_key = CachedStore::preloaded(MemoryStore::broken(), Some(secret("handed")));
        for _ in 0..3 {
            assert_eq!(with_key.get().unwrap(), Some(secret("handed")));
        }
        let without = CachedStore::preloaded(MemoryStore::broken(), None);
        assert_eq!(without.get().unwrap(), None);
        assert_eq!(with_key.inner().reads(), 0);
    }

    #[test]
    fn a_poisoned_lock_does_not_stop_the_store() {
        let cached = std::sync::Arc::new(CachedStore::new(MemoryStore::holding("k")));
        let other = cached.clone();
        let _ = std::thread::spawn(move || {
            let _held = other.kept();
            panic!("poison the lock");
        })
        .join();
        assert_eq!(cached.get().unwrap(), Some(secret("k")));
        let memory = std::sync::Arc::new(MemoryStore::holding("k"));
        let other = memory.clone();
        let _ = std::thread::spawn(move || {
            let _held = other.state();
            panic!("poison the lock");
        })
        .join();
        assert_eq!(memory.get().unwrap(), Some(secret("k")));
    }
}
