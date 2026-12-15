// SPDX-License-Identifier: GPL-3.0-only

//! Generators for the text of load order files.
//!
//! The layout written here is documented in `nvdata-loadorder`, which reads it.

/// Builds the text of `plugins.txt` and `loadorder.txt` for one made-up list of plugins.
#[derive(Debug, Clone, Default)]
pub struct LoadOrderFiles {
    comments: Vec<String>,
    plugins: Vec<(String, bool)>,
}

impl LoadOrderFiles {
    /// A list with no plugins.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a comment line at the top of every file.
    #[must_use]
    pub fn comment(mut self, text: &str) -> Self {
        self.comments.push(text.to_owned());
        self
    }

    /// Adds a plugin at the end of the order.
    #[must_use]
    pub fn plugin(mut self, name: &str, active: bool) -> Self {
        self.plugins.push((name.to_owned(), active));
        self
    }

    fn text(&self, line_of: impl Fn(&str, bool) -> Option<String>) -> String {
        let mut text = String::new();
        for comment in &self.comments {
            text.push_str("# ");
            text.push_str(comment);
            text.push_str("\r\n");
        }
        if !self.comments.is_empty() {
            text.push_str("\r\n");
        }
        for (name, active) in &self.plugins {
            if let Some(line) = line_of(name, *active) {
                text.push_str(&line);
                text.push_str("\r\n");
            }
        }
        text
    }

    /// The text of `loadorder.txt`: every plugin, in order.
    #[must_use]
    pub fn loadorder_txt(&self) -> String {
        self.text(|name, _| Some(name.to_owned()))
    }

    /// The text of `plugins.txt` in the plain form: the active plugins only.
    #[must_use]
    pub fn plugins_txt_plain(&self) -> String {
        self.text(|name, active| active.then(|| name.to_owned()))
    }

    /// The text of `plugins.txt` in the starred form: every plugin, `*` before the active
    /// ones.
    #[must_use]
    pub fn plugins_txt_starred(&self) -> String {
        self.text(|name, active| {
            Some(if active {
                format!("*{name}")
            } else {
                name.to_owned()
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_files_differ_only_in_how_they_show_the_active_state() {
        let files = LoadOrderFiles::new()
            .comment("made up")
            .plugin("A.esm", true)
            .plugin("B.esp", false);
        assert_eq!(files.loadorder_txt(), "# made up\r\n\r\nA.esm\r\nB.esp\r\n");
        assert_eq!(files.plugins_txt_plain(), "# made up\r\n\r\nA.esm\r\n");
        assert_eq!(
            files.plugins_txt_starred(),
            "# made up\r\n\r\n*A.esm\r\nB.esp\r\n"
        );
    }
}
