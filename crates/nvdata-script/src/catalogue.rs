// SPDX-License-Identifier: GPL-3.0-only

//! Every row together, and the rules that hold across rows.

use std::collections::BTreeMap;
use std::fmt;

use crate::row::{BlockEvent, Function, Group, ParseError, Source, ValueType, parse_group};
use crate::{GROUP_FILES, SYNTHETIC_OPCODES_FROM};

/// A rule a catalogue breaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// Two rows have the same name, compared without regard to case.
    DuplicateName {
        /// The name, in lower case.
        name: String,
        /// The groups that hold it.
        groups: Vec<String>,
    },
    /// Two rows have the same opcode.
    DuplicateOpcode {
        /// The opcode.
        opcode: u32,
        /// The names of the rows that use it.
        names: Vec<String>,
    },
    /// A name is empty or holds a character other than a letter, a digit or `_`.
    BadName {
        /// The name.
        name: String,
        /// The group that holds it.
        group: String,
    },
    /// A parameter has the type `nothing`, or a required parameter follows an optional one.
    BadParams {
        /// The row's name.
        name: String,
        /// What is wrong.
        reason: &'static str,
    },
    /// A synthetic row uses an opcode outside the example range, or a real row uses one inside.
    OpcodeRange {
        /// The row's name.
        name: String,
        /// The opcode.
        opcode: u32,
    },
    /// The origin of a group is empty or not an id.
    BadOrigin {
        /// The group.
        group: String,
    },
    /// A row has an opcode that does not fit the 16 bits of a compiled statement, and is not an extender row
    /// called by name.
    OpcodeTooWide {
        /// The row's name.
        name: String,
        /// The opcode.
        opcode: u32,
    },
    /// Two block events have the same event code.
    DuplicateBlock {
        /// The event code.
        code: u16,
    },
    /// A block event has an empty name or one with a character other than a letter, a digit or `_`.
    BadBlockName {
        /// The event code.
        code: u16,
    },
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateName { name, groups } => {
                write!(
                    f,
                    "the name `{name}` is in more than one row ({})",
                    groups.join(", ")
                )
            }
            Self::DuplicateOpcode { opcode, names } => {
                write!(f, "opcode {opcode:#06x} is used by {}", names.join(", "))
            }
            Self::BadName { name, group } => write!(f, "`{name}` in {group} is not a name"),
            Self::BadParams { name, reason } => write!(f, "`{name}`: {reason}"),
            Self::OpcodeRange { name, opcode } => write!(
                f,
                "`{name}`: opcode {opcode:#06x} is on the wrong side of the example range, \
                 which starts at {SYNTHETIC_OPCODES_FROM:#06x}"
            ),
            Self::BadOrigin { group } => write!(f, "{group}: the origin is not an id"),
            Self::OpcodeTooWide { name, opcode } => {
                write!(f, "`{name}`: opcode {opcode:#x} does not fit 16 bits")
            }
            Self::DuplicateBlock { code } => write!(f, "block event {code:#06x} is in two rows"),
            Self::BadBlockName { code } => {
                write!(f, "block event {code:#06x} has no usable name")
            }
        }
    }
}

/// Every row of every group.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalogue {
    groups: Vec<Group>,
}

impl Catalogue {
    /// The catalogue built into this crate: every file of `catalogue/`.
    ///
    /// # Errors
    ///
    /// Returns the first group file that cannot be read.
    pub fn builtin() -> Result<Self, ParseError> {
        let groups = GROUP_FILES
            .iter()
            .map(|(name, text)| parse_group(name, text))
            .collect::<Result<_, _>>()?;
        Ok(Self { groups })
    }

    /// A catalogue of the given groups, for tests and tools.
    #[must_use]
    pub fn from_groups(groups: Vec<Group>) -> Self {
        Self { groups }
    }

    /// The groups, in file-name order.
    #[must_use]
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// Every row, group by group.
    pub fn functions(&self) -> impl Iterator<Item = &Function> {
        self.groups.iter().flat_map(|group| group.functions.iter())
    }

    /// Every block event, group by group.
    pub fn blocks(&self) -> impl Iterator<Item = &BlockEvent> {
        self.groups.iter().flat_map(|group| group.blocks.iter())
    }

