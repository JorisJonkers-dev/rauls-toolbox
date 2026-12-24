// SPDX-License-Identifier: GPL-3.0-only

//! The function table.

use std::collections::BTreeMap;
use std::fmt;

use nvdata_script::{Catalogue, Function, ValueType};

use crate::host::Host;
use crate::value::Value;

/// The Rust function behind a row.
///
/// The table has already checked the number and the types of the arguments against the row.
pub type Body = fn(host: &mut dyn Host, args: &[Value]) -> Result<Value, CallError>;

/// Why a call did not return a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallError {
    /// No row has this name or opcode.
    UnknownFunction(String),
    /// The row exists and no body is bound to it.
    NoBody(String),
    /// A body is bound to the row, and the row does not say that it is built. The body does not run until the
    /// row says so.
    NotBuilt(String),
    /// The call passes too few or too many arguments.
    ArgumentCount {
        /// The function.
        function: String,
        /// The fewest and the most arguments the row allows.
        allowed: (usize, usize),
        /// The number passed.
        found: usize,
    },
    /// An argument has the wrong type.
    ArgumentType {
        /// The function.
        function: String,
        /// The parameter's name.
        param: String,
        /// The type the row states.
        expected: ValueType,
        /// The type passed.
        found: ValueType,
    },
    /// The body returned a value of another type than the row states.
    ReturnType {
        /// The function.
        function: String,
        /// The type the row states.
        expected: ValueType,
        /// The type returned.
        found: ValueType,
    },
    /// The body needs a part of the host that this host does not have.
    HostLacks(&'static str),
    /// The body refused the call.
    Failed(String),
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownFunction(name) => write!(f, "no function `{name}`"),
            Self::NoBody(name) => write!(f, "`{name}` has a row and no body"),
            Self::NotBuilt(name) => write!(
                f,
                "`{name}` has a body, and its row does not say `built = true`"
            ),
            Self::ArgumentCount {
                function,
                allowed,
                found,
            } => write!(
                f,
                "`{function}` takes {} to {} arguments, not {found}",
                allowed.0, allowed.1
            ),
            Self::ArgumentType {
                function,
                param,
                expected,
                found,
            } => write!(f, "`{function}`: `{param}` is {expected:?}, not {found:?}"),
            Self::ReturnType {
                function,
                expected,
                found,
            } => write!(
                f,
                "`{function}` returned {found:?}; its row says {expected:?}"
            ),
            Self::HostLacks(part) => write!(f, "this host has no {part}"),
            Self::Failed(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for CallError {}

/// A mismatch between rows and bodies.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum BindProblem {
    /// A row says it is built and has no body: scripts that call it would fail.
    RowWithoutBody(String),
    /// A body is bound to a row that does not say it is built. The row must say so, so that everything that
    /// reads the rows alone counts the function as built.
    BodyForUnbuiltRow(String),
    /// A body was registered under a name that no row has.
    BodyWithoutRow(String),
    /// Two bodies were registered under one name. The first one is kept.
    DuplicateBody(String),
}

impl fmt::Display for BindProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RowWithoutBody(name) => {
                write!(f, "`{name}` has a row that says `built` and no body")
            }
            Self::BodyForUnbuiltRow(name) => write!(
                f,
                "`{name}` has a body, and its row does not say `built = true`"
            ),
            Self::BodyWithoutRow(name) => {
                write!(f, "a body is registered as `{name}`, which no row names")
            }
            Self::DuplicateBody(name) => write!(f, "two bodies are registered as `{name}`"),
        }
    }
}

/// Rows joined to bodies.
#[derive(Debug, Clone)]
pub struct FunctionTable {
    catalogue: Catalogue,
    /// Lower-case name to body.
    bodies: BTreeMap<String, Body>,
    orphans: Vec<String>,
    duplicates: Vec<String>,
}

impl FunctionTable {
    /// A table over a catalogue, with no body bound yet.
    #[must_use]
    pub fn new(catalogue: Catalogue) -> Self {
        Self {
            catalogue,
            bodies: BTreeMap::new(),
            orphans: Vec::new(),
            duplicates: Vec::new(),
        }
    }

    /// The rows.
    #[must_use]
    pub fn catalogue(&self) -> &Catalogue {
        &self.catalogue
    }

