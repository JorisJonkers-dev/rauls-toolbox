// SPDX-License-Identifier: GPL-3.0-only
//! What is wrong with a name, a settings file or a list of trees. A block has [an error of its own](crate::block::BlockError).

use std::fmt;

/// A file of far land that is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The settings of a worldspace have another size than they can have.
    Settings(&'static str),
    /// A list of far trees or of their kinds that ends too soon or too late.
    Trees(&'static str),
    /// The name of a worldspace that cannot be a folder or a part of a file name.
    WorldName(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Settings(why) => write!(f, "not a LOD settings file: {why}"),
            Self::Trees(why) => write!(f, "not a list of far trees: {why}"),
            Self::WorldName(name) => {
                write!(f, "worldspace name {name:?} cannot be used in a path")
            }
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn every_error_says_which_file_and_what_is_wrong() {
        for (error, text) in [
            (
                Error::Settings("it is short"),
                "not a LOD settings file: it is short",
            ),
            (
                Error::Trees("it is short"),
                "not a list of far trees: it is short",
            ),
            (
                Error::WorldName("a/b".to_owned()),
                "worldspace name \"a/b\" cannot be used in a path",
            ),
        ] {
            assert_eq!(error.to_string(), text);
        }
    }
}