    /// The row with this name, compared without regard to case.
    #[must_use]
    pub fn by_name(&self, name: &str) -> Option<&Function> {
        self.functions()
            .find(|function| function.name.eq_ignore_ascii_case(name))
    }

    /// The row with this opcode.
    #[must_use]
    pub fn by_opcode(&self, opcode: u32) -> Option<&Function> {
        self.functions().find(|function| function.opcode == opcode)
    }

    /// Every rule the catalogue breaks. An empty list means it is valid.
    #[must_use]
    pub fn problems(&self) -> Vec<Problem> {
        let mut problems = Vec::new();
        let mut names: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut opcodes: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        let mut blocks: BTreeMap<u16, usize> = BTreeMap::new();
        let is_id = |text: &str, extra: char| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == extra)
        };
        for group in &self.groups {
            if !is_id(&group.origin, '-') {
                problems.push(Problem::BadOrigin {
                    group: group.name.clone(),
                });
            }
            for function in &group.functions {
                names
                    .entry(function.name.to_ascii_lowercase())
                    .or_default()
                    .push(group.name.clone());
                opcodes
                    .entry(function.opcode)
                    .or_default()
                    .push(function.name.clone());
                if !is_id(&function.name, '_') {
                    problems.push(Problem::BadName {
                        name: function.name.clone(),
                        group: group.name.clone(),
                    });
                }
                if let Some(reason) = param_problem(function) {
                    problems.push(Problem::BadParams {
                        name: function.name.clone(),
                        reason,
                    });
                }
                if function.opcode > u32::from(u16::MAX) {
                    problems.push(Problem::OpcodeTooWide {
                        name: function.name.clone(),
                        opcode: function.opcode,
                    });
                }
                let synthetic = function.source == Source::Synthetic;
                if synthetic != (function.opcode >= SYNTHETIC_OPCODES_FROM) {
                    problems.push(Problem::OpcodeRange {
                        name: function.name.clone(),
                        opcode: function.opcode,
                    });
                }
            }
        }
        for group in &self.groups {
            for event in &group.blocks {
                *blocks.entry(event.code).or_default() += 1;
                if !is_id(&event.name, '_') {
                    problems.push(Problem::BadBlockName { code: event.code });
                }
            }
        }
        problems.extend(
            blocks
                .into_iter()
                .filter(|(_, count)| *count > 1)
                .map(|(code, _)| Problem::DuplicateBlock { code }),
        );
        problems.extend(
            names
                .into_iter()
                .filter(|(_, groups)| groups.len() > 1)
                .map(|(name, groups)| Problem::DuplicateName { name, groups }),
        );
        problems.extend(
            opcodes
                .into_iter()
                .filter(|(_, names)| names.len() > 1)
                .map(|(opcode, names)| Problem::DuplicateOpcode { opcode, names }),
        );
        problems
    }
}

