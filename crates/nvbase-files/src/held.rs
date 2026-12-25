// SPDX-License-Identifier: GPL-3.0-only
//! A lock between programs that ends with the program that holds it: the system drops it, also after a crash. So nobody
//! has to judge from a process id whether the holder still runs, which is wrong once the system gives the number to
//! another program, and which two programs can judge at the same moment.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long [`SystemLock::take_within`] sleeps between two tries.
const PAUSE: Duration = Duration::from_millis(20);

/// A lock on a small file of its own, which exists while the lock is held. Dropping it gives the lock back and removes the
/// file; after a crash the empty file stays and is used again.
///
/// The folder of the file must be there. The lock works between programs that name the same file, on one machine.
#[derive(Debug)]
pub struct SystemLock {
    /// Held for as long as this is open.
    file: Option<File>,
    path: PathBuf,
}

impl SystemLock {
    /// Takes the lock `path`, or gives `None` when somebody holds it.
    ///
    /// # Errors
    /// The file cannot be made, or the file system knows no locks.
    pub fn try_take(path: &Path) -> io::Result<Option<SystemLock>> {
        // The holder removes the file when it is done, so a file that was opened in time and locked too late may be one
        // that nobody else can find any more. Then the next one is tried.
        loop {
            let Some(file) = open_alone(path)? else {
                return Ok(None);
            };
            if is_at(&file, path)? {
                return Ok(Some(SystemLock {
                    file: Some(file),
                    path: path.to_path_buf(),
                }));
            }
        }
    }

    /// Takes the lock `path`, waiting up to `limit` for the one who holds it.
    ///
    /// # Errors
    /// As [`SystemLock::try_take`].
    pub fn take_within(path: &Path, limit: Duration) -> io::Result<Option<SystemLock>> {
        let start = Instant::now();
        loop {
            match SystemLock::try_take(path)? {
                None if start.elapsed() < limit => std::thread::sleep(PAUSE),
                taken => return Ok(taken),
            }
        }
    }
}

impl Drop for SystemLock {
    fn drop(&mut self) {
        // While it is still held, so that the file of the next holder is not removed. Windows removes it by itself.
        if cfg!(unix) {
            let _ = fs::remove_file(&self.path);
        }
        drop(self.file.take());
    }
}

/// The file `path`, made when it is missing, with the lock on it; `None` when somebody else has it.
#[cfg(unix)]
fn open_alone(path: &Path) -> io::Result<Option<File>> {
    let mut options = OpenOptions::new();
    let file = options
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(e)) => Err(e),
    }
}

/// On Windows the open file is the lock: nobody else can open it, and it is gone when it is closed, by whatever way.
#[cfg(windows)]
fn open_alone(path: &Path) -> io::Result<Option<File>> {
    use std::os::windows::fs::OpenOptionsExt;
    const HIDDEN: u32 = 0x2;
    const DELETE_ON_CLOSE: u32 = 0x0400_0000;
    const ACCESS_DENIED: i32 = 5;
    const SHARING_VIOLATION: i32 = 32;
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(false);
    options
        .share_mode(0)
        .attributes(HIDDEN)
        .custom_flags(DELETE_ON_CLOSE);
    // For a moment after the holder has let go, Windows denies access to the file that is about to be gone.
    let going = |e: &io::Error| e.raw_os_error() == Some(ACCESS_DENIED);
    match crate::busy::patiently(|| options.open(path), going, std::thread::sleep) {
        Ok(file) => Ok(Some(file)),
        Err(e) if e.raw_os_error() == Some(SHARING_VIOLATION) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Whether `file` is the one that is at `path` now.
#[cfg(unix)]
fn is_at(file: &File, path: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let mine = file.metadata()?;
    match fs::metadata(path) {
        Ok(there) => Ok((there.dev(), there.ino()) == (mine.dev(), mine.ino())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// Nobody can remove or replace a file on Windows while it is open like this.
#[cfg(windows)]
#[allow(clippy::unnecessary_wraps)]
fn is_at(_: &File, _: &Path) -> io::Result<bool> {
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_process::CommandLine;

    /// A slow machine must not fail a test. One that hangs is stopped from outside.
    const NO_LIMIT: Duration = Duration::MAX;

    #[test]
    fn a_lock_is_held_by_one_and_leaves_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.lock");
        let held = SystemLock::try_take(&path).unwrap().expect("free");
        assert!(path.exists());
        assert!(SystemLock::try_take(&path).unwrap().is_none());
        assert!(
            SystemLock::take_within(&path, Duration::ZERO)
                .unwrap()
                .is_none()
        );
        drop(held);
        assert!(!path.exists());
        assert!(SystemLock::try_take(&path).unwrap().is_some());
    }

    #[test]
    fn a_file_that_a_crash_left_does_not_hold_the_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.lock");
        fs::write(&path, "").unwrap();
        assert!(SystemLock::try_take(&path).unwrap().is_some());
    }

    #[test]
    fn a_folder_that_is_not_there_is_an_error_and_not_a_lock_that_is_held() {
        let dir = tempfile::tempdir().unwrap();
        assert!(SystemLock::try_take(&dir.path().join("no/x.lock")).is_err());
    }

    /// Not a test of its own: the program that the next test starts and kills.
    #[test]
    fn holder() {
        let Some(path) = std::env::var_os("LOCK_TO_HOLD") else {
            return;
        };
        let _held = SystemLock::try_take(Path::new(&path))
            .unwrap()
            .expect("free");
        println!("held");
        loop {
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    #[test]
    fn a_program_that_is_killed_gives_its_lock_back() {
        use std::io::BufRead;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.lock");
        let program = CommandLine::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("held::tests::holder")
            .arg("--nocapture");
        let mut child = program
            .to_command()
            .env("LOCK_TO_HOLD", &path)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let lines = io::BufReader::new(child.stdout.take().unwrap()).lines();
        assert!(lines.map_while(Result::ok).any(|l| l.contains("held")));
        assert!(SystemLock::try_take(&path).unwrap().is_none());
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(SystemLock::take_within(&path, NO_LIMIT).unwrap().is_some());
    }

    #[test]
    fn many_at_once_never_hold_it_together() {
        use std::sync::atomic::{AtomicU32, Ordering};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.lock");
        let (inside, turns) = (AtomicU32::new(0), AtomicU32::new(0));
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    for _ in 0..100 {
                        // Without a pause, so that the tries fall into the moment when a holder lets go.
                        let held = loop {
                            if let Some(held) = SystemLock::try_take(&path).unwrap() {
                                break held;
                            }
                            std::thread::yield_now();
                        };
                        assert_eq!(inside.fetch_add(1, Ordering::SeqCst), 0);
                        turns.fetch_add(1, Ordering::SeqCst);
                        for _ in 0..20 {
                            std::thread::yield_now();
                        }
                        assert_eq!(inside.fetch_sub(1, Ordering::SeqCst), 1);
                        drop(held);
                    }
                });
            }
        });
        assert_eq!(turns.load(Ordering::SeqCst), 800);
    }
}
