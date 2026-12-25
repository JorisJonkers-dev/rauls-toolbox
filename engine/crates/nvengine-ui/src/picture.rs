// SPDX-License-Identifier: GPL-3.0-only

//! The picture of a screen as a table: where it stands and how its parts look.
//!
//! The function of a screen says what is there, and its table says how. So a picture changes in one place, and
//! nothing of what a screen does changes with it.

use crate::model::UiModel;
use crate::value::Value;

/// A value of a part in the table.
#[derive(Debug, Clone, Copy)]
pub enum Is {
    /// One of the words that the value knows.
    Word(&'static str),
    /// It is so.
    Yes,
}

/// For each group of parts its values. The group is the first word in the name of a part, so `answer` stands for all
/// answers.
pub type Picture = [(&'static str, &'static [(&'static str, Is)])];

impl UiModel {
    /// The menu with the picture of this table.
    #[must_use]
    pub(crate) fn drawn_by(mut self, picture: &Picture) -> Self {
        for node in &mut self.nodes {
            let group = node.id.as_str().split(' ').next();
            let lines = picture.iter().filter(|(name, _)| Some(*name) == group);
            for (name, is) in lines.flat_map(|(_, values)| *values) {
                let value: Value = match is {
                    Is::Word(word) => (*word).into(),
                    Is::Yes => true.into(),
                };
                node.kind.values.set(name, value);
            }
        }
        self
    }
}
