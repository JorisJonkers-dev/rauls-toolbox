// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

/// Asset operation types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetOpType {
    /// Copy file from source BSA/location
    Copy = 0,
    /// New file from MPI package
    New = 1,
    /// Apply binary patch (.xd3)
    Patch = 2,
    /// OggEnc2 audio conversion (resample OGG)
    OggEnc2 = 4,
    /// Audio encoding/format conversion
    AudioEnc = 5,
}

impl AssetOpType {
    pub fn from_int(value: i32) -> Option<Self> {
        match value {
            0 => Some(AssetOpType::Copy),
            1 => Some(AssetOpType::New),
            2 => Some(AssetOpType::Patch),
            4 => Some(AssetOpType::OggEnc2),
            5 => Some(AssetOpType::AudioEnc),
            _ => None,
        }
    }
}

/// Represents an installation asset operation
/// Asset format: [Tags, OpType, Params, Status, SourceLoc, TargetLoc, SourcePath, TargetPath?]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    /// Position in the manifest's asset list; the resume journal records finished assets by it.
    #[serde(default)]
    pub index: usize,
    /// Tag bitmask (FO3=1, FNV=2, TTW=512, etc.)
    pub tags: i32,
    /// Operation type: 0=Copy, 1=New, 2=Patch, 4=OggEnc2, 5=AudioEnc
    pub op_type: i32,
    /// Operation parameters (e.g., "-f:24000 -q:5" for audio encoding)
    pub params: String,
    /// Status flags
    pub status: i32,
    /// Source location index (into Locations array)
    pub source_loc: i32,
    /// Target location index (into Locations array)
    pub target_loc: i32,
    /// Source file path (relative to source location)
    pub source_path: String,
    /// Target file path (relative to target location), optional
    pub target_path: Option<String>,
}

impl Asset {
    /// Read an asset from its JSON array. A text that is `null` is empty, and a tag mask or a status that is `null` is
    /// zero.
    ///
    /// # Errors
    /// The array is too short, or a field holds another kind of value than it should or a number that does not fit.
    /// The operation and the two locations may not be `null` either: the operation 0 is a copy and the location 0 is a
    /// real one. Only a new file may leave its source location out, because the package holds the file.
    pub fn from_json_array(array: &[Value]) -> anyhow::Result<Self> {
        if array.len() < 7 {
            anyhow::bail!("Invalid asset array length: {}", array.len());
        }
        let text = |at: usize, what: &str| text(&array[at], what).map(Option::unwrap_or_default);
        let needed = |at: usize, what: &str| {
            anyhow::ensure!(!array[at].is_null(), "its {what} is null");
            whole_number(&array[at], what)
        };
        let op_type = needed(1, "operation")?;
        let source_loc = if AssetOpType::from_int(op_type) == Some(AssetOpType::New) {
            whole_number(&array[4], "source location")?
        } else {
            needed(4, "source location")?
        };
        Ok(Asset {
            index: 0,
            tags: whole_number(&array[0], "tag mask")?,
            op_type,
            params: text(2, "parameters")?,
            status: whole_number(&array[3], "status")?,
            source_loc,
            target_loc: needed(5, "target location")?,
            source_path: text(6, "source path")?,
            // Some assets have seven elements only.
            target_path: match array.get(7) {
                Some(value) => self::text(value, "target path")?,
                None => None,
            },
        })
    }

    /// Get the effective target path (target_path or source_path if not specified)
    pub fn effective_target_path(&self) -> &str {
        self.target_path.as_deref().unwrap_or(&self.source_path)
    }

    /// Get the operation type as enum
    pub fn op_type_enum(&self) -> Option<AssetOpType> {
        AssetOpType::from_int(self.op_type)
    }
}

fn whole_number(value: &Value, what: &str) -> anyhow::Result<i32> {
    if value.is_null() {
        return Ok(0);
    }
    value
        .as_i64()
        .and_then(|number| i32::try_from(number).ok())
        .ok_or_else(|| {
            anyhow::anyhow!("its {what} is {value}, which is not a whole number that fits")
        })
}

fn text(value: &Value, what: &str) -> anyhow::Result<Option<String>> {
    match value {
        Value::Null => Ok(None),
        Value::String(text) => Ok(Some(text.clone())),
        other => anyhow::bail!("its {what} is {other}, which is not text"),
    }
}

impl fmt::Display for Asset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[Op{}] {} -> {}",
            self.op_type,
            self.source_path,
            self.effective_target_path()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn parse(array: &Value) -> anyhow::Result<Asset> {
        Asset::from_json_array(array.as_array().unwrap())
    }

    #[test]
    fn each_field_comes_from_its_place_in_the_array() {
        let a = parse(&json!([512, 5, "-q:5", 1, 3, 4, "a.wav", "b.ogg"])).unwrap();
        assert_eq!((a.tags, a.op_type, a.status), (512, 5, 1));
        assert_eq!((a.source_loc, a.target_loc), (3, 4));
        assert_eq!(
            (a.params.as_str(), a.source_path.as_str()),
            ("-q:5", "a.wav")
        );
        assert_eq!(a.effective_target_path(), "b.ogg");
        assert_eq!(a.op_type_enum(), Some(AssetOpType::AudioEnc));
        assert_eq!(a.to_string(), "[Op5] a.wav -> b.ogg");
    }

    #[test]
    fn a_missing_or_null_target_path_means_the_source_path() {
        for array in [
            json!([0, 0, "", 0, 0, 1, "a.txt"]),
            json!([0, 0, null, 0, 0, 1, "a.txt", null]),
        ] {
            let a = parse(&array).unwrap();
            assert_eq!((a.params.as_str(), a.target_path.as_deref()), ("", None));
            assert_eq!(a.effective_target_path(), "a.txt");
        }
    }

    #[test]
    fn a_field_of_another_kind_is_refused_and_does_not_become_zero() {
        let whole = json!([0, 0, "", 0, 0, 1, "a.txt", "b.txt"]);
        assert!(parse(&whole).is_ok());
        for (at, value, field) in [
            (0, json!("x"), "tag mask"),
            (1, json!("0"), "operation"),
            (1, json!(1.5), "operation"),
            (1, json!(null), "operation"),
            (4, json!(null), "source location"),
            (5, json!(null), "target location"),
            (2, json!(5), "parameters"),
            (3, json!([]), "status"),
            (4, json!("2"), "source location"),
            // As a 32-bit number this would be location 0.
            (4, json!(4_294_967_296_i64), "source location"),
            (5, json!(true), "target location"),
            (6, json!(7), "source path"),
            (7, json!(7), "target path"),
        ] {
            let mut array = whole.clone();
            array[at] = value.clone();
            let error = parse(&array).unwrap_err().to_string();
            assert!(
                error.contains(field) && error.contains(&value.to_string()),
                "{error}"
            );
        }
        assert!(parse(&json!([0, 0, "", 0, 0, 1])).is_err());
        let new = parse(&json!([null, 1, null, null, null, 1, "a.txt"])).unwrap();
        assert_eq!((new.tags, new.status, new.target_loc), (0, 0, 1));
    }

    #[test]
    fn an_operation_that_is_not_known_has_no_name() {
        let known: Vec<i32> = (-1..8)
            .filter(|n| AssetOpType::from_int(*n).is_some())
            .collect();
        assert_eq!(known, [0, 1, 2, 4, 5]);
    }
}
