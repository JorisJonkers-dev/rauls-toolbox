// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-contract
//! What the process says about itself: its peak resident size and its CPU time, read from `/proc` (Linux only). An
//! edge file; the parsing of the text is in `lodwright-contract`.

use lodwright_contract::{parse_cpu_ms, parse_vm_hwm_kib};

/// Peak resident size of this process in MiB (`VmHWM` of `/proc/self/status`), `None` where unavailable.
#[must_use]
pub fn peak_memory_mib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    parse_vm_hwm_kib(&status).map(|kib| kib.div_ceil(1024))
}

/// Start a new peak: after this, [`peak_memory_mib`] reports the highest resident size since now (Linux only; a no-op
/// elsewhere). The peak of one step of a run is read after resetting it at the start of the step.
pub fn reset_peak_memory() {
    // "5" resets the peak resident size (`VmHWM`) to the current one; a file that cannot be written leaves the
    // peak as the whole run's
    let _ = std::fs::write("/proc/self/clear_refs", "5");
}

/// CPU time (user and system, every thread) the process has used so far in milliseconds, `None` where unavailable.
#[must_use]
pub fn process_cpu_ms() -> Option<u64> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    parse_cpu_ms(&stat)
}

#[cfg(test)]
mod tests {
    use super::peak_memory_mib;

    #[test]
    fn the_peak_of_this_process_is_positive_where_proc_exists() {
        if std::path::Path::new("/proc/self/status").exists() {
            assert!(peak_memory_mib().is_some_and(|mib| mib > 0));
        }
    }
}
