// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! What a run of `raul` reads from its surroundings besides its command line, as a value passed down from the entry
//! point.
//!
//! The command line reads its configuration folder from `RAUL_CONFIG_DIR` or the platform's own, and writes a run log.
//! Code that runs several commands in one process (the window, a test) cannot change the environment of the process
//! for one of them (`unsafe_code` is forbidden, and a variable is shared by every thread), so it gives each run a
//! [`Context`]. The default context is the person's own folders, so the command line behaves as it always has.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::space::{Space, SpaceError, Volume, free_space, volumes};

/// What a test's disks report instead of the machine's: the free space of folders, and the volumes a window offers.
/// Shared by every run that holds it: a test changes it while a window runs, and the window's next read sees it.
#[derive(Clone, Default)]
pub struct SpaceSeam(Arc<Mutex<SeamState>>);

#[derive(Default)]
struct SeamState {
    folders: BTreeMap<PathBuf, u64>,
    volumes: Vec<Volume>,
}

impl SpaceSeam {
    /// A seam that reports nothing: every folder has its disk's space until one is set, and there are no volumes.
    #[must_use]
    pub fn new() -> SpaceSeam {
        SpaceSeam::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, SeamState> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Says `folder` has `bytes` free.
    pub fn set(&self, folder: impl Into<PathBuf>, bytes: u64) {
        self.lock().folders.insert(folder.into(), bytes);
    }

    /// Adds a volume called `name`, mounted at `mount`, with `bytes` free.
    pub fn add_volume(&self, name: impl Into<String>, mount: impl Into<PathBuf>, bytes: u64) {
        self.lock().volumes.push(Volume {
            name: name.into(),
            mount: mount.into(),
            free_bytes: bytes,
        });
    }

    /// The free bytes this seam gives `folder`, if one of its folders holds it.
    #[must_use]
    pub fn get(&self, folder: &Path) -> Option<u64> {
        let state = self.lock();
        state
            .folders
            .iter()
            .filter(|(root, _)| folder.starts_with(root))
            .max_by_key(|(root, _)| root.components().count())
            .map(|(_, bytes)| *bytes)
    }
}

impl std::fmt::Debug for SpaceSeam {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SpaceSeam")
    }
}

impl PartialEq for SpaceSeam {
    fn eq(&self, other: &SpaceSeam) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for SpaceSeam {}

/// The folders and switches one run of `raul` uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Context {
    config_folder: Option<PathBuf>,
    search_home: Option<PathBuf>,
    space: Option<SpaceSeam>,
    run_log: bool,
}

impl Default for Context {
    fn default() -> Self {
        Self {
            config_folder: None,
            search_home: None,
            space: None,
            run_log: true,
        }
    }
}

impl Context {
    /// The person's own folders and a run log for every nvmod command: what the command line uses.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Looks for game copies (`raul detect`) under `home` instead of the person's own folder, as the game lookup of a
    /// test window does.
    #[must_use]
    pub fn with_search_home(mut self, home: impl Into<PathBuf>) -> Self {
        self.search_home = Some(home.into());
        self
    }

    /// Reports the free space of the folders `seam` holds, instead of the disk's (a test's storage).
    #[must_use]
    pub fn with_space(mut self, seam: SpaceSeam) -> Self {
        self.space = Some(seam);
        self
    }

    /// The volumes a window offers: the seam's when there is one (none unless a test adds them), else the machine's.
    #[must_use]
    pub fn volumes(&self) -> Vec<Volume> {
        match &self.space {
            Some(seam) => seam.lock().volumes.clone(),
            None => volumes(),
        }
    }

    /// The free space of `folder`: the seam's when one holds it, else the disk's (what `raul space` reports).
    ///
    /// # Errors
    /// As [`free_space`], when the seam does not hold the folder.
    pub fn free_space(&self, folder: &Path) -> Result<Space, SpaceError> {
        if let Some(bytes) = self.space.as_ref().and_then(|seam| seam.get(folder)) {
            return Ok(Space {
                folder: folder.to_path_buf(),
                free_bytes: bytes,
                total_bytes: bytes,
            });
        }
        free_space(folder)
    }

