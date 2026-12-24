// SPDX-License-Identifier: GPL-3.0-only

//! Waiting for a file that another program holds. On Windows a virus scanner or an indexer opens a new file for a
//! moment, and until it lets go the file cannot be replaced or removed, and with some programs not be read.

use std::io;
use std::time::Duration;

/// How long to wait before each further try, in milliseconds. It is a little more than a second in all: longer than a
/// scan of one file takes, and short enough for a person who waits for an error.
const WAITS: [u64; 8] = [5, 10, 20, 40, 80, 160, 320, 640];

/// Does `attempt`, and does it again after a `wait` as long as it fails with an error that is `busy`.
pub(crate) fn patiently<T>(
    mut attempt: impl FnMut() -> io::Result<T>,
    busy: impl Fn(&io::Error) -> bool,
    mut wait: impl FnMut(Duration),
) -> io::Result<T> {
    for millis in WAITS {
        match attempt() {
            Err(error) if busy(&error) => wait(Duration::from_millis(millis)),
            done => return done,
        }
    }
    attempt()
}

/// Whether Windows gives `code` for a file that another program holds: access denied (5), a sharing violation (32) or a
/// lock violation (33). The first is also the answer when the person may not change the file, so an error that stays is
/// an error.
#[cfg(any(windows, test))]
pub(crate) fn windows_says_busy(code: Option<i32>) -> bool {
    matches!(code, Some(5 | 32 | 33))
}

/// Whether Windows gives `code` when a file cannot be read because another program holds it. Access denied is not among
/// them: a file that the person may not read stays so, and a search through many of those must not wait for each.
#[cfg(any(windows, test))]
pub(crate) fn windows_says_unreadable_now(code: Option<i32>) -> bool {
    matches!(code, Some(32 | 33))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `attempt` with the code that it gives for each try, and tells how often it was tried and how long it waited.
    fn run(attempt: impl Fn(usize) -> io::Result<()>) -> (io::Result<()>, usize, Duration) {
        let (mut tries, mut waited) = (0, Duration::ZERO);
        let result = patiently(
            || {
                tries += 1;
                attempt(tries)
            },
            |error| windows_says_busy(error.raw_os_error()),
            |time| waited += time,
        );
        (result, tries, waited)
    }

    #[test]
    fn a_busy_file_is_tried_again_until_it_is_free() {
        let (result, tries, waited) = run(|n| match n {
            1 => Err(io::Error::from_raw_os_error(32)),
            2 => Err(io::Error::from_raw_os_error(5)),
            _ => Ok(()),
        });
        assert!(result.is_ok());
        assert_eq!((tries, waited), (3, Duration::from_millis(15)));
    }

    #[test]
    fn a_file_that_stays_busy_is_an_error_in_the_end() {
        let (result, tries, waited) = run(|_| Err(io::Error::from_raw_os_error(32)));
        assert_eq!(result.unwrap_err().raw_os_error(), Some(32));
        assert_eq!((tries, waited), (9, Duration::from_millis(1275)));
    }

    #[test]
    fn an_error_that_waiting_cannot_cure_is_returned_at_once() {
        for error in [
            io::Error::from_raw_os_error(2),
            io::Error::from(io::ErrorKind::StorageFull),
        ] {
            let kind = error.kind();
            let error = std::cell::Cell::new(Some(error));
            let (result, tries, waited) = run(|_| Err(error.take().unwrap()));
            assert_eq!(result.unwrap_err().kind(), kind);
            assert_eq!((tries, waited), (1, Duration::ZERO));
        }
    }

    #[test]
    fn only_the_codes_of_a_held_file_are_busy() {
        let busy: Vec<i32> = (0..200)
            .filter(|code| windows_says_busy(Some(*code)))
            .collect();
        assert_eq!(busy, [5, 32, 33]);
        assert!(!windows_says_busy(None));
    }

    #[test]
    fn a_read_waits_for_another_program_and_not_for_a_permission() {
        assert!(windows_says_unreadable_now(Some(32)));
        assert!(windows_says_unreadable_now(Some(33)));
        assert!(!windows_says_unreadable_now(Some(5)));
        assert!(!windows_says_unreadable_now(None));
    }
}
