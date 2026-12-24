// SPDX-License-Identifier: GPL-3.0-only

//! From what a face was given to a request, and back. Pure: no face's own parser is in here.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::{Map, Number, Value};

use crate::face::Face;
use crate::params::{ParamKind, ParamSpec};
use crate::spec::JobSpec;

/// The values a command line gave, by parameter name. A switch that was given has the one value `true`.
pub type RawArgs = BTreeMap<String, Vec<String>>;

/// Why arguments are not a request. Never holds a value the caller gave: it may be a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgError {
    /// A required parameter is missing.
    Missing(String),
    /// A parameter the job does not have.
    Unknown(String),
    /// A parameter that this face may not pass.
    NotForFace {
        /// The parameter.
        param: String,
        /// The face that passed it.
        face: Face,
    },
    /// A value that is not of the kind of the parameter.
    BadValue {
        /// The parameter.
        param: String,
        /// What was expected, in words.
        expected: String,
    },
    /// More than one value for a parameter that takes one.
    TooMany(String),
    /// The request is not an object.
    NotAnObject,
}

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(param) => write!(f, "`{param}` is required"),
            Self::Unknown(param) => write!(f, "`{param}` is not a parameter of this job"),
            Self::NotForFace { param, face } => {
                write!(f, "`{param}` cannot be given on the {}", face.word())
            }
            Self::BadValue { param, expected } => write!(f, "`{param}` must be {expected}"),
            Self::TooMany(param) => write!(f, "`{param}` takes one value and was given more"),
            Self::NotAnObject => f.write_str("the request must be an object"),
        }
    }
}

impl std::error::Error for ArgError {}

fn expected(kind: &ParamKind) -> String {
    match kind {
        ParamKind::Text | ParamKind::Path => "text".to_owned(),
        ParamKind::Integer => "a whole number".to_owned(),
        ParamKind::Number => "a number".to_owned(),
        ParamKind::Switch => "a switch".to_owned(),
        ParamKind::Choice(words) => format!("one of {}", words.join(", ")),
    }
}

fn convert(param: &ParamSpec, text: &str) -> Result<Value, ArgError> {
    let bad = || ArgError::BadValue {
        param: param.name.clone(),
        expected: expected(&param.kind),
    };
    match &param.kind {
        ParamKind::Text | ParamKind::Path => Ok(Value::String(text.to_owned())),
        ParamKind::Integer => text
            .parse::<i64>()
            .map(Value::from)
            .or_else(|_| text.parse::<u64>().map(Value::from))
            .map_err(|_| bad()),
        ParamKind::Number => text
            .parse::<f64>()
            .ok()
            .and_then(Number::from_f64)
            .map(Value::Number)
            .ok_or_else(bad),
        ParamKind::Switch => match text {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            _ => Err(bad()),
        },
        ParamKind::Choice(words) => {
            if words.iter().any(|word| word == text) {
                Ok(Value::String(text.to_owned()))
            } else {
                Err(bad())
            }
        }
    }
}

/// The request that `args`, given by `face`, make: an object with the parameters that were given.
///
/// # Errors
///
/// Fails when a parameter is unknown, hidden from `face`, missing though required, repeated though it takes one
/// value, or has a value of the wrong kind.
pub fn request_from_args(spec: &JobSpec, face: Face, args: &RawArgs) -> Result<Value, ArgError> {
    for name in args.keys() {
        let Some(param) = spec.param(name) else {
            return Err(ArgError::Unknown(name.clone()));
        };
        if !param.faces.contains(face) {
            return Err(ArgError::NotForFace {
                param: name.clone(),
                face,
            });
        }
    }
    let mut request = Map::new();
    for param in spec.params_for(face) {
        let Some(values) = args.get(&param.name) else {
            if param.required {
                return Err(ArgError::Missing(param.name.clone()));
            }
            continue;
        };
        let value = if param.repeated {
            Value::Array(
                values
                    .iter()
                    .map(|text| convert(param, text))
                    .collect::<Result<_, _>>()?,
            )
        } else {
            match values.as_slice() {
                [one] => convert(param, one)?,
                [] => continue,
                _ => return Err(ArgError::TooMany(param.name.clone())),
            }
        };
        request.insert(param.name.clone(), value);
    }
    Ok(Value::Object(request))
}

