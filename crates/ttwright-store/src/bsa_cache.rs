// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use anyhow::{Context, Result};
use rusqlite::{Connection, params};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use tracing::{info, warn};

/// SQLite-based cache for BSA file extraction
/// Stores extracted files on disk instead of RAM, dramatically reducing memory usage
pub struct BsaCache {
    /// The open database; `None` once the cache is closed.
    conn: Mutex<Option<Connection>>,
    db_path: PathBuf,
    /// Track total bytes stored for stats
    total_bytes: std::sync::atomic::AtomicUsize,
}

impl BsaCache {
    /// Create a new SQLite cache in the specified directory
    pub fn new_at(base_dir: PathBuf) -> Result<Self> {
        let db_path = base_dir.join(format!(".ttw_bsa_cache_{}.db", std::process::id()));

        // If a stale file exists from a crashed run, try to remove it
        if db_path.exists()
            && let Err(e) = std::fs::remove_file(&db_path)
        {
            warn!(
                "Failed to remove stale cache file {}: {}",
                db_path.display(),
                e
            );
        }

        let conn = Connection::open(&db_path).with_context(|| {
            format!(
                "Failed to create SQLite cache at {}\n\
                Possible causes:\n\
                - Disk is full (check with 'df -h {}')\n\
                - Permission denied (check directory permissions)\n\
                - Filesystem is read-only",
                db_path.display(),
                base_dir.display()
            )
        })?;

        // Configure for performance with minimal memory footprint
        conn.execute_batch(
            "PRAGMA journal_mode = OFF;
             PRAGMA synchronous = OFF;
             PRAGMA cache_size = 1000;
             PRAGMA temp_store = FILE;
             PRAGMA locking_mode = EXCLUSIVE;
             PRAGMA mmap_size = 0;",
        )
        .context("Failed to configure SQLite pragmas")?;

        // Create cache table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS bsa_cache (
                bsa_path TEXT NOT NULL,
                file_path TEXT NOT NULL,
                data BLOB NOT NULL,
                PRIMARY KEY (bsa_path, file_path)
            )",
            [],
        )
        .context("Failed to create bsa_cache table")?;

        info!("Created SQLite BSA cache at {}", db_path.display());

        Ok(Self {
            conn: Mutex::new(Some(conn)),
            db_path,
            total_bytes: std::sync::atomic::AtomicUsize::new(0),
        })
    }

    fn conn(&self) -> Result<MutexGuard<'_, Option<Connection>>> {
        self.conn
            .lock()
            .map_err(|_| anyhow::anyhow!("BSA cache connection lock poisoned"))
    }

    /// Insert a file into the cache
    /// Returns the size of the data stored
    pub fn insert(&self, bsa_path: &Path, file_path: &str, data: &[u8]) -> Result<usize> {
        let bsa_str = bsa_path.to_string_lossy();
        let guard = self.conn()?;
        let conn = guard.as_ref().context("The BSA cache is closed")?;

        conn.execute(
            "INSERT OR REPLACE INTO bsa_cache (bsa_path, file_path, data) VALUES (?1, ?2, ?3)",
            params![bsa_str.as_ref(), file_path, data],
        )
        .with_context(|| format!("Failed to cache {}:{}", bsa_str, file_path))?;

        self.total_bytes
            .fetch_add(data.len(), std::sync::atomic::Ordering::Relaxed);
        Ok(data.len())
    }

    /// Insert multiple files using a callback that yields files one at a time
    /// This avoids loading all files into RAM - each file is inserted and then dropped
    pub fn insert_streaming<F>(&self, bsa_path: &Path, mut producer: F) -> Result<(usize, usize)>
    where
        F: FnMut(&mut dyn FnMut(String, Vec<u8>) -> Result<()>) -> Result<()>,
    {
        let bsa_str = bsa_path.to_string_lossy().to_string();
        let mut guard = self.conn()?;
        let conn = guard.as_mut().context("The BSA cache is closed")?;

        let tx = conn.transaction().context("Failed to start transaction")?;

        let mut count = 0;
        let mut bytes = 0;

        {
            let mut stmt = tx.prepare_cached(
                "INSERT OR REPLACE INTO bsa_cache (bsa_path, file_path, data) VALUES (?1, ?2, ?3)"
            ).context("Failed to prepare insert statement")?;

            let mut inserter = |file_path: String, data: Vec<u8>| -> Result<()> {
                bytes += data.len();
                stmt.execute(params![&bsa_str, &file_path, &data])
                    .with_context(|| format!("Failed to cache {}:{}", bsa_str, file_path))?;
                count += 1;
                Ok(())
            };

            producer(&mut inserter)?;
        }

        tx.commit().context("Failed to commit transaction")?;

        self.total_bytes
            .fetch_add(bytes, std::sync::atomic::Ordering::Relaxed);
        Ok((count, bytes))
    }

    /// Get a file from the cache
    pub fn get(&self, bsa_path: &Path, file_path: &str) -> Result<Option<Vec<u8>>> {
        let bsa_str = bsa_path.to_string_lossy();
        let guard = self.conn()?;
        let conn = guard.as_ref().context("The BSA cache is closed")?;

        let mut stmt = conn
            .prepare_cached("SELECT data FROM bsa_cache WHERE bsa_path = ?1 AND file_path = ?2")
            .context("Failed to prepare select statement")?;

        let result = stmt.query_row(params![bsa_str.as_ref(), file_path], |row| {
            row.get::<_, Vec<u8>>(0)
        });

        match result {
            Ok(data) => Ok(Some(data)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e).context("Failed to query cache"),
        }
    }

    /// Clear all cached data
    pub fn clear(&self) -> Result<()> {
        let guard = self.conn()?;
        let conn = guard.as_ref().context("The BSA cache is closed")?;
        conn.execute("DELETE FROM bsa_cache", [])
            .context("Failed to clear cache")?;
        self.total_bytes
            .store(0, std::sync::atomic::Ordering::Relaxed);
        Ok(())
    }

    /// Get total bytes stored in cache
    pub fn total_bytes(&self) -> usize {
        self.total_bytes.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Get number of files in cache
    pub fn file_count(&self) -> Result<usize> {
        let guard = self.conn()?;
        let conn = guard.as_ref().context("The BSA cache is closed")?;
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM bsa_cache", [], |row| row.get(0))
            .context("Failed to count cached files")?;
        Ok(count as usize)
    }

    /// Get database file size on disk
    pub fn db_size_bytes(&self) -> u64 {
        std::fs::metadata(&self.db_path)
            .map(|m| m.len())
            .unwrap_or(0)
    }

    /// Close the database, then remove its file.
    ///
    /// The connection is closed before the removal: Windows refuses to remove a file that a handle still
    /// holds open, while Unix does not. A removal that fails is returned, not ignored. Calling it again after
    /// it succeeded does nothing; the cache takes no more inserts once it is closed.
    pub fn close(&mut self) -> Result<()> {
        let connection = self
            .conn
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let mut result: Result<()> = Ok(());
        if let Some(connection) = connection
            && let Err((_, e)) = connection.close()
        {
            result = Err(anyhow::Error::new(e)).context(format!(
                "Failed to close the SQLite cache at {}",
                self.db_path.display()
            ));
        }
        match std::fs::remove_file(&self.db_path) {
            Ok(()) => info!("Cleaned up SQLite cache: {}", self.db_path.display()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                let removal: Result<()> = Err(e).with_context(|| {
                    format!(
                        "Failed to remove the temp cache file {}",
                        self.db_path.display()
                    )
                });
                result = result.and(removal);
            }
        }
        result
    }
}