    /// The roots game copies are searched under: the person's own folders, or the home given with
    /// [`Context::with_search_home`].
    #[must_use]
    pub fn search_roots(&self) -> crate::detect::SearchRoots {
        match &self.search_home {
            Some(home) => crate::detect::SearchRoots::for_this_machine_at(home),
            None => crate::detect::SearchRoots::for_this_machine(),
        }
    }

    /// Reads and writes the configuration (`config.toml`, `settings.toml`) in `folder` instead of the person's own.
    #[must_use]
    pub fn with_config_folder(mut self, folder: impl Into<PathBuf>) -> Self {
        self.config_folder = Some(folder.into());
        self
    }

    /// Writes no run log for the nvmod commands of this run, so nothing reaches the state folder of the person. A
    /// state folder of its own needs a path in nvmod's run log; until then a run that must not touch the real one
    /// writes none.
    #[must_use]
    pub fn without_run_log(mut self) -> Self {
        self.run_log = false;
        self
    }

    /// The configuration folder: the one given, else [`crate::config::folder`].
    #[must_use]
    pub fn config_folder(&self) -> Option<PathBuf> {
        self.config_folder.clone().or_else(crate::config::folder)
    }

    /// `config.toml` in the configuration folder.
    #[must_use]
    pub fn config_file(&self) -> Option<PathBuf> {
        self.config_folder()
            .map(|f| f.join(crate::config::FILE_NAME))
    }

    /// `settings.toml` in the configuration folder.
    #[must_use]
    pub fn settings_file(&self) -> Option<PathBuf> {
        self.config_folder().map(|f| f.join("settings.toml"))
    }

    /// Whether the nvmod commands of this run write a run log.
    #[must_use]
    pub fn run_log(&self) -> bool {
        self.run_log
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_given_decides_the_files_and_the_default_leaves_the_environment_to_decide() {
        let ctx = Context::new().with_config_folder("/the/config");
        assert_eq!(
            ctx.config_file(),
            Some(PathBuf::from("/the/config/config.toml"))
        );
        assert_eq!(
            ctx.settings_file(),
            Some(PathBuf::from("/the/config/settings.toml"))
        );
        assert_eq!(Context::new().config_file(), crate::config::default_file());
        assert!(Context::new().run_log());
        assert!(!Context::new().without_run_log().run_log());
    }

    #[test]
    fn the_seam_gives_the_free_space_of_the_longest_folder_it_holds() {
        let seam = SpaceSeam::new();
        seam.set("/a", 10);
        seam.set("/a/b", 5);
        assert_eq!(seam.get(Path::new("/a/b/c")), Some(5));
        assert_eq!(seam.get(Path::new("/a/x")), Some(10));
        assert_eq!(seam.get(Path::new("/z")), None);
    }

    #[test]
    fn the_context_reports_the_seams_space_and_volumes() {
        let seam = SpaceSeam::new();
        seam.set("/a", 10);
        seam.add_volume("disk", "/v", 7);
        let ctx = Context::new().with_space(seam);
        assert_eq!(ctx.free_space(Path::new("/a/x")).unwrap().free_bytes, 10);
        let volumes = ctx.volumes();
        assert_eq!(volumes.len(), 1);
        assert_eq!(volumes[0].name, "disk");
        assert_eq!(volumes[0].free_bytes, 7);
    }

    #[test]
    fn a_seam_is_the_same_only_as_itself_and_says_what_it_is() {
        let seam = SpaceSeam::new();
        assert_eq!(seam, seam.clone());
        assert_ne!(seam, SpaceSeam::new());
        assert_eq!(format!("{seam:?}"), "SpaceSeam");
    }

    #[test]
    fn a_context_without_a_seam_reads_the_disk_for_its_folder() {
        assert!(Context::new().free_space(&std::env::temp_dir()).is_ok());
    }

    #[test]
    fn the_search_roots_are_under_the_home_given_or_the_persons_own() {
        let ctx = Context::new().with_search_home("/home/someone");
        assert_eq!(ctx.search_roots().home, PathBuf::from("/home/someone"));
        assert_eq!(
            Context::new().search_roots().home,
            crate::detect::SearchRoots::for_this_machine().home
        );
    }
}
