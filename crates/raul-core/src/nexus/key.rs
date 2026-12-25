// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Where the Nexus API key lives, in the order it is looked up: the `NEXUS_API_KEY` environment variable, the OS
//! keyring (Credential Manager on Windows, Keychain on macOS; none on Linux in this build), then a file in the
//! configuration folder that only the person can read. `settings.toml` never holds it.

use std::path::{Path, PathBuf};

use nvbase_files::OsFs;
pub use nvbase_keys::{CachedStore, KeyError, KeyStore, Secret};
use nvbase_keys::{Chain, EnvStore, OnError};

/// The environment variable that overrides everything else; for CI and machines without a keyring.
pub const ENV_VAR: &str = "NEXUS_API_KEY";

/// The service name the keyring entry is stored under.
pub const KEYRING_SERVICE: &str = "dev.jorisjonkers.raul";

/// The keyring entry's user name.
pub const KEYRING_USER: &str = "nexus-api-key";

/// The fallback file's name in the configuration folder.
pub const FILE_NAME: &str = "nexus-api-key";
/// When this environment variable is set (to anything but empty), the OS keyring is never opened: every keyring call
/// answers that the keyring is unavailable. Test runs set it, so no test asks the OS for keychain access.
pub const NO_KEYRING_VAR: &str = "RAUL_NO_KEYRING";
/// Opens the OS keyring in a debug build, which otherwise leaves it closed.
pub const USE_KEYRING_VAR: &str = "RAUL_USE_KEYRING";

/// The first argument of a `raul` that a parent started and handed the key to: the key follows on standard input as one
/// line (an empty line says the parent has none). The flag holds no secret. A command run by hand has no such flag and
/// reads the keyring itself.
pub const KEY_ON_STDIN_FLAG: &str = "--key-on-stdin";

/// Where a key was found, or stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySource {
    /// The `NEXUS_API_KEY` environment variable.
    Env,
    /// The OS keyring.
    Keyring,
    /// The fallback file.
    File,
}

impl KeySource {
    /// A phrase for the person.
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            KeySource::Env => "the NEXUS_API_KEY environment variable",
            KeySource::Keyring => "the operating system's keyring",
            KeySource::File => "the key file in the configuration folder",
        }
    }
}

/// Whether the OS keyring stays closed: [`NO_KEYRING_VAR`] closes it, and a debug build (tests and
/// development runs) keeps it closed unless [`USE_KEYRING_VAR`] opens it.
fn keyring_switched_off() -> bool {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    set(NO_KEYRING_VAR) || (cfg!(debug_assertions) && !set(USE_KEYRING_VAR))
}

/// The OS keyring.
///
/// The keyring is read at most once per process: the answer is kept in memory (see [`CachedStore`]) and every later
/// read returns it. On macOS each read of the Keychain item can ask the person to allow it, and the window reads the
/// key's status on every page that shows it, so without the cache the person was asked again and again. A save or a
/// removal goes to the keyring and updates the kept answer.
#[derive(Debug, Default, Clone, Copy)]
pub struct KeyringStore;

/// What the parent process handed over, set once before the keyring is first used (see [`hand_over`]).
static HANDED: std::sync::OnceLock<Option<Secret>> = std::sync::OnceLock::new();

/// Hands this process the key its parent already holds (`None`: the parent has none), so the keyring is never opened
/// here: [`KeyringStore`] answers with it. Returns `false` when the keyring was already used or a key was already
/// handed over, and then nothing changes.
pub fn hand_over(answer: Option<Secret>) -> bool {
    if KeyringStore::used() {
        return false;
    }
    HANDED.set(answer).is_ok()
}

/// What a parent writes to a child's standard input to hand it the key: the key and a newline, or just a newline.
#[must_use]
pub fn handoff_bytes(answer: Option<&Secret>) -> Vec<u8> {
    let mut bytes = answer.map_or_else(Vec::new, |s| s.expose().as_bytes().to_vec());
    bytes.push(b'\n');
    bytes
}

