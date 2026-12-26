// SPDX-License-Identifier: GPL-3.0-only

//! What can be wrong with a manifest.

use std::fmt;

use nvdata_script::ValueType;
use nvsim_core::Permission;
use nvsim_moddata::DataProblem;

use super::{MOST_MANIFEST_BYTES, MOST_NAME, SCHEMA_VERSION};
use crate::text::{MOST_SHOWN, list, shown};

/// A rule a manifest breaks. As text it is fit to be shown, whatever the manifest holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestProblem {
    /// The text is longer than [`MOST_MANIFEST_BYTES`].
    TooLong,
    /// The text is not a manifest.
    Unreadable {
        /// The line, counted from 1.
        line: Option<usize>,
        /// What is wrong there.
        message: String,
    },
    /// The manifest has the format before this one, or states none. These are the changes that it
    /// needs.
    OldFormat(Vec<String>),
    /// The manifest has a later format.
    NewerFormat(i64),
    /// This is not the id of a mod.
    BadId(String),
    /// The name is empty, too long, or holds what cannot be shown.
    BadName(String),
    /// The version of the mod is not one like `1.0.0`.
    BadVersion(String),
    /// The licence is not on the list of GPL-3.0-compatible licences.
    License(String),
    /// The program is not a plain file name.
    BadProgram(String),
    /// The manifest does not say for which interface the program was built.
    NoInterface,
    /// The version that is wanted of a package or a mod is not one like `1.2`.
    BadWanted {
        /// The package or the mod.
        of: String,
        /// What is written.
        wanted: String,
    },
    /// There is no such permission.
    BadPermission(String),
    /// Something is listed twice.
    Twice {
        /// What it is.
        what: &'static str,
        /// Its name.
        name: String,
    },
    /// The scope is neither `all` nor a form.
    BadScope {
        /// An event or a projection.
        what: &'static str,
        /// Its kind.
        kind: String,
        /// What is written.
        scope: String,
    },
    /// A function has a name that scripts cannot write.
    BadFunctionName(String),
    /// A function takes or returns something for which its version of the interface has no value.
    BadFunctionType {
        /// The function.
        function: String,
        /// The type.
        ty: ValueType,
    },
    /// The data that the mod declares breaks a rule.
    BadData(DataProblem),
    /// The mod declares data and does not ask for the permission to keep it.
    DataNotAllowed,
    /// The mod asks for this permission for its data and declares none.
    NoData(Permission),
}

impl ManifestProblem {
    pub(super) const fn twice(what: &'static str, name: String) -> Self {
        Self::Twice { what, name }
    }
}

impl fmt::Display for ManifestProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong => write!(f, "the manifest is longer than {MOST_MANIFEST_BYTES} bytes"),
            Self::Unreadable { line, message } => {
                f.write_str("the manifest cannot be read: ")?;
                if let Some(line) = line {
                    write!(f, "line {line}: ")?;
                }
                f.write_str(&shown(message))
            }
            Self::OldFormat(changes) => write!(
                f,
                "the manifest has an older format, and its author has to change it: {}",
                list(changes)
            ),
            Self::NewerFormat(version) => write!(
                f,
                "the manifest has format {version}; this engine reads format {SCHEMA_VERSION} and \
                 has to be updated"
            ),
            Self::BadId(id) => write!(
                f,
                "`{}` is not a mod id: it has 1 to {MOST_NAME} lower case letters, digits and `-`",
                shown(id)
            ),
            Self::BadName(name) => write!(
                f,
                "`{}` is not a name to show: it has 1 to {MOST_SHOWN} characters on one line",
                shown(name)
            ),
            Self::BadVersion(version) => {
                write!(f, "`{}` is not a version like `1.0.0`", shown(version))
            }
            Self::License(license) => write!(
                f,
                "the licence `{}` is not known to be compatible with GPL-3.0; code mods must be",
                shown(license)
            ),
            Self::BadProgram(program) => {
                write!(f, "`{}` is not a plain file name", shown(program))
            }
            Self::NoInterface => f.write_str(
                "the manifest does not say in `[requires]` for which interface the mod was built",
            ),
            Self::BadWanted { of, wanted } => write!(
                f,
                "`{}` is not a version of `{}` like `1.2`, which means 1.2 or newer up to the next \
                 one that breaks",
                shown(wanted),
                shown(of)
            ),
            Self::BadPermission(permission) => write!(
                f,
                "a code mod cannot have a permission `{}`",
                shown(permission)
            ),
            Self::Twice { what, name } => {
                write!(f, "the {what} `{}` is listed twice", shown(name))
            }
            Self::BadScope { what, kind, scope } => write!(
                f,
                "the scope `{}` of the {what} `{}` is neither `all` nor a form like \
                 `Plugin.esp:000801`",
                shown(scope),
                shown(kind)
            ),
            Self::BadFunctionName(name) => write!(
                f,
                "`{}` is not a name of a function: it has 1 to {MOST_NAME} letters, digits and `_`, \
                 and starts with a letter",
                shown(name)
            ),
            Self::BadFunctionType { function, ty } => write!(
                f,
                "the function `{}` has a value of the type {ty:?}, which no mod for its version of the interface \
                 can have",
                shown(function)
            ),
            Self::BadData(problem) => write!(f, "`[data]` cannot be used: {problem}"),
            Self::DataNotAllowed => write!(
                f,
                "`[data]` needs the permission `{}`, which `permissions` does not list",
                nvsim_moddata::WRITE
            ),
            Self::NoData(permission) => write!(
                f,
                "the permission `{permission}` is for the data of the mod, and the manifest has no \
                 `[data]`"
            ),
        }
    }
}
