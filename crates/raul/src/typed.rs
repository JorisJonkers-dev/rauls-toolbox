// SPDX-License-Identifier: GPL-3.0-only

//! What the player types at the terminal while a command runs.

use std::io::{BufRead as _, ErrorKind, IsTerminal as _, Read as _};

use raul_jobs::Typing;

/// The most bytes of one line. No password and no address is that long.
const MOST: u64 = 64 * 1024;

/// The standard input of this program.
#[derive(Debug)]
pub struct Terminal;

impl Typing for Terminal {
    fn line(&self, hidden: bool) -> Option<String> {
        let input = std::io::stdin();
        if hidden && input.is_terminal() {
            return match rpassword::read_password() {
                Ok(line) => Some(line),
                Err(error) => {
                    // While nothing is shown, the terminal gives Ctrl-C as a letter and not as a signal.
                    if error.kind() == ErrorKind::Interrupted {
                        nvbase_jobs::cancel::request();
                    }
                    None
                }
            };
        }
        let mut line = String::new();
        let read = input.lock().take(MOST).read_line(&mut line).ok()?;
        (read > 0).then_some(line)
    }
}
