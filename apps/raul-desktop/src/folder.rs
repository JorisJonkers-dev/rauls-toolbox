// SPDX-License-Identifier: GPL-3.0-only

//! The dialog of the system in which the player chooses a folder. The page gets the path of that one folder. Nothing here
//! reads what is in it, and nothing is said about it to the log.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::calls::Refused;

/// Whether the dialog is open. A page could open one after another, so there is one at a time.
#[derive(Debug, Default)]
pub struct Dialog(AtomicBool);

/// The dialog that is open now. Dropped, another one may open.
#[derive(Debug)]
pub struct Opened<'a>(&'a AtomicBool);

impl Drop for Opened<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Dialog {
    /// Says that the dialog opens. `is_there` is whether the system has one: a dialog that is not there could take the
    /// window with it, and what runs there.
    ///
    /// # Errors
    ///
    /// A refusal when there is none, and while one is open.
    pub fn open(&self, is_there: bool) -> Result<Opened<'_>, Refused> {
        if !is_there {
            return Err(Refused::unable(
                "the folder dialog of GTK is not installed on this computer",
            ));
        }
        if self.0.swap(true, Ordering::AcqRel) {
            return Err(Refused::unable(
                "a dialog to choose a folder is open already",
            ));
        }
        Ok(Opened(&self.0))
    }
}

/// The folder that was chosen as text for the page, or None when the player closed the dialog.
///
/// # Errors
///
/// A refusal when the path is not text: a page and a settings file cannot hold it as it is.
pub fn chosen(folder: Option<PathBuf>) -> Result<Option<String>, Refused> {
    let text = |folder: PathBuf| {
        folder.into_os_string().into_string().map_err(|name| {
            Refused::unable(format!(
                "the name `{}` has letters that Raul cannot keep",
                name.display()
            ))
        })
    };
    folder.map(text).transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_dialog_is_open_at_a_time() {
        let dialog = Dialog::default();
        let first = dialog.open(true).unwrap();
        let why = dialog.open(true).unwrap_err().message;
        assert!(why.contains("open already"), "{why}");
        drop(first);
        dialog.open(true).unwrap();
    }

    #[test]
    fn no_dialog_opens_where_the_system_has_none() {
        let dialog = Dialog::default();
        let why = dialog.open(false).unwrap_err().message;
        assert!(why.contains("not installed"), "{why}");
        dialog.open(true).unwrap();
    }

    #[test]
    fn the_page_gets_the_path_or_nothing() {
        let folder = PathBuf::from("made up").join("Spiele \u{fc}ber alles");
        let text = folder.to_str().unwrap().to_owned();
        assert_eq!(chosen(Some(folder)), Ok(Some(text)));
        assert_eq!(chosen(None), Ok(None));
    }

    #[cfg(unix)]
    #[test]
    fn a_path_that_is_no_text_is_refused_and_not_changed() {
        use std::os::unix::ffi::OsStringExt;
        let odd = std::ffi::OsString::from_vec(b"made up \xff".to_vec());
        let why = chosen(Some(odd.into())).unwrap_err().message;
        assert!(why.contains("cannot keep"), "{why}");
    }
}
