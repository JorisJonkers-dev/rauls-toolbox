// SPDX-License-Identifier: GPL-3.0-only

//! One condition, as a plugin says it.

use nvdata_records::decode::decode_type;
use nvdata_records::schema::{Prim, TypeDef};
use nvdata_records::{Schema, Value};
use nvdata_resolve::FormId;
use nvsim_core::{FormError, FormRecord};

/// The marks in the first byte: `[documented]`, claim C5.
const OR_NEXT: u64 = 1;
const ON_TARGET: u64 = 2;
const IS_GLOBAL: u64 = 4;
/// The comparison is in the top three bits: `[hypothesis]`, claim C4, with the request `dialogue-condition-byte`.
const COMPARISON: u64 = 32;

/// How the result of the function, which stands on the left, is compared: claim C2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    /// The same number. Nearly the same does not count, because no page says how near is near enough.
    Equal,
    /// Another number.
    NotEqual,
    /// Greater.
    Greater,
    /// Greater or the same.
    GreaterOrEqual,
    /// Less.
    Less,
    /// Less or the same.
    LessOrEqual,
}

impl Comparison {
    const ALL: [Self; 6] = [
        Self::Equal,
        Self::NotEqual,
        Self::Greater,
        Self::GreaterOrEqual,
        Self::Less,
        Self::LessOrEqual,
    ];

    /// Whether it holds for these two.
    #[must_use]
    #[allow(clippy::float_cmp)]
    pub fn holds(self, result: f32, value: f32) -> bool {
        match self {
            Self::Equal => result == value,
            Self::NotEqual => result != value,
            Self::Greater => result > value,
            Self::GreaterOrEqual => result >= value,
            Self::Less => result < value,
            Self::LessOrEqual => result <= value,
        }
    }
}

/// What the result is compared with: claim C1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operand {
    /// This number.
    Number(f32),
    /// What this global variable holds at that moment.
    Global(FormId),
}

/// A parameter of the function. Only the function knows whether it is a number or a form, so both are here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Parameter {
    /// The four bytes as a number.
    pub raw: u32,
    /// The form that they name in the masters of the plugin, when they name one that can be there.
    pub form: Option<FormId>,
}

/// On whom the function runs: claim C6.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum On {
    /// Whom the list is about, such as the one who speaks.
    Subject,
    /// The other one, such as the player in a conversation.
    Target,
    /// This reference, or nobody when the condition names none.
    Reference(Option<FormId>),
    /// Whom the subject fights.
    CombatTarget,
    /// What the subject is linked to.
    LinkedReference,
}

/// One question with the answer that it needs.
#[derive(Debug, Clone, PartialEq)]
pub struct Condition {
    /// The number of the function.
    pub function: u16,
    /// What it is given.
    pub parameters: [Parameter; 2],
    /// On whom it runs.
    pub on: On,
    /// How its result is compared.
    pub comparison: Comparison,
    /// With what.
    pub value: Operand,
    /// Whether this one or the next has to hold, and not both.
    pub or_next: bool,
}

impl Condition {
    /// The name of the subrecord that holds one.
    pub const SUBRECORD: [u8; 4] = *b"CTDA";

    /// Every condition of a record whose conditions are one list, in the order of the record.
    ///
    /// # Errors
    ///
    /// As [`Condition::read`].
    pub fn all(record: &FormRecord<'_>) -> Result<Vec<Self>, FormError> {
        let own = record.subrecords().iter();
        own.filter(|subrecord| subrecord.sig == Self::SUBRECORD)
            .map(|subrecord| Self::read(record, &record.decode(subrecord)?))
            .collect()
    }

    /// Reads one condition from the value of its subrecord.
    ///
    /// # Errors
    ///
    /// Returns [`FormError::Value`] for a comparison or somebody to ask that no page knows, and
    /// [`FormError::Reference`] when it names a global or a reference of a plugin that is not there. What it says cannot
    /// be told then, so the record is left out and not played wrong.
    pub fn read(record: &FormRecord<'_>, value: &Value) -> Result<Self, FormError> {
        let number = |name| match value.field(name) {
            Some(Value::Unsigned(number)) => *number,
            _ => 0,
        };
        // The layout says that each of these has 32 bits.
        let raw = |name| u32::try_from(number(name)).unwrap_or_default();
        let form = |raw| record.form_id(Self::SUBRECORD, &as_form_id(raw)?);
        let marks = number("type");
        let comparison = usize::try_from(marks / COMPARISON).unwrap_or_default();
        let comparison = Comparison::ALL.get(comparison);
        let compared_with = raw("comparison_value_raw");
        let value = if marks & IS_GLOBAL == 0 {
            Operand::Number(f32::from_bits(compared_with))
        } else {
            let global = form(compared_with)?;
            Operand::Global(global.ok_or_else(|| wrong("compares with a global and names none"))?)
        };
        // When the mark for the target is set and the field names somebody else, the field counts. No page says it.
        let on = match number("run_on") {
            0 if marks & ON_TARGET != 0 => On::Target,
            0 => On::Subject,
            1 => On::Target,
            2 => On::Reference(form(raw("reference_raw"))?),
            3 => On::CombatTarget,
            4 => On::LinkedReference,
            other => return Err(wrong(&format!("runs on number {other}, which is nobody"))),
        };
        let parameter = |name| {
            let raw = raw(name);
            // A parameter that is a number can look like a form of a plugin that is not there.
            let form = form(raw).ok().flatten();
            Parameter { raw, form }
        };
        Ok(Self {
            function: u16::try_from(number("function")).unwrap_or_default(),
            parameters: [parameter("parameter1_raw"), parameter("parameter2_raw")],
            on,
            comparison: *comparison.ok_or_else(|| wrong("has a comparison that no page knows"))?,
            value,
            or_next: marks & OR_NEXT != 0,
        })
    }
}

