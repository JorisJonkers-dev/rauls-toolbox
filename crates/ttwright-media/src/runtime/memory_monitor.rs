// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use tracing::{info, warn};
use ttwright_api::MemoryReport;
use ttwright_api::system_memory::SystemMemory;

/// Lightweight background RAM monitor that tracks process memory usage.
/// Samples RSS and available system RAM at configurable intervals.
pub struct MemoryMonitor {
    running: Arc<AtomicBool>,
    peak_rss_bytes: Arc<AtomicU64>,
    initial_rss_bytes: u64,
    handle: Option<thread::JoinHandle<()>>,
    start: Instant,
}

impl MemoryMonitor {
    /// Start monitoring with the given sample interval.
    /// A good default is 250ms - frequent enough to catch spikes, low overhead.
    pub fn start(interval: Duration) -> Self {
        let running = Arc::new(AtomicBool::new(true));
        let peak_rss_bytes = Arc::new(AtomicU64::new(0));
        let initial_rss = get_rss_bytes();

        peak_rss_bytes.store(initial_rss, Ordering::Relaxed);

        let r = running.clone();
        let peak = peak_rss_bytes.clone();

        let handle = thread::Builder::new()
            .name("memory-monitor".into())
            .spawn(move || {
                while r.load(Ordering::Relaxed) {
                    let rss = get_rss_bytes();
                    peak.fetch_max(rss, Ordering::Relaxed);
                    thread::sleep(interval);
                }
            })
            .map_err(|e| warn!("Failed to spawn memory monitor thread: {}", e))
            .ok();

        Self {
            running,
            peak_rss_bytes,
            initial_rss_bytes: initial_rss,
            handle,
            start: Instant::now(),
        }
    }

    /// Get current RSS in MB (can be called while monitoring is active).
    pub fn current_rss_mb(&self) -> f64 {
        get_rss_bytes() as f64 / 1024.0 / 1024.0
    }

    /// Get peak RSS seen so far in MB.
    pub fn peak_rss_mb(&self) -> f64 {
        self.peak_rss_bytes.load(Ordering::Relaxed) as f64 / 1024.0 / 1024.0
    }

    /// Stop monitoring and return a summary report.
    pub fn stop(mut self) -> MemoryReport {
        self.running.store(false, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }

        let final_rss = get_rss_bytes();
        let peak = self.peak_rss_bytes.load(Ordering::Relaxed);
        // Final sample might be highest
        let peak = peak.max(final_rss);

        let system = SystemMemory::read();

        let report = MemoryReport {
            initial_rss_mb: self.initial_rss_bytes as f64 / 1024.0 / 1024.0,
            peak_rss_mb: peak as f64 / 1024.0 / 1024.0,
            final_rss_mb: final_rss as f64 / 1024.0 / 1024.0,
            delta_mb: (peak - self.initial_rss_bytes) as f64 / 1024.0 / 1024.0,
            system_total_mb: system.total as f64 / 1024.0 / 1024.0,
            system_available_mb: system.available as f64 / 1024.0 / 1024.0,
            elapsed: self.start.elapsed(),
        };

        info!("Memory: {}", report);
        report
    }
}

impl Drop for MemoryMonitor {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

/// Read process RSS in bytes (cross-platform via sysinfo).
fn get_rss_bytes() -> u64 {
    // Linux fast path: /proc/self/statm
    #[cfg(target_os = "linux")]
    {
        if let Ok(statm) = std::fs::read_to_string("/proc/self/statm") {
            let parts: Vec<&str> = statm.split_whitespace().collect();
            if parts.len() >= 2
                && let Ok(rss_pages) = parts[1].parse::<u64>()
            {
                let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64;
                return rss_pages * page_size;
            }
        }
    }

    // Cross-platform fallback: use sysinfo
    #[cfg(not(target_os = "linux"))]
    {
        use sysinfo::{Pid, ProcessRefreshKind, RefreshKind, System};
        let pid = Pid::from_u32(std::process::id());
        let Ok(mut sys) = System::new_with_specifics(
            RefreshKind::nothing().with_processes(ProcessRefreshKind::nothing().with_memory()),
        ) else {
            return 0;
        };
        sys.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing().with_memory(),
        );
        if let Some(process) = sys.process(pid) {
            return process.memory();
        }
    }
    0
}

/// Get current process RSS in MB (standalone function for one-off checks).
pub fn current_rss_mb() -> f64 {
    get_rss_bytes() as f64 / 1024.0 / 1024.0
}

/// Print a one-line RAM status to stdout.
pub fn print_ram_status(label: &str) {
    let rss = current_rss_mb();
    let system = SystemMemory::read();
    let (available_gb, total_gb) = (system.available_gb(), system.total_gb());
    tracing::info!(
        "  [RAM] {}: Process {:.0} MB | System {:.1}/{:.1} GB available",
        label,
        rss,
        available_gb,
        total_gb
    );
}
