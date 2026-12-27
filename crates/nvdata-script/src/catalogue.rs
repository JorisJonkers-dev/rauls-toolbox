// SPDX-License-Identifier: GPL-3.0-only

//! Every row together, and the rules that hold across rows.

use std::collections::BTreeMap;
use std::fmt;

use crate::row::{
    BlockEvent, Encoding, Function, Group, Param, ParseError, Source, ValueType, is_id, parse_group,
};
use crate::{GROUP_FILES, SYNTHETIC_OPCODES_FROM};

/// Where a row stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The group.
    pub group: String,
    /// The line of its file on which the row begins, counted from 1.
    pub line: usize,
}

impl Place {
    fn of(function: &Function) -> Self {
        Self {
            group: function.group.clone(),
            line: function.line,
        }
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "catalogue/{}.toml: line {}", self.group, self.line)
    }
}

/// A rule a catalogue breaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// Two rows have the same name, or one row has it twice, compared without regard to case.
    DuplicateName {
        /// The name, in lower case.
        name: String,
        /// The rows that have it.
        places: Vec<Place>,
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
        /// The row that has it.
        place: Place,
    },
    /// A parameter has the type `nothing`, has a kind of form without being a form, or is required after an optional
    /// one. Or `on` names a parameter that cannot stand for what the function is called on.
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
    /// A row of the game or of an extender has an opcode and no evidence for it, or made-up evidence.
    OpcodeWithoutSource {
        /// The row's name.
        name: String,
    },
    /// A row names evidence for an opcode that it does not have.
    OpcodeSourceWithoutOpcode {
        /// The row's name.
        name: String,
    },
    /// A row says since when it has a body, and has none.
    SinceWithoutBody {
        /// The row's name.
        name: String,
    },
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateName { name, places } => match &places[..] {
                [place, others @ ..] if others.iter().all(|other| other == place) => {
                    write!(
                        f,
                        "{place}: the row has the name `{name}` twice: leave it out once"
                    )
                }
                _ => {
                    let places: Vec<String> = places.iter().map(ToString::to_string).collect();
                    write!(
                        f,
                        "the name `{name}` is in more than one row ({}): leave it with one of them. When they are \
                         one function, write one row with several `origins`",
                        places.join(", ")
                    )
                }
            },
            Self::DuplicateOpcode { opcode, names } => {
                write!(f, "opcode {opcode:#06x} is used by {}", names.join(", "))
            }
            Self::BadName { name, place } => write!(
                f,
                "{place}: `{name}` is not a name: use letters, digits and `_`"
            ),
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
            Self::OpcodeWithoutSource { name } => write!(
                f,
                "`{name}` has an opcode and no `opcode_source`: name the page or the observation \
                 that states the number, or leave the opcode out"
            ),
            Self::OpcodeSourceWithoutOpcode { name } => {
                write!(f, "`{name}` has an `opcode_source` and no opcode")
            }
            Self::SinceWithoutBody { name } => write!(
                f,
                "`{name}` says `since` and has no body: leave it out until the row says `built = true`"
            ),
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

    /// The row that scripts call by this name: one of its names, compared without regard to case.
    #[must_use]
    pub fn by_name(&self, name: &str) -> Option<&Function> {
        self.functions().find(|function| function.is_called(name))
    }

    /// The row with this opcode. A row without an opcode is never found this way.
    #[must_use]
    pub fn by_opcode(&self, opcode: u32) -> Option<&Function> {
        self.functions()
            .find(|function| function.opcode == Some(opcode))
    }

    /// Every rule the catalogue breaks. An empty list means it is valid.
    #[must_use]
    pub fn problems(&self) -> Vec<Problem> {
        let mut problems = Vec::new();
        let mut names: BTreeMap<String, Vec<Place>> = BTreeMap::new();
        let mut opcodes: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        let mut blocks: BTreeMap<u16, usize> = BTreeMap::new();
        let is_name = |text: &str| is_id(text) && !text.contains('-');
        for group in &self.groups {
            if !is_id(&group.origin) {
                problems.push(Problem::BadOrigin {
                    group: group.name.clone(),
                });
            }
            for function in &group.functions {
                // An alias is a name like any other: it must be a name, and no other row may use it.
                for name in function.names() {
                    names
                        .entry(name.to_ascii_lowercase())
                        .or_default()
                        .push(Place::of(function));
                    if !is_name(name) {
                        problems.push(Problem::BadName {
                            name: name.to_owned(),
                            place: Place::of(function),
                        });
                    }
                }
                if let Some(reason) = param_problem(function) {
                    problems.push(Problem::BadParams {
                        name: function.name.clone(),
                        reason,
                    });
                }
                problems.extend(opcode_problems(function));
                if function.since.is_some() && !function.built {
                    problems.push(Problem::SinceWithoutBody {
                        name: function.name.clone(),
                    });
                }
                if let Some(opcode) = function.opcode {
                    opcodes
                        .entry(opcode)
                        .or_default()
                        .push(function.name.clone());
                }
            }
        }
        for group in &self.groups {
            for event in &group.blocks {
                *blocks.entry(event.code).or_default() += 1;
                if !is_name(&event.name) {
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
                .filter(|(_, places)| places.len() > 1)
                .map(|(name, places)| Problem::DuplicateName { name, places }),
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

/// The rules of one row's opcode. A row without one breaks none of them, unless it names evidence for it.
fn opcode_problems(function: &Function) -> Vec<Problem> {
    let name = || function.name.clone();
    let Some(opcode) = function.opcode else {
        return function
            .opcode_source
            .iter()
            .map(|_| Problem::OpcodeSourceWithoutOpcode { name: name() })
            .collect();
    };
    let mut problems = Vec::new();
    if opcode > u32::from(u16::MAX) {
        problems.push(Problem::OpcodeTooWide {
            name: name(),
            opcode,
        });
    }
    let synthetic = function.source == Source::Synthetic;
    if synthetic != (opcode >= SYNTHETIC_OPCODES_FROM) {
        problems.push(Problem::OpcodeRange {
            name: name(),
            opcode,
        });
    }
    // A made-up row has a made-up number. A real row says who states its number, and that is never "nobody".
    let stated = matches!(&function.opcode_source, Some(source) if *source != Source::Synthetic);
    if !synthetic && !stated {
        problems.push(Problem::OpcodeWithoutSource { name: name() });
    }
    problems
}

fn param_problem(function: &Function) -> Option<&'static str> {
    if function
        .params
        .iter()
        .any(|param| param.ty == ValueType::Nothing)
    {
        return Some("a parameter cannot have the type `nothing`");
    }
    let mut params = function.params.iter();
    if params.any(|param| param.kind.is_some() && param.ty != ValueType::Form) {
        return Some("only a parameter of the type `form` has a `kind`");
    }
    let block = function.params_of_the_block().count();
    if block < function.params.len() {
        if !function.has_format_vars() {
            return Some("a parameter is `in_trailer`, and the trailer has no `format_vars`");
        }
        let mut last = function.params[block..].iter();
        if !last.all(|param| param.optional && param.encoding == Encoding::InTrailer) {
            return Some(
                "a parameter that is `in_trailer` may be left out and stands behind all others",
            );
        }
    }
    if let Some(instead) = function.on.as_ref().and_then(|on| on.or.as_ref()) {
        let mut params = function.params.iter();
        let stands =
            |param: &Param| param.name == *instead && param.ty == ValueType::Form && param.optional;
        if !params.any(stands) {
            return Some("`or` names no form among the parameters that may be left out");
        }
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

    /// A row of an extender, as the pages give it: no opcode and no body.
    fn real(name: &str, extra: &str) -> String {
        format!(
            "[[function]]\nname = \"{name}\"\nreturns = \"int\"\nsource = \"https://docs.example.org/{name}\"\nsummary = \"Made up.\"\n{extra}\n"
        )
    }

    fn place(group: &str, line: usize) -> Place {
        let group = group.to_owned();
        Place { group, line }
    }

    const OPCODE_SOURCE: &str = "opcode_source = \"observation:made-up-opcodes\"";

    fn row(name: &str, opcode: u32, extra: &str) -> String {
        format!(
            "[[function]]\nname = \"{name}\"\nopcode = {opcode}\nreturns = \"int\"\nsource = \"synthetic\"\nsummary = \"Made up.\"\n{extra}\n"
        )
    }

    #[test]
    fn a_valid_catalogue_has_no_problems_and_finds_rows_by_name_and_opcode() {
        let catalogue = Catalogue::from_groups(vec![group("one", &row("MadeUp", 0xFF10, ""))]);
        assert_eq!(catalogue.problems(), []);
        assert_eq!(
            catalogue.by_name("madeup").map(|f| f.opcode),
            Some(Some(0xFF10))
        );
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
                places: vec![place("one", 2), place("two", 2)],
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
            &row("Other", 0xFF20, OPCODE_SOURCE)
                .replace("synthetic", "https://docs.example.org/Other"),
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
    fn a_value_among_those_of_a_message_stands_last_and_needs_the_trailer() {
        let value = "{ name = \"value\", type = \"float\", encoding = \"in_trailer\"";
        let form = "{ name = \"message\", type = \"form\", optional = true }";
        let trailer = "trailer = [\"format_vars\", \"int32\"]";
        for (params, trailer, is_sound) in [
            (
                format!("{form}, {value}, optional = true }}"),
                trailer,
                true,
            ),
            (format!("{form}, {value}, optional = true }}"), "", false),
            (format!("{form}, {value} }}"), trailer, false),
            (
                format!("{value}, optional = true }}, {form}"),
                trailer,
                false,
            ),
        ] {
            let extra = format!("params = [{params}]\n{trailer}");
            let catalogue = Catalogue::from_groups(vec![group("one", &row("A", 0xFF10, &extra))]);
            assert_eq!(catalogue.problems().is_empty(), is_sound, "{extra}");
            let row = catalogue.by_name("a").expect("a row");
            assert_eq!(row.has_format_vars(), !trailer.is_empty());
            assert_eq!(row.params_of_the_block().count(), 1);
        }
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
            &row("Wide", 0x1_0000, OPCODE_SOURCE)
                .replace("synthetic", "https://docs.example.org/Wide"),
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
    fn rows_without_an_opcode_break_no_rule_and_are_not_found_by_opcode() {
        let rows = format!("{}{}", real("First", ""), real("Second", ""));
        let catalogue = Catalogue::from_groups(vec![group("one", &rows)]);
        // Two rows without a number do not share a number.
        assert_eq!(catalogue.problems(), []);
        assert_eq!(catalogue.by_name("second").map(|f| f.opcode), Some(None));
        for opcode in [0, 0x1234, 0xFF10, u32::MAX] {
            assert_eq!(catalogue.by_opcode(opcode), None);
        }
    }

    #[test]
    fn the_opcode_of_a_real_row_needs_evidence_of_its_own() {
        let none = real("NoEvidence", "opcode = 0x1234");
        let made_up = real(
            "MadeUpEvidence",
            "opcode = 0x1235\nopcode_source = \"synthetic\"",
        );
        let stated = real("Stated", &format!("opcode = 0x1236\n{OPCODE_SOURCE}"));
        let only_source = real("OnlySource", OPCODE_SOURCE);
        let rows = format!("{none}{made_up}{stated}{only_source}");
        let problems = Catalogue::from_groups(vec![group("one", &rows)]).problems();
        assert_eq!(
            problems,
            [
                Problem::OpcodeWithoutSource {
                    name: "NoEvidence".to_owned()
                },
                Problem::OpcodeWithoutSource {
                    name: "MadeUpEvidence".to_owned()
                },
                Problem::OpcodeSourceWithoutOpcode {
                    name: "OnlySource".to_owned()
                },
            ]
        );
        for problem in &problems {
            assert!(problem.to_string().contains("opcode"), "{problem}");
        }
        // A made-up row has a made-up number and needs no evidence for it.
        assert_eq!(
            Catalogue::from_groups(vec![group("two", &row("MadeUp", 0xFF10, ""))]).problems(),
            []
        );
    }

    #[test]
    fn a_row_is_found_by_its_alias_and_an_alias_is_a_name_like_any_other() {
        let rows = format!(
            "{}{}",
            real("MadeUpCount", "alias = \"muc\""),
            real("Other", "")
        );
        let catalogue = Catalogue::from_groups(vec![group("one", &rows)]);
        assert_eq!(catalogue.problems(), []);
        assert_eq!(
            catalogue.by_name("MUC").map(|f| f.name.as_str()),
            Some("MadeUpCount")
        );
        // The alias of one row may not be the name or the alias of another, in any case.
        let clash = format!(
            "{}{}{}",
            real("MadeUpCount", "alias = \"Other\""),
            real("OTHER", ""),
            real("Third", "alias = \"not a name\"")
        );
        let problems = Catalogue::from_groups(vec![group("one", &clash)]).problems();
        assert_eq!(
            problems,
            [
                Problem::BadName {
                    name: "not a name".to_owned(),
                    place: place("one", 14),
                },
                Problem::DuplicateName {
                    name: "other".to_owned(),
                    places: vec![place("one", 2), place("one", 8)],
                },
            ]
        );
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

    /// What is wrong with the one row that has these keys.
    fn reasons(extra: &str) -> Vec<Problem> {
        Catalogue::from_groups(vec![group("one", &row("MadeUp", 0xFF10, extra))]).problems()
    }

    #[test]
    fn only_a_form_that_may_be_left_out_stands_for_what_a_function_is_called_on() {
        let with = |param: &str| {
            reasons(&format!(
                "on = {{ kind = \"actor\", or = \"who\" }}\nparams = [{param}]"
            ))
        };
        let right = "{ name = \"who\", type = \"form\", optional = true }";
        assert_eq!(with(right), []);
        for wrong in [
            "",
            "{ name = \"whom\", type = \"form\", optional = true }",
            "{ name = \"who\", type = \"int\", optional = true }",
            "{ name = \"who\", type = \"form\" }",
        ] {
            let reason = "`or` names no form among the parameters that may be left out";
            let name = "MadeUp".to_owned();
            assert_eq!(
                with(wrong),
                [Problem::BadParams { name, reason }],
                "{wrong}"
            );
        }
    }

    #[test]
    fn a_number_has_no_kind_of_form() {
        let kind = |ty: &str| {
            reasons(&format!(
                "params = [{{ name = \"sky\", type = \"{ty}\", kind = \"weather\" }}]"
            ))
        };
        assert_eq!(kind("form"), []);
        let problems = kind("int");
        assert!(
            matches!(&problems[..], [Problem::BadParams { reason, .. }] if reason.contains("has a `kind`")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_row_without_a_body_has_it_since_no_version() {
        assert_eq!(reasons("built = true\nsince = 1"), []);
        let problems = reasons("since = 1");
        let name = "MadeUp".to_owned();
        assert_eq!(problems, [Problem::SinceWithoutBody { name }]);
        assert!(problems[0].to_string().contains("built = true"));
    }

    #[test]
    fn every_row_with_a_body_says_since_which_version_of_the_table() {
        let catalogue = Catalogue::builtin().expect("every group file reads");
        let rows = catalogue.functions();
        let real: Vec<_> = rows.filter(|row| row.source != Source::Synthetic).collect();
        let since = real.iter().filter_map(|row| row.since);
        let newest = since.max().expect("a row with a body");
        for row in real {
            assert!(
                !row.built || row.since.is_some(),
                "{}: `{}` has a body and no `since`: write the version after {newest} there",
                Place::of(row),
                row.name
            );
        }
    }
}