/// Lets the reader of records read 32 bits as a form id. The layout of a condition cannot say which of its fields are one,
/// because that depends on its marks and on its function.
fn as_form_id(raw: u32) -> Result<Value, FormError> {
    let form_id = TypeDef::Prim(Prim::FormId);
    let read = decode_type(&Schema::new(), &form_id, &raw.to_le_bytes(), None);
    let subrecord = Condition::SUBRECORD;
    read.map(|(value, _)| value)
        .map_err(|error| FormError::Decode { subrecord, error })
}

fn wrong(reason: &str) -> FormError {
    FormError::Value {
        subrecord: Condition::SUBRECORD,
        reason: reason.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::{Form, FormKind, FormKinds, FormProblem, FormTable};
    use nvsim_testkit::{Plugins, id, schema};

    /// A record that is nothing but its conditions.
    #[derive(Debug, PartialEq)]
    struct List(Vec<Condition>);

    impl Form for List {
        const KIND: FormKind = FormKind::new(*b"INFO");

        fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
            Condition::all(record).map(Self)
        }
    }

    fn bytes(marks: u8, value: u32, function: u16, parameters: [u32; 2], on: &[u32]) -> Vec<u8> {
        let mut bytes = u32::from(marks).to_le_bytes().to_vec();
        bytes.extend(value.to_le_bytes());
        bytes.extend(u32::from(function).to_le_bytes());
        let rest = parameters.iter().chain(on);
        bytes.extend(rest.flat_map(|number| number.to_le_bytes()));
        bytes
    }

    fn read(conditions: &[Vec<u8>]) -> Result<Vec<Condition>, Vec<FormProblem>> {
        let record = RecordSpec::new(b"INFO", 0x10);
        let record = conditions
            .iter()
            .fold(record, |it, one| it.sub(b"CTDA", one));
        let plugins = Plugins::new(&[("Base.esm", &[], &[record])]);
        let mut kinds = FormKinds::new();
        kinds.add::<List>();
        let (order, records) = (plugins.order(), plugins.records());
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, order, records, schema(), open).expect("one form");
        let list = table.get::<List>(id(0, 0x10));
        list.map(|list| list.0.clone()).ok_or(problems)
    }

    #[test]
    fn a_condition_says_whom_it_asks_what_and_what_the_answer_has_to_be() {
        let half = 0.5_f32.to_bits();
        let read = read(&[
            bytes(0x41, half, 9, [0x30, 7], &[2, 0x31]),
            bytes(0x04, 0x32, 10, [0, 0], &[]),
            bytes(0xA2, half, 11, [0, 0], &[0, 0]),
            bytes(0x80, half, 11, [0x0500_0001, 0], &[4, 0]),
        ])
        .unwrap();
        let parameter = |raw| Parameter {
            raw,
            form: Some(id(0, raw)),
        };
        let first = Condition {
            function: 9,
            parameters: [parameter(0x30), parameter(7)],
            on: On::Reference(Some(id(0, 0x31))),
            comparison: Comparison::Greater,
            value: Operand::Number(0.5),
            or_next: true,
        };
        assert_eq!(read[0], first);
        assert_eq!(read[1].value, Operand::Global(id(0, 0x32)));
        // A short condition, such as those of older files, asks the subject.
        assert_eq!((read[1].on, read[1].or_next), (On::Subject, false));
        assert_eq!(read[2].on, On::Target, "by the mark in the first byte");
        assert_eq!(read[2].comparison, Comparison::LessOrEqual);
        assert_eq!(read[3].on, On::LinkedReference);
        assert_eq!(read[3].comparison, Comparison::Less);
        // A number that would be a form of a plugin that is not there is still a number.
        let number = Parameter {
            raw: 0x0500_0001,
            form: None,
        };
        assert_eq!(read[3].parameters[0], number);
    }

    #[test]
    fn a_condition_that_nobody_can_read_leaves_its_record_out_with_the_reason() {
        for (damaged, told) in [
            (bytes(0xC0, 0, 1, [0, 0], &[]), "a comparison that no page"),
            (bytes(0, 0, 1, [0, 0], &[5]), "runs on number 5"),
            (bytes(4, 0, 1, [0, 0], &[]), "compares with a global"),
            (bytes(4, 0x0500_0001, 1, [0, 0], &[]), "CTDA"),
            (vec![0; 7], "CTDA"),
        ] {
            let problems = read(&[bytes(0, 0, 1, [0, 0], &[]), damaged]).unwrap_err();
            assert_eq!(problems.len(), 1);
            let problem = problems[0].to_string();
            assert!(problem.contains(told), "{problem}");
        }
    }

    #[test]
    fn the_result_of_the_function_is_on_the_left() {
        let holds = |result, value| Comparison::ALL.map(|it| it.holds(result, value));
        assert_eq!(holds(1.0, 2.0), [false, true, false, false, true, true]);
        assert_eq!(holds(2.0, 2.0), [true, false, false, true, false, true]);
        assert_eq!(holds(3.0, 2.0), [false, true, true, true, false, false]);
        // A result that is no number is only another one.
        let nothing = holds(f32::NAN, 2.0);
        assert_eq!(nothing, [false, true, false, false, false, false]);
    }
}