/// Checks a request that arrived as JSON from `face` (a tool call, a window call) and returns it.
///
/// Types are not checked here: the job's own request type does that when it reads the request.
///
/// # Errors
///
/// Fails when `request` is not an object, names a parameter the job does not have or `face` may not pass, or leaves
/// out a required parameter.
pub fn request_from_json(spec: &JobSpec, face: Face, request: &Value) -> Result<Value, ArgError> {
    let Value::Object(given) = request else {
        return Err(ArgError::NotAnObject);
    };
    for name in given.keys() {
        let Some(param) = spec.param(name) else {
            return Err(ArgError::Unknown(name.clone()));
        };
        if !param.faces.contains(face) {
            return Err(ArgError::NotForFace {
                param: name.clone(),
                face,
            });
        }
    }
    for param in spec.params_for(face) {
        if param.required && given.get(&param.name).is_none_or(Value::is_null) {
            return Err(ArgError::Missing(param.name.clone()));
        }
    }
    Ok(request.clone())
}

fn text_of(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

/// The raw arguments that a request made of `face`'s parameters turns into: the inverse of [`request_from_args`].
///
/// A parameter that is absent or null is left out, and so is a switch that is false.
///
/// # Errors
///
/// Fails when the request is not an object or a value does not fit its parameter.
pub fn raw_args_from_request(
    spec: &JobSpec,
    face: Face,
    request: &Value,
) -> Result<RawArgs, ArgError> {
    let Value::Object(given) = request else {
        return Err(ArgError::NotAnObject);
    };
    let mut args = RawArgs::new();
    for param in spec.params_for(face) {
        let bad = || ArgError::BadValue {
            param: param.name.clone(),
            expected: expected(&param.kind),
        };
        match given.get(&param.name) {
            None | Some(Value::Null) => {}
            Some(Value::Bool(false)) if param.kind == ParamKind::Switch && !param.repeated => {}
            Some(Value::Array(items)) if param.repeated => {
                let texts = items
                    .iter()
                    .map(|item| text_of(item).ok_or_else(bad))
                    .collect::<Result<_, _>>()?;
                args.insert(param.name.clone(), texts);
            }
            Some(value) if !param.repeated => {
                args.insert(param.name.clone(), vec![text_of(value).ok_or_else(bad)?]);
            }
            Some(_) => return Err(bad()),
        }
    }
    Ok(args)
}

/// The command line words that give `request` to the job: `--name value` for each parameter, a bare `--flag` for a
/// switch that is on, the option again for each value of a repeated parameter, and then the values that have a place,
/// after a `--` when one of them starts with a hyphen. Parameters hidden from the command line are left out.
///
/// # Errors
///
/// Fails when [`raw_args_from_request`] does, and when a value that has a place is missing though it is required: the
/// values after it would then move up.
pub fn cli_arguments(spec: &JobSpec, request: &Value) -> Result<Vec<String>, ArgError> {
    let raw = raw_args_from_request(spec, Face::Cli, request)?;
    let mut words = Vec::new();
    for param in spec
        .params_for(Face::Cli)
        .filter(|param| param.place.is_none())
    {
        let Some(values) = raw.get(&param.name) else {
            continue;
        };
        let flag = format!("--{}", param.long);
        if param.kind == ParamKind::Switch {
            words.push(flag);
            continue;
        }
        for value in values {
            words.push(flag.clone());
            words.push(value.clone());
        }
    }
    let mut placed = Vec::new();
    for param in spec.positionals() {
        match raw.get(&param.name) {
            Some(values) => placed.extend(values.iter().cloned()),
            None if param.required => return Err(ArgError::Missing(param.name.clone())),
            None => {}
        }
    }
    if placed.iter().any(|value| value.starts_with('-')) {
        words.push("--".to_owned());
    }
    words.append(&mut placed);
    Ok(words)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::spec::fixtures::{Demo, demo_spec};

    fn args(pairs: &[(&str, &[&str])]) -> RawArgs {
        pairs
            .iter()
            .map(|(name, values)| {
                (
                    (*name).to_owned(),
                    values.iter().map(|v| (*v).to_owned()).collect(),
                )
            })
            .collect()
    }

    #[test]
    fn each_kind_of_value_is_read_and_a_missing_optional_is_left_out() {
        let spec = demo_spec();
        let request = request_from_args(
            &spec,
            Face::Cli,
            &args(&[
                ("name", &["x y"]),
                ("count", &["3"]),
                ("ratio", &["0.5"]),
                ("dry_run", &["true"]),
                ("mode", &["slow"]),
                ("folders", &["a", "b"]),
                ("folder", &["/f"]),
            ]),
        )
        .unwrap();
        assert_eq!(
            request,
            json!({"name":"x y","count":3,"ratio":0.5,"dry_run":true,"mode":"slow","folders":["a","b"],"folder":"/f"})
        );
        assert_eq!(
            request_from_args(&spec, Face::Cli, &RawArgs::new()).unwrap(),
            json!({})
        );
    }

    #[test]
    fn a_large_unsigned_number_and_a_negative_one_are_integers() {
        let spec = demo_spec();
        let big = request_from_args(
            &spec,
            Face::Cli,
            &args(&[("count", &["18446744073709551615"])]),
        )
        .unwrap();
        assert_eq!(big["count"], json!(u64::MAX));
        let negative = request_from_args(&spec, Face::Cli, &args(&[("count", &["-4"])])).unwrap();
        assert_eq!(negative["count"], json!(-4));
    }

    #[test]
    fn a_value_of_the_wrong_kind_is_refused_without_echoing_it() {
        let spec = demo_spec();
        for (param, value) in [
            ("count", "x"),
            ("ratio", "nan"),
            ("ratio", "word"),
            ("mode", "medium"),
            ("dry_run", "yes"),
        ] {
            let error =
                request_from_args(&spec, Face::Cli, &args(&[(param, &[value])])).unwrap_err();
            assert!(
                matches!(&error, ArgError::BadValue { param: p, .. } if p == param),
                "{error:?}"
            );
            assert!(!error.to_string().contains(value), "{error}");
        }
        let error =
            request_from_args(&spec, Face::Cli, &args(&[("mode", &["medium"])])).unwrap_err();
        assert_eq!(error.to_string(), "`mode` must be one of fast, slow");
        let error = request_from_args(&spec, Face::Cli, &args(&[("count", &["x"])])).unwrap_err();
        assert_eq!(error.to_string(), "`count` must be a whole number");
    }

    #[test]
    fn an_unknown_parameter_and_one_hidden_from_the_face_are_refused() {
        let spec = demo_spec();
        assert_eq!(
            request_from_args(&spec, Face::Cli, &args(&[("nope", &["1"])])),
            Err(ArgError::Unknown("nope".to_owned()))
        );
        assert_eq!(
            request_from_args(&spec, Face::Mcp, &args(&[("folder", &["/f"])])),
            Err(ArgError::NotForFace {
                param: "folder".to_owned(),
                face: Face::Mcp
            })
        );
        assert_eq!(
            ArgError::NotForFace {
                param: "folder".to_owned(),
                face: Face::Mcp
            }
            .to_string(),
            "`folder` cannot be given on the mcp"
        );
    }

    #[test]
    fn two_values_for_a_single_parameter_are_refused_and_an_empty_list_is_skipped() {
        let spec = demo_spec();
        assert_eq!(
            request_from_args(&spec, Face::Cli, &args(&[("name", &["a", "b"])])),
            Err(ArgError::TooMany("name".to_owned()))
        );
        assert_eq!(
            request_from_args(&spec, Face::Cli, &args(&[("name", &[])])).unwrap(),
            json!({})
        );
    }

    #[test]
    fn a_required_parameter_is_demanded() {
        #[derive(schemars::JsonSchema)]
        #[allow(dead_code)]
        struct Needs {
            /// A word.
            word: String,
        }
        let spec = crate::JobSpec::of::<Needs, crate::spec::fixtures::Out>(&["a"], "S.", "H.", "p")
            .finish()
            .unwrap();
        assert_eq!(
            request_from_args(&spec, Face::Cli, &RawArgs::new()),
            Err(ArgError::Missing("word".to_owned()))
        );
        assert_eq!(
            request_from_json(&spec, Face::Mcp, &json!({})),
            Err(ArgError::Missing("word".to_owned()))
        );
        assert_eq!(
            request_from_json(&spec, Face::Mcp, &json!({"word":null})),
            Err(ArgError::Missing("word".to_owned()))
        );
        assert!(request_from_json(&spec, Face::Mcp, &json!({"word":"x"})).is_ok());
        assert_eq!(
            ArgError::Missing("word".to_owned()).to_string(),
            "`word` is required"
        );
    }

    #[test]
    fn json_from_a_face_is_checked_for_names_and_visibility_and_returned_whole() {
        let spec = demo_spec();
        let request = json!({"name": "a", "count": "not checked here"});
        assert_eq!(
            request_from_json(&spec, Face::Mcp, &request).unwrap(),
            request
        );
        assert_eq!(
            request_from_json(&spec, Face::Mcp, &json!({"folder": "/f"})),
            Err(ArgError::NotForFace {
                param: "folder".to_owned(),
                face: Face::Mcp
            })
        );
        assert_eq!(
            request_from_json(&spec, Face::Window, &json!({"folder": "/f"})),
            Err(ArgError::NotForFace {
                param: "folder".to_owned(),
                face: Face::Window
            })
        );
        assert_eq!(
            request_from_json(&spec, Face::Cli, &json!({"folder": "/f"})).unwrap(),
            json!({"folder": "/f"})
        );
        assert_eq!(
            request_from_json(&spec, Face::Mcp, &json!({"x": 1})),
            Err(ArgError::Unknown("x".to_owned()))
        );
        assert_eq!(
            request_from_json(&spec, Face::Mcp, &json!([1])),
            Err(ArgError::NotAnObject)
        );
        assert_eq!(
            ArgError::NotAnObject.to_string(),
            "the request must be an object"
        );
    }

    #[test]
    fn a_request_becomes_command_line_words_and_back() {
        let spec = demo_spec();
        let request = json!({"name":"x y","count":3,"dry_run":true,"mode":"slow","folders":["a","b"],"folder":"/f","note":null});
        let words = cli_arguments(&spec, &request).unwrap();
        assert_eq!(
            words,
            [
                "--count",
                "3",
                "--dry-run",
                "--folder",
                "/f",
                "--folders",
                "a",
                "--folders",
                "b",
                "--mode",
                "slow",
                "--name",
                "x y"
            ]
        );
        let raw = raw_args_from_request(&spec, Face::Cli, &request).unwrap();
        let back = request_from_args(&spec, Face::Cli, &raw).unwrap();
        let typed: Demo = serde_json::from_value(back).unwrap();
        assert_eq!(typed, serde_json::from_value(request).unwrap());
    }

    #[test]
    fn a_false_switch_and_hidden_parameters_are_not_written() {
        let spec = demo_spec();
        let words = cli_arguments(&spec, &json!({"dry_run": false})).unwrap();
        assert_eq!(words, Vec::<String>::new());
        let raw =
            raw_args_from_request(&spec, Face::Mcp, &json!({"folder": "/f", "name": "n"})).unwrap();
        assert_eq!(raw, args(&[("name", &["n"])]));
    }

    #[test]
    fn a_request_that_does_not_fit_cannot_be_written() {
        let spec = demo_spec();
        assert_eq!(cli_arguments(&spec, &json!([])), Err(ArgError::NotAnObject));
        assert!(matches!(
            cli_arguments(&spec, &json!({"name": {"a": 1}})),
            Err(ArgError::BadValue { .. })
        ));
        assert!(matches!(
            cli_arguments(&spec, &json!({"folders": "a"})),
            Err(ArgError::BadValue { .. })
        ));
        assert!(matches!(
            cli_arguments(&spec, &json!({"folders": [[1]]})),
            Err(ArgError::BadValue { .. })
        ));
        assert!(matches!(
            cli_arguments(&spec, &json!({"name": ["a"]})),
            Err(ArgError::BadValue { .. })
        ));
    }

    #[test]
    fn values_with_a_place_come_last_without_their_option() {
        #[derive(schemars::JsonSchema)]
        #[allow(dead_code)]
        struct Request {
            /// The mod.
            name: String,
            /// Where it goes.
            to: i64,
            /// A switch.
            #[serde(default)]
            quick: bool,
        }
        let spec =
            crate::JobSpec::of::<Request, crate::spec::fixtures::Out>(&["a"], "S.", "H.", "p")
                .positional("name")
                .positional("to")
                .finish()
                .unwrap();
        assert_eq!(
            cli_arguments(&spec, &json!({"to": 3, "quick": true, "name": "x y"})).unwrap(),
            ["--quick", "x y", "3"]
        );
        assert_eq!(
            cli_arguments(&spec, &json!({"to": -3, "name": "x"})).unwrap(),
            ["--", "x", "-3"]
        );
        assert_eq!(
            cli_arguments(&spec, &json!({"to": 3})),
            Err(ArgError::Missing("name".to_owned()))
        );
    }

    /// Reads command line words the way a parser of the options does: `--long` names a parameter, a switch takes no
    /// value and every other option takes the next word whatever it looks like.
    fn parse_words(spec: &JobSpec, words: &[String]) -> RawArgs {
        let mut raw = RawArgs::new();
        let mut words = words.iter();
        while let Some(word) = words.next() {
            let param = spec
                .params
                .iter()
                .find(|param| format!("--{}", param.long) == *word)
                .unwrap();
            let value = if param.kind == ParamKind::Switch {
                "true".to_owned()
            } else {
                words.next().unwrap().clone()
            };
            raw.entry(param.name.clone()).or_default().push(value);
        }
        raw
    }

    mod round_trip {
        use proptest::prelude::*;

        use super::*;
        use crate::spec::fixtures::Mode;

        fn demo() -> impl Strategy<Value = Demo> {
            (
                any::<String>(),
                any::<u32>(),
                prop_oneof![Just(0.0), proptest::num::f64::NORMAL],
                any::<bool>(),
                prop_oneof![Just(Mode::Fast), Just(Mode::Slow)],
                proptest::collection::vec(any::<String>(), 0..4),
                proptest::option::of(any::<String>()),
                any::<String>(),
            )
                .prop_map(
                    |(name, count, ratio, dry_run, mode, folders, note, folder)| Demo {
                        name,
                        count,
                        ratio,
                        dry_run,
                        mode,
                        folders,
                        note,
                        folder,
                    },
                )
        }

        proptest! {
            /// For any request value, the arguments rendered from it parse back to it.
            #[test]
            fn arguments_rendered_from_any_request_parse_back_to_it(request in demo()) {
                let spec = demo_spec();
                let value = serde_json::to_value(&request).unwrap();
                let words = cli_arguments(&spec, &value).unwrap();
                let raw = parse_words(&spec, &words);
                let back = request_from_args(&spec, Face::Cli, &raw).unwrap();
                let typed: Demo = serde_json::from_value(back).unwrap();
                prop_assert_eq!(typed, request);
            }

            /// The same holds for the face that cannot pass the folder: what it can pass comes back, the rest is the default.
            #[test]
            fn the_tool_face_round_trips_what_it_may_pass(request in demo()) {
                let spec = demo_spec();
                let value = serde_json::to_value(&request).unwrap();
                let raw = raw_args_from_request(&spec, Face::Mcp, &value).unwrap();
                prop_assert!(!raw.contains_key("folder"));
                let back = request_from_args(&spec, Face::Mcp, &raw).unwrap();
                let typed: Demo = serde_json::from_value(back).unwrap();
                prop_assert_eq!(typed, Demo { folder: String::new(), ..request });
            }
        }
    }
}
