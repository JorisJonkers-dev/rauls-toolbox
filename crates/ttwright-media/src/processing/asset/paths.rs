// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use tracing::info;
use ttwright_api::system_memory::SystemMemory;

/// Get number of chunks based on available RAM.
///
/// Streaming BSA builders write to disk instead of holding all files in RAM, so
/// chunking can be more aggressive than the original all-in-memory flow.
pub(super) fn get_chunk_count_for_ram() -> usize {
    let available_gb = SystemMemory::read().available_gb();

    let chunks = if available_gb >= 6.0 {
        1
    } else if available_gb >= 4.0 {
        2
    } else {
        4
    };

    info!(
        "System RAM: {:.1}GB available -> {} chunk(s) (streaming mode)",
        available_gb, chunks
    );

    chunks
}