/// Reads what [`handoff_bytes`] wrote: one line, the key or nothing.
///
/// # Errors
/// [`KeyError::Unavailable`] when standard input cannot be read, [`KeyError::Invalid`] when the line is not a key.
pub fn read_handoff(input: &mut dyn std::io::BufRead) -> Result<Option<Secret>, KeyError> {
    let mut line = String::new();
    input
        .read_line(&mut line)
        .map_err(|e| KeyError::Unavailable(format!("the handed-over key cannot be read: {e}")))?;
    if line.trim().is_empty() {
        return Ok(None);
    }
    Secret::new(&line).map(Some)
}

/// The most of standard input that is read for a key, in bytes. No key is that long.
const MOST_TYPED: u64 = 64 * 1024;

/// Reads the key that a person types or pipes in: the first line of standard input. At a terminal it asks for it on
/// standard error.
///
/// # Errors
/// [`KeyError::Unavailable`] when standard input cannot be read, [`KeyError::Invalid`] when its first line is not a key.
/// Neither repeats what was read.
pub fn typed() -> Result<Secret, KeyError> {
    use std::io::{IsTerminal, Write};
    let input = std::io::stdin();
    if input.is_terminal() {
        let mut asked = std::io::stderr();
        let _ = write!(
            asked,
            "Paste your Nexus API key and press Enter (it is shown as you type): "
        );
        let _ = asked.flush();
    }
    first_line(&mut input.lock())
}

fn first_line(input: &mut dyn std::io::BufRead) -> Result<Secret, KeyError> {
    use std::io::{BufRead, Read};
    let mut line = String::new();
    input
        .take(MOST_TYPED)
        .read_line(&mut line)
        .map_err(|error| {
            KeyError::Unavailable(format!("standard input cannot be read: {error}"))
        })?;
    Secret::new(&line)
}

impl KeyringStore {
    fn slot() -> &'static std::sync::OnceLock<CachedStore<OsKeyring>> {
        static CACHE: std::sync::OnceLock<CachedStore<OsKeyring>> = std::sync::OnceLock::new();
        &CACHE
    }

    fn used() -> bool {
        Self::slot().get().is_some()
    }

    fn cached() -> &'static CachedStore<OsKeyring> {
        Self::slot().get_or_init(|| match HANDED.get() {
            Some(answer) => CachedStore::preloaded(OsKeyring, answer.clone()),
            None => CachedStore::new(OsKeyring),
        })
    }
}

impl KeyStore for KeyringStore {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        Self::cached().get()
    }

    fn set(&self, secret: &Secret) -> Result<(), KeyError> {
        Self::cached().set(secret)
    }

    fn clear(&self) -> Result<(), KeyError> {
        Self::cached().clear()
    }
}

/// The OS keyring store, set up once: the Keychain on macOS and the Credential Manager on Windows. The Secret Service
/// store of Linux is not linked in this build (three of its packages are unmaintained, RUSTSEC-2026-0370 to 0372), so
/// there the setup fails and the key lives in the environment variable or the key file.
static STORE: std::sync::LazyLock<Result<(), String>> = std::sync::LazyLock::new(set_up_store);

#[cfg(target_os = "macos")]
fn set_up_store() -> Result<(), String> {
    let store = apple_native_keyring_store::keychain::Store::new()
        .map_err(|e| format!("the keyring cannot be used: {e}"))?;
    keyring_core::set_default_store(store);
    Ok(())
}

