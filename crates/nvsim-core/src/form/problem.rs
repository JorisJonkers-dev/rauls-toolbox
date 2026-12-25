// SPDX-License-Identifier: GPL-3.0-only

//! Why a record gives no form, in words for a player.

use std::fmt;
use std::io;

use nvdata_esm::container::{ContainerError, signature_text};
use nvdata_records::decode::DecodeError;
use nvdata_records::table::BodyError;
use nvdata_resolve::{Error, FormKey, PluginKey};

use super::FormKind;

/// Something in a plugin that gives no form. Every other form is in the table all the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormProblem {
    /// The plugin whose version of the record counts.
    pub plugin: PluginKey,
    /// What is wrong.
    pub fault: FormFault,
}

/// What is wrong, and which records give no form because of it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormFault {
    /// The file of the plugin does not open.
    NotOpened {
        /// The kind of error.
        error: io::ErrorKind,
        /// How many records would have become a form.
        records: usize,
    },
    /// A record cannot be converted.
    Record {
        /// The kind of form it would have become.
        kind: FormKind,
        /// The record. It can belong to another plugin than the one whose version counts.
        record: FormKey,
        /// Whether another domain has its form of this record all the same.
        in_part: bool,
        /// Why not.
        error: FormError,
    },
    /// More records of this plugin that cannot be converted and are not told one by one.
    More {
        /// How many.
        records: usize,
    },
}

/// Why a record cannot be converted.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormError {
    /// The body of the record cannot be read from the file.
    Body(BodyError),
    /// The body cannot be inflated or split into subrecords.
    Container(ContainerError),
    /// The record lacks a subrecord that the form needs.
    Missing {
        /// The subrecord.
        subrecord: [u8; 4],
    },
    /// The form reads a subrecord for which there is no layout. That is a fault in the code and not in the plugin.
    NoLayout {
        /// The subrecord.
        subrecord: [u8; 4],
    },
    /// The bytes of a subrecord do not fit its layout.
    Decode {
        /// The subrecord.
        subrecord: [u8; 4],
        /// What does not fit.
        error: DecodeError,
    },
    /// A subrecord names a form of a plugin that is not there.
    Reference {
        /// The subrecord.
        subrecord: [u8; 4],
        /// What is wrong with the id.
        error: Error,
    },
    /// A subrecord says something that this kind of form cannot be.
    Value {
        /// The subrecord.
        subrecord: [u8; 4],
        /// What is wrong, to go after the name of the subrecord.
        reason: String,
    },
}

impl fmt::Display for FormProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.plugin, self.fault)
    }
}

impl fmt::Display for FormFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotOpened { error, records } => write!(
                f,
                "the file does not open ({error}); records left out because of it: {records}"
            ),
            Self::Record {
                kind,
                record,
                in_part,
                error,
            } => {
                let in_part = if *in_part { " in part" } else { "" };
                write!(f, "{kind} {record} is left out{in_part}: {error}")
            }
            Self::More { records } => {
                write!(f, "{records} more records are left out or left out in part")
            }
        }
    }
}

impl fmt::Display for FormError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Body(error) => error.fmt(f),
            Self::Container(error) => error.fmt(f),
            Self::Missing { subrecord } => {
                write!(f, "it has no {}", signature_text(subrecord))
            }
            Self::NoLayout { subrecord } => {
                write!(f, "there is no layout for {}", signature_text(subrecord))
            }
            Self::Decode { subrecord, error } => {
                write!(
                    f,
                    "{} does not fit its layout: {error}",
                    signature_text(subrecord)
                )
            }
            Self::Reference { subrecord, error } => {
                write!(f, "{}: {error}", signature_text(subrecord))
            }
            Self::Value { subrecord, reason } => {
                write!(f, "{} {reason}", signature_text(subrecord))
            }
        }
    }
}

impl std::error::Error for FormError {}