impl Drop for BsaCache {
    fn drop(&mut self) {
        // A drop cannot return the error, so it is logged; a caller that needs it calls `close` first.
        if let Err(e) = self.close() {
            warn!("{e:#}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ttwright_testkit::TempDir;

    #[test]
    fn dropping_the_cache_closes_and_removes_its_database_file() {
        let dir = TempDir::new("bsa-cache-drop");
        let path = {
            let cache = BsaCache::new_at(dir.path().to_path_buf()).unwrap();
            cache.insert(Path::new("a.bsa"), "x.txt", b"data").unwrap();
            assert!(cache.db_path.exists());
            cache.db_path.clone()
        };
        assert!(
            !path.exists(),
            "the database file is gone once the cache is dropped"
        );
    }

    #[test]
    fn close_removes_the_file_and_takes_no_more_inserts() {
        let dir = TempDir::new("bsa-cache-close");
        let mut cache = BsaCache::new_at(dir.path().to_path_buf()).unwrap();
        cache.insert(Path::new("a.bsa"), "x.txt", b"data").unwrap();
        let path = cache.db_path.clone();
        cache.close().unwrap();
        assert!(!path.exists());
        assert!(cache.insert(Path::new("a.bsa"), "y.txt", b"data").is_err());
        cache.close().unwrap();
    }

    #[test]
    fn close_reports_a_database_file_it_cannot_remove() {
        let dir = TempDir::new("bsa-cache-stuck");
        let mut cache = BsaCache::new_at(dir.path().to_path_buf()).unwrap();
        let path = cache.db_path.clone();
        cache.close().unwrap();
        // Something that is not a file now sits where the database was: the removal fails and close says so.
        std::fs::create_dir(&path).unwrap();
        let err = cache.close().unwrap_err();
        assert!(
            format!("{err:#}").contains("Failed to remove the temp cache file"),
            "{err:#}"
        );
        std::fs::remove_dir(&path).unwrap();
    }
}