#[cfg(target_os = "windows")]
fn set_up_store() -> Result<(), String> {
    let store = windows_native_keyring_store::Store::new()
        .map_err(|e| format!("the keyring cannot be used: {e}"))?;
    keyring_core::set_default_store(store);
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn set_up_store() -> Result<(), String> {
    Err(
        "the keyring cannot be used: there is no secret store in this build on this system"
            .to_owned(),
    )
}

/// The OS keyring itself, read on every call; [`KeyringStore`] reads it through a [`CachedStore`].
#[derive(Debug, Default, Clone, Copy)]
struct OsKeyring;

impl OsKeyring {
    fn entry() -> Result<keyring_core::Entry, KeyError> {
        if keyring_switched_off() {
            return Err(KeyError::Unavailable(format!(
                "the keyring is closed by {NO_KEYRING_VAR}, or in a debug build without {USE_KEYRING_VAR}=1"
            )));
        }
        if let Err(why) = &*STORE {
            return Err(KeyError::Unavailable(why.clone()));
        }
        keyring_core::Entry::new(KEYRING_SERVICE, KEYRING_USER)
            .map_err(|e| KeyError::Unavailable(format!("the keyring cannot be used: {e}")))
    }
}

impl KeyStore for OsKeyring {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        match Self::entry()?.get_password() {
            Ok(text) => Secret::new(&text).map(Some),
            Err(keyring_core::Error::NoEntry) => Ok(None),
            Err(e) => Err(KeyError::Unavailable(format!(
                "the keyring cannot be read: {e}"
            ))),
        }
    }

    fn set(&self, secret: &Secret) -> Result<(), KeyError> {
        Self::entry()?
            .set_password(secret.expose())
            .map_err(|e| KeyError::Unavailable(format!("the keyring cannot be written: {e}")))
    }

    fn clear(&self) -> Result<(), KeyError> {
        match Self::entry()?.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
            Err(e) => Err(KeyError::Unavailable(format!(
                "the keyring cannot be cleared: {e}"
            ))),
        }
    }
}

/// The fallback file: readable and writable by the person only (mode 0600 on Unix; on Windows it lives in the
/// person's own `%APPDATA%` folder, which other accounts cannot read).
#[derive(Debug, Clone)]
pub struct FileStore(nvbase_keys::FileStore<OsFs>);

impl FileStore {
    /// The key file at `path`.
    #[must_use]
    pub fn at(path: impl Into<PathBuf>) -> FileStore {
        FileStore(nvbase_keys::FileStore::at(OsFs, path))
    }

    /// The key file in the configuration folder `folder`.
    #[must_use]
    pub fn in_folder(folder: &Path) -> FileStore {
        FileStore::at(folder.join(FILE_NAME))
    }

    /// Where the file is.
    #[must_use]
    pub fn path(&self) -> &Path {
        self.0.path()
    }
}

impl KeyStore for FileStore {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        self.0.get()
    }

    fn set(&self, secret: &Secret) -> Result<(), KeyError> {
        self.0.set(secret)
    }

    fn clear(&self) -> Result<(), KeyError> {
        self.0.clear()
    }
}

/// The key to use: the environment variable `env` when it is set and not blank, else the keyring, else the file.
/// A keyring that cannot be reached is skipped (that is what the file is for); an unreadable file is an error.
///
/// # Errors
/// [`KeyError::Invalid`] when the environment variable holds something that is not a key, and
/// [`KeyError::Unavailable`] when the file cannot be read.
pub fn resolve(
    env: Option<&str>,
    keyring: &dyn KeyStore,
    file: &dyn KeyStore,
) -> Result<Option<(Secret, KeySource)>, KeyError> {
    let env = EnvStore::new(ENV_VAR, env);
    Chain::new()
        .then(KeySource::Env, &env, OnError::Fail)
        .then(KeySource::Keyring, keyring, OnError::Skip)
        .then(KeySource::File, file, OnError::Fail)
        .get()
}

/// The places of the key on this machine: the environment variable, the keyring when this run may open one, and the key
/// file. A key that is saved goes to one of them only, so that no older key is found by accident.
pub struct Places {
    variable: fn() -> Option<String>,
    keyring: Option<Box<dyn KeyStore + Send + Sync>>,
    file: Option<FileStore>,
}

/// Whether this build knows a keyring of the system it runs on.
const HAS_KEYRING: bool = cfg!(any(target_os = "macos", target_os = "windows"));

impl std::fmt::Debug for Places {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Places")
            .field("keyring", &self.keyring.is_some())
            .field("file", &self.file.as_ref().map(FileStore::path))
            .finish_non_exhaustive()
    }
}

impl Places {
    /// The places of this machine, with the key file in the configuration folder `folder`. Nothing is read yet.
    #[must_use]
    pub fn of_machine(folder: Option<&Path>) -> Places {
        Places {
            variable: || std::env::var(ENV_VAR).ok(),
            keyring: (HAS_KEYRING && !keyring_switched_off())
                .then(|| Box::new(KeyringStore) as Box<dyn KeyStore + Send + Sync>),
            file: folder.map(FileStore::in_folder),
        }
    }

