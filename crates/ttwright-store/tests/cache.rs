// SPDX-License-Identifier: GPL-3.0-only
//! The archive cache keeps what it is given on disk and hands it back.

use std::path::Path;

use ttwright_store::BsaCache;
use ttwright_testkit::TempDir;

#[test]
fn a_cached_file_reads_back_and_the_cache_clears() {
    let dir = TempDir::new("store-cache");
    let cache = BsaCache::new_at(dir.path().to_path_buf()).unwrap();
    let bsa = Path::new("Data/Synthetic.bsa");

    assert_eq!(cache.insert(bsa, "a/b.txt", b"hello").unwrap(), 5);
    assert_eq!(
        cache.get(bsa, "a/b.txt").unwrap().as_deref(),
        Some(&b"hello"[..])
    );
    assert_eq!(cache.get(bsa, "a/missing.txt").unwrap(), None);
    assert_eq!(cache.file_count().unwrap(), 1);
    assert_eq!(cache.total_bytes(), 5);

    cache.clear().unwrap();
    assert_eq!(cache.file_count().unwrap(), 0);
    assert_eq!(cache.total_bytes(), 0);
}

#[test]
fn a_streamed_insert_counts_what_the_producer_yields() {
    let dir = TempDir::new("store-stream");
    let cache = BsaCache::new_at(dir.path().to_path_buf()).unwrap();
    let bsa = Path::new("Data/Synthetic.bsa");

    let (count, bytes) = cache
        .insert_streaming(bsa, |insert| {
            insert("one.txt".to_owned(), vec![1; 3])?;
            insert("two.txt".to_owned(), vec![2; 4])
        })
        .unwrap();

    assert_eq!((count, bytes), (2, 7));
    assert_eq!(cache.get(bsa, "two.txt").unwrap(), Some(vec![2; 4]));
}