    /// Binds a body to the row that scripts call by this name: its name or its alias, compared without regard
    /// to case.
    ///
    /// A name that no row has, and a second body for one row, are kept as problems and
    /// reported by [`FunctionTable::problems`]; registering never panics.
    pub fn register(&mut self, name: &str, body: Body) {
        let Some(key) = self.key(name) else {
            self.orphans.push(name.to_owned());
            return;
        };
        if let std::collections::btree_map::Entry::Vacant(slot) = self.bodies.entry(key) {
            slot.insert(body);
        } else {
            self.duplicates.push(name.to_owned());
        }
    }

    /// The key of the row that scripts call by this name: the row's own name in lower case.
    fn key(&self, name: &str) -> Option<String> {
        self.catalogue
            .by_name(name)
            .map(|row| row.name.to_ascii_lowercase())
    }

    /// Whether a body is bound to the row that scripts call by this name.
    #[must_use]
    pub fn has_body(&self, name: &str) -> bool {
        self.key(name)
            .is_some_and(|key| self.bodies.contains_key(&key))
    }

    /// Whether the function is built: its row says so and a body is bound to it. Neither alone is enough.
    #[must_use]
    pub fn is_built(&self, name: &str) -> bool {
        self.has_body(name) && self.catalogue.by_name(name).is_some_and(|row| row.built)
    }

    /// Every mismatch between rows and bodies, sorted. Call it after every crate has
    /// registered its bodies; an empty list means that every row that says it is built can run, and that no
    /// other row can.
    ///
    /// A row that does not say `built` and has no body is no problem: the function is documented and not built.
    #[must_use]
    pub fn problems(&self) -> Vec<BindProblem> {
        let mut problems: Vec<BindProblem> = self
            .catalogue
            .functions()
            .filter_map(|function| {
                let name = function.name.clone();
                match (function.built, self.has_body(&function.name)) {
                    (true, false) => Some(BindProblem::RowWithoutBody(name)),
                    (false, true) => Some(BindProblem::BodyForUnbuiltRow(name)),
                    (true, true) | (false, false) => None,
                }
            })
            .chain(
                self.orphans
                    .iter()
                    .cloned()
                    .map(BindProblem::BodyWithoutRow),
            )
            .chain(
                self.duplicates
                    .iter()
                    .cloned()
                    .map(BindProblem::DuplicateBody),
            )
            .collect();
        problems.sort();
        problems
    }

    /// Calls a function by name.
    ///
    /// # Errors
    ///
    /// Returns a [`CallError`] when the name is unknown, no body is bound, the arguments do not
    /// fit the row, the body fails, or the body returns another type than the row states.
    pub fn call(
        &self,
        host: &mut dyn Host,
        name: &str,
        args: &[Value],
    ) -> Result<Value, CallError> {
        let row = self
            .catalogue
            .by_name(name)
            .ok_or_else(|| CallError::UnknownFunction(name.to_owned()))?;
        self.call_row(host, row, args)
    }

    /// Calls a function by opcode, as compiled scripts do.
    ///
    /// # Errors
    ///
    /// As [`FunctionTable::call`].
    pub fn call_opcode(
        &self,
        host: &mut dyn Host,
        opcode: u32,
        args: &[Value],
    ) -> Result<Value, CallError> {
        let row = self
            .catalogue
            .by_opcode(opcode)
            .ok_or_else(|| CallError::UnknownFunction(format!("{opcode:#06x}")))?;
        self.call_row(host, row, args)
    }