    /// The key to use and where it is, in the order of [`resolve`].
    ///
    /// # Errors
    /// As [`resolve`].
    pub fn find(&self) -> Result<Option<(Secret, KeySource)>, KeyError> {
        let env = EnvStore::new(ENV_VAR, (self.variable)().as_deref());
        let mut chain = Chain::new().then(KeySource::Env, &env, OnError::Fail);
        if let Some(keyring) = &self.keyring {
            chain = chain.then(KeySource::Keyring, keyring.as_ref(), OnError::Skip);
        }
        if let Some(file) = &self.file {
            chain = chain.then(KeySource::File, file, OnError::Fail);
        }
        chain.get()
    }

    /// Saves `secret` in the keyring, or in the key file when this run opens no keyring, and says where it is now. A key
    /// in the file goes when the keyring has taken the new one; a keyring that this run does not open is left alone. One
    /// that does not take the key is an error and never a reason to write the key into the file: that is for the person
    /// to decide.
    ///
    /// # Errors
    /// [`KeyError::Unavailable`] when it cannot be saved. The text says what to do instead.
    pub fn set(&self, secret: &Secret) -> Result<KeySource, KeyError> {
        if let Some(keyring) = &self.keyring {
            keyring.set(secret).map_err(|error| {
                KeyError::Unavailable(format!(
                    "{error}. Set {ENV_VAR} in the environment instead, or set {NO_KEYRING_VAR}=1 for every raul command \
                     to keep the key in a file that only you can read"
                ))
            })?;
            if let Some(file) = &self.file {
                file.clear().map_err(|error| {
                    KeyError::Unavailable(format!(
                        "the key is saved in {}, but the older one in the file is still there: {error}",
                        KeySource::Keyring.describe()
                    ))
                })?;
            }
            return Ok(KeySource::Keyring);
        }
        let file = self.file.as_ref().ok_or_else(|| {
            KeyError::Unavailable(format!(
                "this machine has no configuration folder to keep the key in; set {ENV_VAR} in the environment instead"
            ))
        })?;
        file.set(secret)?;
        Ok(KeySource::File)
    }

