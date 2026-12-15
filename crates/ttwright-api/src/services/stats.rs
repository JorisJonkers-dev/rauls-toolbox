// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use std::time::Duration;

/// Summary of memory usage over a monitoring period.
#[derive(Debug, Clone)]
pub struct MemoryReport {
    pub initial_rss_mb: f64,
    pub peak_rss_mb: f64,
    pub final_rss_mb: f64,
    pub delta_mb: f64,
    pub system_total_mb: f64,
    pub system_available_mb: f64,
    pub elapsed: Duration,
}

impl std::fmt::Display for MemoryReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "RAM: {:.0} MB initial → {:.0} MB peak (Δ{:.0} MB) | Final: {:.0} MB | System: {:.0}/{:.0} GB avail",
            self.initial_rss_mb,
            self.peak_rss_mb,
            self.delta_mb,
            self.final_rss_mb,
            self.system_available_mb / 1024.0,
            self.system_total_mb / 1024.0,
        )
    }
}

/// Per-operation timing breakdown.
#[derive(Debug, Default, Clone)]
pub struct OpTimings {
    pub copy_ns: u64,
    pub new_ns: u64,
    pub patch_ns: u64,
    pub ogg_ns: u64,
    pub audio_ns: u64,
    pub decompress_ns: u64,
    pub copy_count: usize,
    pub new_count: usize,
    pub patch_count: usize,
    pub ogg_count: usize,
    pub audio_count: usize,
    pub decompress_count: usize,
}

impl std::fmt::Display for OpTimings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let format_line = |name: &str, ns: u64, count: usize| -> String {
            if count == 0 {
                return String::new();
            }
            let secs = ns as f64 / 1_000_000_000.0;
            let avg_ms = if count > 0 {
                ns as f64 / count as f64 / 1_000_000.0
            } else {
                0.0
            };
            format!(
                "    {:<14} {:>8} ops  {:>8.1}s thread-time  {:>6.1}ms avg\n",
                name, count, secs, avg_ms
            )
        };

        write!(
            f,
            "{}{}{}{}{}{}",
            format_line("Decompress", self.decompress_ns, self.decompress_count),
            format_line("Copy", self.copy_ns, self.copy_count),
            format_line("New", self.new_ns, self.new_count),
            format_line("Patch", self.patch_ns, self.patch_count),
            format_line("OggEnc2", self.ogg_ns, self.ogg_count),
            format_line("AudioEnc", self.audio_ns, self.audio_count),
        )
    }
}

/// Statistics from processing.
#[derive(Debug, Default)]
pub struct ProcessingStats {
    pub success: usize,
    pub failed: usize,
    pub bsa_success: usize,
    pub bsa_failed: usize,
    pub errors: Vec<String>,
    pub memory: Option<MemoryReport>,
    pub timings: Option<OpTimings>,
    /// The run stopped early because it was cancelled; the journal says what is done.
    pub cancelled: bool,
}

/// Most error lines the statistics of an install keep.
const ERRORS_KEPT: usize = 100;

impl ProcessingStats {
    /// Add the statistics of the next batch of assets: the counts sum, the error lines follow (up to
    /// [`ERRORS_KEPT`]), the later memory report and timings replace the earlier, and the run is cancelled when
    /// either was.
    pub fn absorb(&mut self, next: ProcessingStats) {
        self.success += next.success;
        self.failed += next.failed;
        self.bsa_success += next.bsa_success;
        self.bsa_failed += next.bsa_failed;
        let room = ERRORS_KEPT.saturating_sub(self.errors.len());
        self.errors.extend(next.errors.into_iter().take(room));
        if next.memory.is_some() {
            self.memory = next.memory;
        }
        if next.timings.is_some() {
            self.timings = next.timings;
        }
        self.cancelled |= next.cancelled;
    }

    pub fn print_summary(&self) {
        tracing::info!("\nProcessing Summary:");
        tracing::info!("  Successful: {}", self.success);
        tracing::info!("  Failed: {}", self.failed);
        if self.bsa_success > 0 || self.bsa_failed > 0 {
            tracing::info!(
                "  BSA archives: {} built, {} failed",
                self.bsa_success,
                self.bsa_failed
            );
        }

        if let Some(ref timings) = self.timings {
            tracing::info!("\n  Operation Breakdown (thread-time = sum of per-thread durations):");
            tracing::info!("{}", timings);
        }

        if let Some(ref mem) = self.memory {
            tracing::info!("\n  Memory Usage:");
            tracing::info!("    Initial RSS:       {:.0} MB", mem.initial_rss_mb);
            tracing::info!("    Peak RSS:          {:.0} MB", mem.peak_rss_mb);
            tracing::info!("    Delta (peak-init): {:.0} MB", mem.delta_mb);
            tracing::info!("    Final RSS:         {:.0} MB", mem.final_rss_mb);
            tracing::info!(
                "    System Available:  {:.1} GB / {:.1} GB total",
                mem.system_available_mb / 1024.0,
                mem.system_total_mb / 1024.0
            );
        }

        if !self.errors.is_empty() {
            tracing::info!("\nErrors:");
            for error in &self.errors {
                tracing::info!("  - {}", error);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(success: usize, failed: usize, errors: &[&str]) -> ProcessingStats {
        ProcessingStats {
            success,
            failed,
            bsa_success: 1,
            bsa_failed: 2,
            errors: errors.iter().map(|e| (*e).to_owned()).collect(),
            ..ProcessingStats::default()
        }
    }

    #[test]
    fn the_statistics_of_two_batches_add_up() {
        let mut total = stats(3, 1, &["a"]);
        let mut next = stats(4, 0, &["b"]);
        next.cancelled = true;
        total.absorb(next);
        assert_eq!((total.success, total.failed), (7, 1));
        assert_eq!((total.bsa_success, total.bsa_failed), (2, 4));
        assert_eq!(total.errors, vec!["a".to_owned(), "b".to_owned()]);
        assert!(total.cancelled);
        total.absorb(stats(0, 0, &[]));
        assert!(total.cancelled, "once cancelled, always");
    }

    #[test]
    fn the_error_lines_stop_at_a_hundred() {
        let many: Vec<String> = (0..80).map(|n| format!("e{n}")).collect();
        let refs: Vec<&str> = many.iter().map(String::as_str).collect();
        let mut total = stats(0, 80, &refs);
        total.absorb(stats(0, 80, &refs));
        assert_eq!(total.errors.len(), 100);
        assert_eq!(total.errors[99], "e19");
    }

    #[test]
    fn the_later_report_replaces_the_earlier_and_a_missing_one_changes_nothing() {
        let report = |peak: f64| MemoryReport {
            initial_rss_mb: 1.0,
            peak_rss_mb: peak,
            final_rss_mb: 1.0,
            delta_mb: 0.0,
            system_total_mb: 1.0,
            system_available_mb: 1.0,
            elapsed: Duration::from_secs(1),
        };
        let mut total = ProcessingStats {
            memory: Some(report(5.0)),
            ..ProcessingStats::default()
        };
        total.absorb(ProcessingStats::default());
        assert_eq!(total.memory.as_ref().map(|m| m.peak_rss_mb), Some(5.0));
        total.absorb(ProcessingStats {
            memory: Some(report(9.0)),
            timings: Some(OpTimings::default()),
            ..ProcessingStats::default()
        });
        assert_eq!(total.memory.as_ref().map(|m| m.peak_rss_mb), Some(9.0));
        assert!(total.timings.is_some());
    }
}
