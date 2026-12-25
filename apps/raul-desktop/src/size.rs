// SPDX-License-Identifier: GPL-3.0-only

//! How large the window was. Where it stood is not kept: a system may not say it, and the screen may be gone.

use std::path::Path;

use nvbase_files::{Atomic, OsFs, WriteError};
use serde::{Deserialize, Serialize};

/// The least that the pages fit into, in points of the screen.
pub const LEAST: (u32, u32) = (800, 560);
/// More than any screen has. What is larger was not written by a window.
const MOST: u32 = 16_384;

/// The size of the window, in points of the screen, so that it is the same on a screen with another scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    /// Its width when it is not maximised.
    pub width: u32,
    /// Its height when it is not maximised.
    pub height: u32,
    /// Whether it fills the screen.
    pub maximized: bool,
}

impl Default for Size {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 800,
            maximized: false,
        }
    }
}

impl Size {
    /// The size in `file`, or the usual one when there is none that can be used.
    #[must_use]
    pub fn read(file: &Path) -> Self {
        std::fs::read_to_string(file)
            .ok()
            .and_then(|text| serde_json::from_str::<Self>(&text).ok())
            .map_or_default(|size| Self {
                width: size.width.clamp(LEAST.0, MOST),
                height: size.height.clamp(LEAST.1, MOST),
                ..size
            })
    }

    /// Keeps it in `file`.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn write(self, file: &Path) -> Result<(), WriteError> {
        let text = serde_json::json!(self).to_string();
        Atomic::new()
            .unsynced()
            .skip_unchanged()
            .write(&OsFs, file, text.as_bytes())
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_kept_and_one_that_no_window_had_is_not_used() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("window").join("size.json");
        assert_eq!(Size::read(&file), Size::default());
        let size = Size {
            width: 1000,
            height: 700,
            maximized: true,
        };
        size.write(&file).unwrap();
        assert_eq!(Size::read(&file), size);
        std::fs::write(
            &file,
            r#"{"width":1,"height":4000000000,"maximized":false}"#,
        )
        .unwrap();
        let read = Size::read(&file);
        assert_eq!((read.width, read.height), (LEAST.0, MOST));
        for broken in [
            "",
            "{}",
            "[1]",
            r#"{"width":-1,"height":2,"maximized":false}"#,
        ] {
            std::fs::write(&file, broken).unwrap();
            assert_eq!(Size::read(&file), Size::default(), "{broken}");
        }
    }
}
