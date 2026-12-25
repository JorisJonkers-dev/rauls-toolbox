// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! How long a game ran, in words.

/// Format a duration in seconds.
///
/// Examples: `3 s`, `59 s`, `1 min`, `1 h 1 min`, `2 h`.
#[must_use]
pub fn duration_text(secs: u64) -> String {
    if secs < 60 {
        format!("{secs} s")
    } else {
        let mins = secs / 60;
        if mins < 60 {
            format!("{mins} min")
        } else {
            let hours = mins / 60;
            let remaining_mins = mins % 60;
            if remaining_mins == 0 {
                format!("{hours} h")
            } else {
                format!("{hours} h {remaining_mins} min")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_text_formats() {
        assert_eq!(duration_text(3), "3 s");
        assert_eq!(duration_text(59), "59 s");
        assert_eq!(duration_text(60), "1 min");
        assert_eq!(duration_text(61 * 60), "1 h 1 min");
        assert_eq!(duration_text(2 * 60 * 60), "2 h");
    }
}
