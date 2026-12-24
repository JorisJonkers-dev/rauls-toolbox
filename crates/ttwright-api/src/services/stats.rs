// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
//! What a step of an install reports back: how many assets and archives were made, and what went wrong.

/// The counts and the messages of one run over the assets.
#[derive(Debug, Default)]
pub struct ProcessingStats {
    /// Assets that were made.
    pub success: usize,
    /// Assets that could not be made.
    pub failed: usize,
    /// Archives of the destination that were written.
    pub bsa_success: usize,
    /// Archives of the destination that could not be written, or that miss a file.
    pub bsa_failed: usize,
    /// What went wrong, one line each. Never more than [`ERRORS_KEPT`].
    pub errors: Vec<String>,
    /// The run stopped early because it was cancelled; the journal says what is done.
    pub cancelled: bool,
}

/// Most error lines the statistics of an install keep.
pub const ERRORS_KEPT: usize = 100;

impl ProcessingStats {
    /// Add the statistics of the next batch of assets: the counts sum, the error lines follow (up to
    /// [`ERRORS_KEPT`]), and the run is cancelled when either was.
    pub fn absorb(&mut self, next: ProcessingStats) {
        self.success += next.success;
        self.failed += next.failed;
        self.bsa_success += next.bsa_success;
        self.bsa_failed += next.bsa_failed;
        let room = ERRORS_KEPT.saturating_sub(self.errors.len());
        self.errors.extend(next.errors.into_iter().take(room));
        self.cancelled |= next.cancelled;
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
}