    /// Removes the saved key from every place that raul writes to, and says whether there was one. The environment
    /// variable is not raul's to change.
    ///
    /// # Errors
    /// [`KeyError::Unavailable`] when a place cannot be cleared. The others are cleared all the same.
    pub fn clear(&self) -> Result<bool, KeyError> {
        let (mut found, mut failed) = (false, None);
        let keyring = self.keyring.as_deref().map(|store| store as &dyn KeyStore);
        let file = self.file.as_ref().map(|store| store as &dyn KeyStore);
        for store in [keyring, file].into_iter().flatten() {
            // What is there and is no key goes as well.
            let holds = !matches!(store.get(), Ok(None));
            match store.clear() {
                Ok(()) => found |= holds,
                Err(error) => failed = failed.or(Some(error)),
            }
        }
        failed.map_or(Ok(found), Err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_keys::MemoryStore;
    use nvdata_testkit::TempDir;

    fn secret(text: &str) -> Secret {
        Secret::new(text).unwrap()
    }

    #[test]
    fn the_switch_keeps_the_keyring_closed() {
        // Tests run as a debug build, so this never asks the OS for keychain access.
        assert!(keyring_switched_off());
        let err = KeyringStore.get().unwrap_err();
        assert!(
            matches!(err, KeyError::Unavailable(ref why) if why.contains(NO_KEYRING_VAR)),
            "{err:?}"
        );
        assert!(KeyringStore.clear().is_err());
    }

    /// A store that must never be reached.
    struct Panicking;

    impl KeyStore for Panicking {
        fn get(&self) -> Result<Option<Secret>, KeyError> {
            panic!("the keyring was read");
        }
        fn set(&self, _: &Secret) -> Result<(), KeyError> {
            Ok(())
        }
        fn clear(&self) -> Result<(), KeyError> {
            Ok(())
        }
    }

    #[test]
    fn a_child_given_the_key_on_stdin_never_reads_the_keyring() {
        let bytes = handoff_bytes(Some(&secret("handed-key")));
        assert!(!String::from_utf8_lossy(&bytes).contains(' '));
        let handed = read_handoff(&mut bytes.as_slice()).unwrap();
        assert_eq!(handed, Some(secret("handed-key")));
        let store = CachedStore::preloaded(Panicking, handed);
        let file = MemoryStore::new();
        for _ in 0..3 {
            let (s, source) = resolve(None, &store, &file).unwrap().unwrap();
            assert_eq!((s.expose(), source), ("handed-key", KeySource::Keyring));
        }
    }

    #[test]
    fn a_parent_without_a_key_hands_over_nothing_and_the_child_does_not_ask_the_keyring() {
        let bytes = handoff_bytes(None);
        assert_eq!(bytes, b"\n");
        let handed = read_handoff(&mut bytes.as_slice()).unwrap();
        assert_eq!(handed, None);
        let store = CachedStore::preloaded(Panicking, handed);
        assert_eq!(store.get().unwrap(), None);
        assert_eq!(read_handoff(&mut &b""[..]).unwrap(), None);
    }

    #[test]
    fn a_handed_line_that_is_not_a_key_is_refused_without_echoing_it() {
        let err = read_handoff(&mut &b"has space\n"[..]).unwrap_err();
        assert!(matches!(err, KeyError::Invalid(_)));
        assert!(!err.to_string().contains("has space"));
    }

    #[test]
    fn a_handed_key_stays_redacted() {
        let key = secret("handed-key");
        let out = crate::nexus::redact::redact("curl: bad header handed-key", Some(&key));
        assert!(!out.contains("handed-key"), "{out}");
        assert!(!format!("{key:?}").contains("handed-key"));
    }

    #[test]
    fn a_key_handed_over_after_the_keyring_was_used_is_ignored() {
        // The test build keeps the keyring closed, but the first use still fills the process-wide slot.
        let _ = KeyringStore.get();
        assert!(!hand_over(Some(secret("late"))));
    }

    #[test]
    fn the_lookup_order_is_the_environment_then_the_keyring_then_the_file() {
        let keyring = MemoryStore::holding("fromkeyring");
        let file = MemoryStore::holding("fromfile");
        let (s, source) = resolve(Some("fromenv"), &keyring, &file).unwrap().unwrap();
        assert_eq!((s.expose(), source), ("fromenv", KeySource::Env));
        let (s, source) = resolve(None, &keyring, &file).unwrap().unwrap();
        assert_eq!((s.expose(), source), ("fromkeyring", KeySource::Keyring));
        keyring.clear().unwrap();
        let (s, source) = resolve(Some("  "), &keyring, &file).unwrap().unwrap();
        assert_eq!((s.expose(), source), ("fromfile", KeySource::File));
    }

    #[test]
    fn a_keyring_that_cannot_be_reached_falls_back_to_the_file_and_a_bad_variable_is_an_error() {
        let keyring = MemoryStore::broken();
        let file = MemoryStore::new();
        assert_eq!(resolve(None, &keyring, &file).unwrap(), None);
        file.set(&secret("fromfile")).unwrap();
        assert_eq!(
            resolve(None, &keyring, &file).unwrap().unwrap().1,
            KeySource::File
        );
        let err = resolve(Some("has space"), &keyring, &file).unwrap_err();
        assert!(err.to_string().starts_with("NEXUS_API_KEY: "), "{err}");
    }

    #[test]
    fn the_key_file_lives_in_the_configuration_folder_and_works_on_the_disk() {
        let dir = std::env::temp_dir().join(format!("raul-keyfile-{}", std::process::id()));
        let store = FileStore::in_folder(&dir);
        assert_eq!(store.path(), dir.join(FILE_NAME));
        assert_eq!(store.get().unwrap(), None);
        store.set(&secret("first")).unwrap();
        assert_eq!(store.get().unwrap().unwrap().expose(), "first");
        store.clear().unwrap();
        assert_eq!(store.get().unwrap(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Made-up places: `keyring` when there is one, and a key file in `folder`.
    fn places(
        variable: fn() -> Option<String>,
        keyring: Option<MemoryStore>,
        folder: &Path,
    ) -> Places {
        Places {
            variable,
            keyring: keyring.map(|store| Box::new(store) as Box<dyn KeyStore + Send + Sync>),
            file: Some(FileStore::in_folder(folder)),
        }
    }

    #[test]
    fn a_typed_key_is_the_first_line_and_is_not_repeated_when_it_is_none() {
        let read = |mut text: &[u8]| first_line(&mut text);
        assert_eq!(read(b"  typed-key \r\nmore").unwrap().expose(), "typed-key");
        for wrong in [
            &b""[..],
            b"\n",
            b"two words\n",
            b"\xff\xfe\n",
            &vec![b'x'; 100_000],
        ] {
            let why = read(wrong).unwrap_err().to_string();
            assert!(!why.contains("two words") && !why.contains("xxx"), "{why}");
        }
    }

    #[test]
    fn a_saved_key_is_in_one_place_and_a_removal_says_whether_there_was_one() {
        let dir = TempDir::new("key-places");
        let file = FileStore::in_folder(dir.path());
        file.set(&secret("old")).unwrap();
        let both = places(|| None, Some(MemoryStore::new()), dir.path());
        assert_eq!(both.set(&secret("new")).unwrap(), KeySource::Keyring);
        assert_eq!(file.get().unwrap(), None, "the older key is gone");
        let (found, source) = both.find().unwrap().unwrap();
        assert_eq!((found.expose(), source), ("new", KeySource::Keyring));
        assert!(both.clear().unwrap());
        assert!(!both.clear().unwrap(), "nothing is left");
        assert_eq!(both.find().unwrap(), None);
        let only_file = places(|| None, None, dir.path());
        assert_eq!(only_file.set(&secret("new")).unwrap(), KeySource::File);
        assert_eq!(only_file.find().unwrap().unwrap().1, KeySource::File);
    }

    #[test]
    fn a_keyring_that_does_not_take_the_key_never_makes_a_file_of_it() {
        let dir = TempDir::new("key-refused");
        let broken = places(|| None, Some(MemoryStore::broken()), dir.path());
        let why = broken.set(&secret("precious")).unwrap_err().to_string();
        assert!(
            why.contains(ENV_VAR) && why.contains(NO_KEYRING_VAR),
            "{why}"
        );
        assert!(!why.contains("precious"), "{why}");
        assert_eq!(FileStore::in_folder(dir.path()).get().unwrap(), None);
        FileStore::in_folder(dir.path()).set(&secret("k")).unwrap();
        assert!(broken.clear().is_err(), "the keyring was not cleared");
        assert_eq!(FileStore::in_folder(dir.path()).get().unwrap(), None);
    }

    #[test]
    fn the_variable_is_found_first_and_without_a_configuration_folder_nothing_can_be_saved() {
        let dir = TempDir::new("key-variable");
        let set = places(|| Some("fromenv".to_owned()), None, dir.path());
        set.set(&secret("saved")).unwrap();
        assert_eq!(set.find().unwrap().unwrap().1, KeySource::Env);
        assert!(set.clear().unwrap());
        assert_eq!(set.find().unwrap().unwrap().1, KeySource::Env);
        let nowhere = Places {
            file: None,
            ..places(|| None, None, dir.path())
        };
        assert_eq!(nowhere.find().unwrap(), None);
        let why = nowhere.set(&secret("saved")).unwrap_err().to_string();
        assert!(why.contains("no configuration folder"), "{why}");
        assert!(!nowhere.clear().unwrap());
    }

    #[test]
    fn the_places_never_print_a_key() {
        let dir = TempDir::new("key-debug");
        let places = places(
            || Some("fromenv".to_owned()),
            Some(MemoryStore::holding("fromkeyring")),
            dir.path(),
        );
        let shown = format!("{places:?}");
        assert!(
            !shown.contains("fromenv") && !shown.contains("fromkeyring"),
            "{shown}"
        );
    }

    /// Without a secret store in the build, the keyring is an unavailable store that says why, which the lookup already
    /// answers by trying the key file.
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    #[test]
    fn without_a_secret_store_the_keyring_is_unavailable_and_says_why() {
        let why = set_up_store().unwrap_err();
        assert!(why.contains("no secret store in this build"), "{why}");
        assert!(STORE.is_err());
    }
}
