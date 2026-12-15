// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The local time zone, for the times the logs show.
//!
//! The program forbids `unsafe`, so it cannot ask the C library for the zone; it asks the system's own tool once, the
//! `date` command (`+%z`) on macOS and Linux and PowerShell on Windows, and keeps the answer. When the tool does not
//! answer, the zone is UTC. The offset is the one in force now, so a log that crosses a change of summer time shows the
//! lines of the other side an hour off. It lives in the service layer because it starts a process (ADR-0016).

use std::sync::OnceLock;

/// Seconds east of UTC of a `+%z` answer, "+0530" or "-0800"; `None` for any other text.
pub fn parse_offset(text: &str) -> Option<i32> {
    let text = text.trim();
    let (sign, digits) = match text.as_bytes().first()? {
        b'+' => (1, &text[1..]),
        b'-' => (-1, &text[1..]),
        _ => return None,
    };
    if digits.len() != 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let hours: i32 = digits[..2].parse().ok()?;
    let minutes: i32 = digits[2..].parse().ok()?;
    (hours <= 23 && minutes <= 59).then_some(sign * (hours * 3600 + minutes * 60))
}

/// Seconds east of UTC of a whole number of seconds as PowerShell prints it, "3600" or "-18000".
pub fn parse_seconds(text: &str) -> Option<i32> {
    let n: i32 = text.trim().parse().ok()?;
    (n.abs() <= 24 * 3600).then_some(n)
}

/// Asks the system for the offset now, through the tool runner.
fn ask() -> Option<i32> {
    use raul_runner::{Call, Runner};
    use std::ffi::OsString;
    use std::path::Path;
    let runner = Runner::default().inherit(&["TZ", "PATH", "SystemRoot"]);
    if cfg!(windows) {
        let args: Vec<OsString> = [
            "-NoProfile",
            "-Command",
            "[int][TimeZoneInfo]::Local.GetUtcOffset([DateTime]::UtcNow).TotalSeconds",
        ]
        .map(OsString::from)
        .to_vec();
        let out = runner
            .run(&Call::new("powershell", Path::new("powershell"), &args))
            .ok()?;
        parse_seconds(&String::from_utf8_lossy(&out.stdout))
    } else {
        let args = [OsString::from("+%z")];
        let out = runner
            .run(&Call::new("date", Path::new("/bin/date"), &args))
            .ok()?;
        parse_offset(&String::from_utf8_lossy(&out.stdout))
    }
}

/// Seconds east of UTC the local zone is, asked once.
pub fn offset_secs() -> i32 {
    static OFFSET: OnceLock<i32> = OnceLock::new();
    *OFFSET.get_or_init(|| ask().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_offset_is_read_from_the_systems_answer() {
        assert_eq!(parse_offset("+0100\n"), Some(3600));
        assert_eq!(parse_offset("-0800"), Some(-8 * 3600));
        assert_eq!(parse_offset("+0530"), Some(19_800));
        assert_eq!(parse_offset("+0000"), Some(0));
        assert_eq!(parse_offset(""), None);
        assert_eq!(parse_offset("0100"), None);
        assert_eq!(parse_offset("+25:00"), None);
        assert_eq!(parse_offset("+2500"), None);
        assert_eq!(parse_offset("+01a0"), None);
        assert_eq!(parse_seconds("3600\r\n"), Some(3600));
        assert_eq!(parse_seconds("-18000"), Some(-18_000));
        assert_eq!(parse_seconds("x"), None);
        assert_eq!(parse_seconds("999999"), None);
    }
}
