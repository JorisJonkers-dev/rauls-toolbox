// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-tools
//! The contract of a document that another program writes: a schema for each version, kept as a copy under
//! `schemas/pinned/<producer>/` with a hash file. A document has an integer `schema_version`. A [`Contract`] accepts
//! its current version and the one before it, and refuses a newer one with a reason.

use serde_json::Value;
use std::fmt;

/// Why a document was not accepted under a contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractError {
    /// The document is of a newer schema version than the contract's current one.
    Newer {
        /// The contract name.
        contract: String,
        /// The version found.
        found: u32,
        /// The contract's current version.
        current: u32,
    },
    /// The document is older than the previous version, which is the oldest still accepted.
    TooOld {
        /// The contract name.
        contract: String,
        /// The version found.
        found: u32,
        /// The oldest version accepted.
        oldest: u32,
    },
    /// The document has no usable `schema_version`.
    NoVersion {
        /// The contract name.
        contract: String,
    },
    /// The document names a different contract than the one it was read as.
    WrongName {
        /// The contract name asked for.
        expected: String,
        /// The `contract` the document carries.
        found: String,
    },
    /// The document does not validate against the snapshot of its version.
    Invalid {
        /// The contract name.
        contract: String,
        /// The version it was checked against.
        version: u32,
        /// The first validation error, with the place in the document.
        first_error: String,
    },
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContractError::Newer {
                contract,
                found,
                current,
            } => write!(
                f,
                "{contract}: the tool speaks schema {found}, which is newer than this nvmod reads \
                 (schema {current}); update nvmod or pin an older tool"
            ),
            ContractError::TooOld {
                contract,
                found,
                oldest,
            } => write!(
                f,
                "{contract}: the tool speaks schema {found}, which is older than the oldest this nvmod reads \
                 (schema {oldest}); pin a newer tool"
            ),
            ContractError::NoVersion { contract } => {
                write!(f, "{contract}: the document has no integer schema_version")
            }
            ContractError::WrongName { expected, found } => write!(
                f,
                "{expected}: the document says it is `{found}`, not `{expected}`"
            ),
            ContractError::Invalid {
                contract,
                version,
                first_error,
            } => write!(
                f,
                "{contract}: the document does not match schema {version}: {first_error}"
            ),
        }
    }
}

impl std::error::Error for ContractError {}

/// A contract: the schema snapshots of its versions.
pub struct Contract {
    name: String,
    versions: Vec<(u32, jsonschema::Validator)>,
}

impl fmt::Debug for Contract {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Contract")
            .field("name", &self.name)
            .field("versions", &self.versions())
            .finish_non_exhaustive()
    }
}

impl Contract {
    /// Build a contract from the texts of its schemas, `(version, schema text)`.
    ///
    /// # Errors
    /// A reason, when a schema is not JSON, is not a valid JSON Schema, or no schema was given.
    pub fn new(name: &str, schemas: &[(u32, &str)]) -> Result<Contract, String> {
        if schemas.is_empty() {
            return Err(format!("{name}: a contract needs at least one schema"));
        }
        let mut versions = Vec::new();
        for (version, text) in schemas {
            let value: Value = serde_json::from_str(text)
                .map_err(|e| format!("{name} v{version}: the schema is not JSON: {e}"))?;
            let validator = jsonschema::validator_for(&value)
                .map_err(|e| format!("{name} v{version}: the schema is not valid: {e}"))?;
            versions.push((*version, validator));
        }
        versions.sort_by_key(|(v, _)| *v);
        Ok(Contract {
            name: name.to_owned(),
            versions,
        })
    }

    /// The newest version this build knows.
    #[must_use]
    pub fn current(&self) -> u32 {
        self.versions.last().map_or(0, |(v, _)| *v)
    }

    /// The versions that are accepted: the current one and the one before it, when a snapshot of it exists.
    #[must_use]
    pub fn accepted(&self) -> Vec<u32> {
        let current = self.current();
        self.versions
            .iter()
            .map(|(v, _)| *v)
            .filter(|v| *v == current || *v + 1 == current)
            .collect()
    }

    /// Every version with a snapshot.
    #[must_use]
    pub fn versions(&self) -> Vec<u32> {
        self.versions.iter().map(|(v, _)| *v).collect()
    }

    /// Check `document` against its own schema version, and return that version. A document that names another
    /// contract is refused.
    ///
    /// # Errors
    /// See [`ContractError`]: a newer version is refused, a version older than the previous one is refused, and
    /// anything that does not validate is reported with its first error.
    pub fn check(&self, document: &Value) -> Result<u32, ContractError> {
        match document.get("contract") {
            Some(name) if name.as_str() != Some(&self.name) => Err(ContractError::WrongName {
                expected: self.name.clone(),
                found: name
                    .as_str()
                    .map_or_else(|| name.to_string(), str::to_owned),
            }),
            _ => self.check_version(document),
        }
    }

