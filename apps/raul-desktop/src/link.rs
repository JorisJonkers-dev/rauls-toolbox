// SPDX-License-Identifier: GPL-3.0-only

//! Where a page may lead: to itself, or to the browser of the player. The window never shows a page from outside.

use std::process::Stdio;

use nvbase_process::CommandLine;

/// The pages that are built into the program, as the web views of the systems name them.
const OWN: [&str; 2] = ["tauri://localhost/", "http://tauri.localhost/"];

/// What to do with an address that a page leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lead {
    /// It is the page of the window itself.
    Own,
    /// It is a page of the web: the browser of the player opens it with this command line.
    Browser(CommandLine),
    /// Nothing opens it.
    Nowhere,
}

/// What to do with `address`, as the web view gives it: a whole address, normalised, so it holds no spaces and no control
/// characters and begins with its scheme.
#[must_use]
pub fn lead(address: &str) -> Lead {
    let own = &OWN[usize::from(cfg!(windows))];
    if address.starts_with(own) {
        return Lead::Own;
    }
    let is_web = ["https://", "http://"]
        .iter()
        .any(|scheme| address.starts_with(scheme));
    // Two checks for an opener that reads its argument as something else than an address.
    if !is_web || address.contains(|c: char| c.is_control() || c.is_whitespace() || c == '"') {
        return Lead::Nowhere;
    }
    Lead::Browser(
        if cfg!(windows) {
            CommandLine::new("rundll32").arg("url.dll,FileProtocolHandler")
        } else if cfg!(target_os = "macos") {
            CommandLine::new("open")
        } else {
            CommandLine::new("xdg-open")
        }
        .arg(address),
    )
}

/// Opens the browser and does not wait for it: when none was open, it may stay as long as the player reads.
///
/// # Errors
///
/// Fails when the program that opens addresses is not there.
pub fn open(browser: &CommandLine) -> std::io::Result<()> {
    let mut command = browser.to_command();
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // So that a signal to the window does not reach the browser.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = command.spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_page_of_the_window_opens_in_it() {
        let own = OWN[usize::from(cfg!(windows))];
        assert_eq!(lead(own), Lead::Own);
        assert_eq!(lead(&format!("{own}index.html#x")), Lead::Own);
        for other in [
            "tauri://localhost.example/",
            "tauri://other/",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "data:text/html,x",
            "about:blank",
            "steam://run/1",
            "https:/one-slash",
            "",
        ] {
            assert_eq!(lead(other), Lead::Nowhere, "{other}");
        }
    }

    #[test]
    fn a_page_of_the_web_goes_to_the_browser_as_one_argument() {
        for address in ["https://example.org/a?b=c&d#e", "http://localhost.example/"] {
            let Lead::Browser(line) = lead(address) else {
                panic!("{address}");
            };
            let command = line.to_command();
            assert_eq!(command.get_args().last().unwrap(), address);
        }
        assert_eq!(lead("https://example.org/a b"), Lead::Nowhere);
        assert_eq!(lead("https://example.org/\"&calc"), Lead::Nowhere);
    }

    #[test]
    fn a_browser_that_is_not_there_is_a_fault_that_can_be_told() {
        assert!(open(&CommandLine::new("no-such-browser-here")).is_err());
    }
}