    fn call_row(
        &self,
        host: &mut dyn Host,
        row: &Function,
        args: &[Value],
    ) -> Result<Value, CallError> {
        let body = self
            .bodies
            .get(&row.name.to_ascii_lowercase())
            .ok_or_else(|| CallError::NoBody(row.name.clone()))?;
        // The word of the row decides. A body for a row that does not say `built` is a bind problem, and until
        // it is solved the function is as little built as the page of functions says.
        if !row.built {
            return Err(CallError::NotBuilt(row.name.clone()));
        }
        let allowed = (row.required_params(), row.params.len());
        if args.len() < allowed.0 || args.len() > allowed.1 {
            return Err(CallError::ArgumentCount {
                function: row.name.clone(),
                allowed,
                found: args.len(),
            });
        }
        for (param, arg) in row.params.iter().zip(args) {
            if arg.ty() != param.ty {
                return Err(CallError::ArgumentType {
                    function: row.name.clone(),
                    param: param.name.clone(),
                    expected: param.ty,
                    found: arg.ty(),
                });
            }
        }
        let value = body(host, args)?;
        if value.ty() != row.returns {
            return Err(CallError::ReturnType {
                function: row.name.clone(),
                expected: row.returns,
                found: value.ty(),
            });
        }
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use nvdata_script::parse_group;

    use super::*;
    use crate::host::RecordingHost;

    const GROUP: &str = r#"
origin = "example"

[[function]]
name = "MadeUpDouble"
opcode = 0xFF40
returns = "int"
source = "synthetic"
summary = "Doubles a number."
alias = "mud"
built = true
params = [{ name = "n", type = "int" }, { name = "note", type = "text", optional = true }]

[[function]]
name = "MadeUpIdle"
opcode = 0xFF41
returns = "nothing"
source = "synthetic"
summary = "Does nothing."
built = true

[[function]]
name = "MadeUpLater"
returns = "nothing"
source = "synthetic"
summary = "A row that nobody built yet: it has no body and no opcode."
"#;

    fn double(host: &mut dyn Host, args: &[Value]) -> Result<Value, CallError> {
        host.log("double");
        let n = args[0].as_int().unwrap_or_default();
        n.checked_mul(2)
            .map(Value::Int)
            .ok_or_else(|| CallError::Failed("the number is too large".to_owned()))
    }

    #[expect(clippy::unnecessary_wraps, reason = "a body has the type `Body`")]
    fn wrong_type(_host: &mut dyn Host, _args: &[Value]) -> Result<Value, CallError> {
        Ok(Value::Int(1))
    }

    fn table() -> FunctionTable {
        let group = parse_group("made_up", GROUP).expect("a group");
        FunctionTable::new(Catalogue::from_groups(vec![group]))
    }

    #[test]
    fn a_bound_function_is_called_by_name_in_any_case_and_by_opcode() {
        let mut table = table();
        table.register("madeupdouble", double);
        let mut host = RecordingHost::default();
        assert_eq!(
            table.call(&mut host, "MADEUPDOUBLE", &[Value::Int(4)]),
            Ok(Value::Int(8))
        );
        assert_eq!(
            table.call_opcode(&mut host, 0xFF40, &[Value::Int(5)]),
            Ok(Value::Int(10))
        );
        assert_eq!(host.lines, ["double", "double"]);
    }

    #[test]
    fn a_row_without_a_body_is_reported_and_cannot_be_called() {
        let mut table = table();
        table.register("MadeUpDouble", double);
        assert_eq!(
            table.problems(),
            [BindProblem::RowWithoutBody("MadeUpIdle".to_owned())]
        );
        let mut host = RecordingHost::default();
        assert_eq!(
            table.call(&mut host, "MadeUpIdle", &[]),
            Err(CallError::NoBody("MadeUpIdle".to_owned()))
        );
    }

    #[test]
    fn a_row_that_is_not_built_is_no_problem_and_cannot_be_called() {
        let mut table = table();
        table.register("MadeUpDouble", double);
        table.register("MadeUpIdle", wrong_type);
        assert_eq!(table.problems(), []);
        assert!(!table.has_body("MadeUpLater"));
        assert!(!table.is_built("MadeUpLater"));
        assert!(table.is_built("MadeUpDouble"));
        let mut host = RecordingHost::default();
        assert_eq!(
            table.call(&mut host, "MadeUpLater", &[]),
            Err(CallError::NoBody("MadeUpLater".to_owned()))
        );
    }

    #[test]
    fn a_body_for_a_row_that_does_not_say_built_is_reported_and_does_not_count() {
        let mut table = table();
        table.register("MadeUpDouble", double);
        table.register("MadeUpIdle", wrong_type);
        table.register("MadeUpLater", wrong_type);
        assert_eq!(
            table.problems(),
            [BindProblem::BodyForUnbuiltRow("MadeUpLater".to_owned())]
        );
        // The body is there, and still the function is not built until its row says so.
        assert!(table.has_body("MadeUpLater"));
        assert!(!table.is_built("MadeUpLater"));
        // So the body does not run, and the error says what is missing.
        let error = table
            .call(&mut RecordingHost::default(), "MadeUpLater", &[])
            .expect_err("a row that is not built");
        assert_eq!(error, CallError::NotBuilt("MadeUpLater".to_owned()));
        assert!(error.to_string().contains("built = true"), "{error}");
        // A row that says built and has no body does not count either.
        assert!(!self::table().is_built("MadeUpDouble"));
        for problem in table.problems() {
            assert!(problem.to_string().contains("built"), "{problem}");
        }
    }

    #[test]
    fn a_call_by_opcode_passes_the_same_gate_as_a_call_by_name() {
        // A row with an opcode that does not say built: a compiled script must not run its body either.
        let group = parse_group(
            "made_up",
            r#"
origin = "example"

[[function]]
name = "MadeUpEarly"
opcode = 0xFF50
returns = "int"
source = "synthetic"
summary = "A body arrived before the row said built."
"#,
        )
        .expect("a group");
        let mut table = FunctionTable::new(Catalogue::from_groups(vec![group]));
        let mut host = RecordingHost::default();
        assert_eq!(
            table.call_opcode(&mut host, 0xFF50, &[]),
            Err(CallError::NoBody("MadeUpEarly".to_owned()))
        );
        table.register("MadeUpEarly", double);
        assert_eq!(
            table.call_opcode(&mut host, 0xFF50, &[]),
            Err(CallError::NotBuilt("MadeUpEarly".to_owned()))
        );
        assert_eq!(
            table.call(&mut host, "MadeUpEarly", &[]),
            Err(CallError::NotBuilt("MadeUpEarly".to_owned()))
        );
    }

    #[test]
    fn an_alias_calls_and_binds_the_same_row() {
        let mut table = table();
        table.register("mud", double);
        assert!(table.has_body("MadeUpDouble"));
        let mut host = RecordingHost::default();
        assert_eq!(
            table.call(&mut host, "MUD", &[Value::Int(4)]),
            Ok(Value::Int(8))
        );
        // The name after the alias is a second body for one row, not a second row.
        table.register("MadeUpDouble", wrong_type);
        assert!(
            table
                .problems()
                .contains(&BindProblem::DuplicateBody("MadeUpDouble".to_owned()))
        );
    }

    #[test]
    fn a_body_without_a_row_and_a_second_body_are_reported() {
        let mut table = table();
        table.register("MadeUpDouble", double);
        table.register("MadeUpIdle", wrong_type);
        table.register("NoSuchRow", double);
        table.register("MADEUPDOUBLE", wrong_type);
        assert_eq!(
            table.problems(),
            [
                BindProblem::BodyWithoutRow("NoSuchRow".to_owned()),
                BindProblem::DuplicateBody("MADEUPDOUBLE".to_owned()),
            ]
        );
        // The first body is the one that stays bound.
        let mut host = RecordingHost::default();
        assert_eq!(
            table.call(&mut host, "MadeUpDouble", &[Value::Int(1)]),
            Ok(Value::Int(2))
        );
    }

    #[test]
    fn calls_are_checked_against_the_row_before_the_body_runs() {
        let mut table = table();
        table.register("MadeUpDouble", double);
        let mut host = RecordingHost::default();
        assert!(matches!(
            table.call(&mut host, "MadeUpDouble", &[]),
            Err(CallError::ArgumentCount {
                allowed: (1, 2),
                found: 0,
                ..
            })
        ));
        assert!(matches!(
            table.call(
                &mut host,
                "MadeUpDouble",
                &[Value::Int(1), Value::Int(2), Value::Int(3)]
            ),
            Err(CallError::ArgumentCount { found: 3, .. })
        ));
        assert!(matches!(
            table.call(&mut host, "MadeUpDouble", &[Value::Text("x".to_owned())]),
            Err(CallError::ArgumentType {
                expected: ValueType::Int,
                found: ValueType::Text,
                ..
            })
        ));
        assert_eq!(host.lines.len(), 0);
        assert_eq!(
            table.call(
                &mut host,
                "MadeUpDouble",
                &[Value::Int(1), Value::Text("x".to_owned())]
            ),
            Ok(Value::Int(2))
        );
    }

    #[test]
    fn a_body_that_returns_the_wrong_type_or_fails_is_an_error() {
        let mut table = table();
        table.register("MadeUpIdle", wrong_type);
        table.register("MadeUpDouble", double);
        let mut host = RecordingHost::default();
        assert!(matches!(
            table.call(&mut host, "MadeUpIdle", &[]),
            Err(CallError::ReturnType {
                expected: ValueType::Nothing,
                found: ValueType::Int,
                ..
            })
        ));
        assert_eq!(
            table.call(&mut host, "MadeUpDouble", &[Value::Int(i64::MAX)]),
            Err(CallError::Failed("the number is too large".to_owned()))
        );
    }

    #[test]
    fn an_unknown_name_and_an_unknown_opcode_are_errors() {
        let table = table();
        let mut host = RecordingHost::default();
        assert_eq!(
            table.call(&mut host, "Nope", &[]),
            Err(CallError::UnknownFunction("Nope".to_owned()))
        );
        assert!(matches!(
            table.call_opcode(&mut host, 0xFFFF, &[]),
            Err(CallError::UnknownFunction(_))
        ));
    }
}