    fn check_version(&self, document: &Value) -> Result<u32, ContractError> {
        let found = document
            .get("schema_version")
            .and_then(Value::as_u64)
            .and_then(|version| u32::try_from(version).ok())
            .ok_or_else(|| ContractError::NoVersion {
                contract: self.name.clone(),
            })?;
        let current = self.current();
        if found > current {
            return Err(ContractError::Newer {
                contract: self.name.clone(),
                found,
                current,
            });
        }
        let Some((_, validator)) = self
            .versions
            .iter()
            .find(|(v, _)| *v == found && (*v == current || *v + 1 == current))
        else {
            return Err(ContractError::TooOld {
                contract: self.name.clone(),
                found,
                oldest: self.accepted().first().copied().unwrap_or(current),
            });
        };
        match validator.iter_errors(document).next() {
            None => Ok(found),
            Some(error) => Err(ContractError::Invalid {
                contract: self.name.clone(),
                version: found,
                first_error: format!("{error} (at `{}`)", error.instance_path()),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const V1: &str = r#"{"type":"object","required":["schema_version","a"],"properties":{"schema_version":{"const":1},"a":{"type":"string"}}}"#;
    const V2: &str = r#"{"type":"object","required":["schema_version","b"],"properties":{"schema_version":{"const":2},"b":{"type":"integer"}}}"#;

    fn two() -> Contract {
        Contract::new("demo", &[(1, V1), (2, V2)]).unwrap()
    }

    #[test]
    fn the_current_and_the_previous_version_are_accepted() {
        let c = two();
        assert_eq!(c.current(), 2);
        assert_eq!(c.accepted(), [1, 2]);
        assert_eq!(c.check(&json!({"schema_version":2,"b":1})), Ok(2));
        assert_eq!(c.check(&json!({"schema_version":1,"a":"x"})), Ok(1));
    }

    #[test]
    fn a_newer_version_is_refused_with_a_reason() {
        let why = two().check(&json!({"schema_version":3})).unwrap_err();
        assert!(matches!(
            why,
            ContractError::Newer {
                found: 3,
                current: 2,
                ..
            }
        ));
        let text = why.to_string();
        assert!(text.contains("demo") && text.contains("schema 3") && text.contains("newer"));
    }

    #[test]
    fn a_version_before_the_previous_one_is_refused() {
        let three = r#"{"type":"object","properties":{"schema_version":{"const":3}}}"#;
        let c = Contract::new("demo", &[(1, V1), (2, V2), (3, three)]).unwrap();
        assert_eq!(c.accepted(), [2, 3]);
        let why = c.check(&json!({"schema_version":1,"a":"x"})).unwrap_err();
        assert!(
            matches!(
                why,
                ContractError::TooOld {
                    found: 1,
                    oldest: 2,
                    ..
                }
            ),
            "{why}"
        );
    }

    #[test]
    fn an_invalid_document_reports_the_contract_and_the_first_error() {
        let why = two()
            .check(&json!({"schema_version":2,"b":"no"}))
            .unwrap_err();
        let text = why.to_string();
        assert!(
            text.contains("demo") && text.contains("schema 2") && text.contains("/b"),
            "{text}"
        );
    }

    #[test]
    fn a_document_without_a_version_or_with_another_name_is_refused() {
        let contract = Contract::new("demo", &[(1, V1)]).unwrap();
        for document in [
            json!({"a":"x"}),
            json!({"schema_version":"1"}),
            json!({"schema_version":-1}),
        ] {
            let why = contract.check(&document).unwrap_err();
            assert!(matches!(why, ContractError::NoVersion { .. }), "{document}");
        }
        let other = json!({"schema_version":1,"a":"x","contract":"another"});
        let why = contract.check(&other).unwrap_err().to_string();
        assert!(why.contains("`another`"), "{why}");
        let named = json!({"schema_version":1,"a":"x","contract":"demo","more":1});
        assert_eq!(contract.check(&named), Ok(1));
    }

    #[test]
    fn bad_schemas_are_rejected_when_the_contract_is_built() {
        assert!(Contract::new("demo", &[]).is_err());
        assert!(Contract::new("demo", &[(1, "{")]).is_err());
        assert!(Contract::new("demo", &[(1, r#"{"type":"nonsense"}"#)]).is_err());
    }
}
