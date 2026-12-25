// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! When little space is left on a disk.

/// Free space below which a person is warned.
pub const LOW_STORAGE_BYTES: u64 = 20 * 1024 * 1024 * 1024;

/// Whether `free` bytes are so few that an install or a LOD run may fill the disk.
#[must_use]
pub const fn is_low_on_space(free: u64) -> bool {
    free < LOW_STORAGE_BYTES
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_testkit::{covers, ids};

    #[test]
    fn less_than_the_limit_is_low() {
        covers(&[ids::diagnose::doctor::DISK_SPACE]);
        assert!(is_low_on_space(LOW_STORAGE_BYTES - 1) && !is_low_on_space(LOW_STORAGE_BYTES));
    }
}