fn param_problem(function: &Function) -> Option<&'static str> {
    if function
        .params
        .iter()
        .any(|param| param.ty == ValueType::Nothing)
    {
        return Some("a parameter cannot have the type `nothing`");
    }
    let first_optional = function.params.iter().position(|param| param.optional);
    let last_required = function.params.iter().rposition(|param| !param.optional);
    match (first_optional, last_required) {
        (Some(optional), Some(required)) if optional < required => {
            Some("a required parameter follows an optional one")
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(name: &str, rows: &str) -> Group {
        parse_group(name, &format!("origin = \"example\"\n{rows}")).expect("a group")
    }

    fn row(name: &str, opcode: u32, extra: &str) -> String {
        format!(
            "[[function]]\nname = \"{name}\"\nopcode = {opcode}\nreturns = \"int\"\nsource = \"synthetic\"\nsummary = \"Made up.\"\n{extra}\n"
        )
    }

    #[test]
    fn a_valid_catalogue_has_no_problems_and_finds_rows_by_name_and_opcode() {
        let catalogue = Catalogue::from_groups(vec![group("one", &row("MadeUp", 0xFF10, ""))]);
        assert_eq!(catalogue.problems(), []);
        assert_eq!(catalogue.by_name("madeup").map(|f| f.opcode), Some(0xFF10));
        assert_eq!(
            catalogue.by_opcode(0xFF10).map(|f| f.name.as_str()),
            Some("MadeUp")
        );
        assert_eq!(catalogue.by_name("Other"), None);
    }

    #[test]
    fn names_that_differ_only_in_case_are_duplicates_across_groups() {
        let catalogue = Catalogue::from_groups(vec![
            group("one", &row("MadeUp", 0xFF10, "")),
            group("two", &row("MADEUP", 0xFF11, "")),
        ]);
        assert_eq!(
            catalogue.problems(),
            [Problem::DuplicateName {
                name: "madeup".to_owned(),
                groups: vec!["one".to_owned(), "two".to_owned()],
            }]
        );
    }

    #[test]
    fn two_rows_with_one_opcode_are_reported() {
        let rows = format!("{}{}", row("First", 0xFF10, ""), row("Second", 0xFF10, ""));
        let problems = Catalogue::from_groups(vec![group("one", &rows)]).problems();
        assert!(matches!(
            &problems[..],
            [Problem::DuplicateOpcode { opcode: 0xFF10, .. }]
        ));
    }

    #[test]
    fn a_synthetic_row_must_use_the_example_range_and_a_real_row_must_not() {
        let synthetic_low = group("one", &row("MadeUp", 0x0010, ""));
        let real_high = group(
            "two",
            &row("Other", 0xFF20, "").replace("synthetic", "https://docs.example.org/Other"),
        );
        let problems = Catalogue::from_groups(vec![synthetic_low, real_high]).problems();
        assert_eq!(problems.len(), 2);
        assert!(
            problems
                .iter()
                .all(|p| matches!(p, Problem::OpcodeRange { .. }))
        );
    }

    #[test]
    fn bad_names_and_bad_parameter_lists_are_reported() {
        let bad_name = group("one", &row("Made Up", 0xFF10, ""));
        let nothing = group(
            "two",
            &row(
                "A",
                0xFF11,
                "params = [{ name = \"x\", type = \"nothing\" }]",
            ),
        );
        let order = group(
            "three",
            &row(
                "B",
                0xFF12,
                "params = [{ name = \"x\", type = \"int\", optional = true }, { name = \"y\", type = \"int\" }]",
            ),
        );
        let problems = Catalogue::from_groups(vec![bad_name, nothing, order]).problems();
        assert_eq!(problems.len(), 3, "{problems:?}");
    }

    #[test]
    fn a_bad_origin_is_reported() {
        let group = parse_group("one", "origin = \"not an id\"\n").expect("a group");
        assert_eq!(
            Catalogue::from_groups(vec![group]).problems(),
            [Problem::BadOrigin {
                group: "one".to_owned()
            }]
        );
    }

    #[test]
    fn a_wide_opcode_a_repeated_event_and_a_bad_event_name_are_reported() {
        let wide = group(
            "one",
            &row("Wide", 0x1_0000, "").replace("synthetic", "https://docs.example.org/Wide"),
        );
        let events = parse_group(
            "two",
            "origin = \"example\"\n[[block]]\ncode = 1\nname = \"A\"\nsource = \"synthetic\"\n[[block]]\ncode = 1\nname = \"B C\"\nsource = \"synthetic\"\n",
        )
        .expect("a group");
        let problems = Catalogue::from_groups(vec![wide, events]).problems();
        assert!(problems.contains(&Problem::OpcodeTooWide {
            name: "Wide".to_owned(),
            opcode: 0x1_0000
        }));
        assert!(problems.contains(&Problem::DuplicateBlock { code: 1 }));
        assert!(problems.contains(&Problem::BadBlockName { code: 1 }));
        for problem in &problems {
            assert_ne!(problem.to_string(), "");
        }
    }

    #[test]
    fn block_events_are_listed_across_groups() {
        let events = parse_group(
            "two",
            "origin = \"example\"\n[[block]]\ncode = 4\nname = \"A\"\nsource = \"synthetic\"\n",
        )
        .expect("a group");
        let catalogue = Catalogue::from_groups(vec![events]);
        assert_eq!(catalogue.blocks().map(|b| b.code).collect::<Vec<_>>(), [4]);
        assert_eq!(catalogue.problems(), []);
    }
}
