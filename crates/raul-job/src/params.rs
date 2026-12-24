// SPDX-License-Identifier: GPL-3.0-only

//! The parameters of a job, derived from the JSON Schema of its request type.

use serde::Serialize;
use serde_json::{Map, Value};

use crate::face::Faces;

/// What kind of value a parameter takes. The command line and the tool server read the same kinds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ParamKind {
    /// Free text.
    Text,
    /// A path of a file or a folder. A schema cannot tell it from text; the spec says so.
    Path,
    /// A whole number.
    Integer,
    /// A number with a fraction.
    Number,
    /// A switch: present or absent.
    Switch,
    /// One of a fixed list of words.
    Choice(Vec<String>),
}

/// One parameter of a job.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ParamSpec {
    /// The name of the field in the request, as the schema spells it.
    pub name: String,
    /// The long option on a command line: the name in kebab case.
    pub long: String,
    /// What the value looks like.
    pub kind: ParamKind,
    /// Whether the parameter may be given more than once (the request field is a list).
    pub repeated: bool,
    /// Whether a request must have it.
    pub required: bool,
    /// What it is, for a person. From the doc comment of the field unless the spec says otherwise.
    pub help: String,
    /// The value the request takes when it is not given, when the schema states one.
    pub default: Option<Value>,
    /// The faces that may pass this parameter.
    pub faces: Faces,
    /// The place of the value on a command line, counted from 1, for a parameter that is given without an option:
    /// `raul mods enable <mod>`. None for a parameter that is an option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<usize>,
}

/// Why a schema cannot be turned into parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamsError(pub String);

impl std::fmt::Display for ParamsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ParamsError {}

/// Follows `$ref` to the schema it names inside `root`.
fn resolve<'a>(root: &'a Value, mut node: &'a Value) -> &'a Value {
    for _ in 0..8 {
        let Some(reference) = node.get("$ref").and_then(Value::as_str) else {
            return node;
        };
        let Some(target) = reference
            .strip_prefix('#')
            .and_then(|path| root.pointer(path))
        else {
            return node;
        };
        node = target;
    }
    node
}

fn is_null_schema(root: &Value, node: &Value) -> bool {
    type_names(resolve(root, node)) == ["null"]
}

/// The names in the `type` of a schema, as a list.
fn type_names(node: &Value) -> Vec<&str> {
    match node.get("type") {
        Some(Value::String(name)) => vec![name.as_str()],
        Some(Value::Array(names)) => names.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    }
}

/// The schema of `T` where the schema is `Option<T>`, `anyOf` with a null, or a single `allOf`.
fn unwrap_option<'a>(root: &'a Value, node: &'a Value) -> &'a Value {
    let node = resolve(root, node);
    for key in ["anyOf", "oneOf"] {
        if let Some(options) = node.get(key).and_then(Value::as_array) {
            let others: Vec<&Value> = options
                .iter()
                .filter(|option| !is_null_schema(root, option))
                .collect();
            if others.len() == 1 && others.len() < options.len() {
                return unwrap_option(root, others[0]);
            }
        }
    }
    if let Some([only]) = node
        .get("allOf")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
    {
        return unwrap_option(root, only);
    }
    node
}

fn scalar_kind(root: &Value, node: &Value) -> Result<ParamKind, String> {
    let node = unwrap_option(root, node);
    if let Some(words) = choice_words(node) {
        return Ok(ParamKind::Choice(words));
    }
    let names: Vec<&str> = type_names(node)
        .into_iter()
        .filter(|name| *name != "null")
        .collect();
    match names.as_slice() {
        ["string"] => Ok(ParamKind::Text),
        ["integer"] => Ok(ParamKind::Integer),
        ["number"] => Ok(ParamKind::Number),
        ["boolean"] => Ok(ParamKind::Switch),
        [] => Err("no type".to_owned()),
        [other] => Err(format!("a value of type `{other}`")),
        _ => Err("a value of several types".to_owned()),
    }
}

/// The words of an enum of unit variants, from `enum` or from `oneOf` of `const`.
fn choice_words(node: &Value) -> Option<Vec<String>> {
    let words: Vec<String> = if let Some(values) = node.get("enum").and_then(Value::as_array) {
        values
            .iter()
            .map(|value| value.as_str().map(str::to_owned))
            .collect::<Option<_>>()?
    } else {
        node.get("oneOf")
            .and_then(Value::as_array)?
            .iter()
            .map(|option| {
                option
                    .get("const")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .collect::<Option<_>>()?
    };
    (!words.is_empty()).then_some(words)
}

fn classify(root: &Value, node: &Value) -> Result<(ParamKind, bool), String> {
    let node = unwrap_option(root, node);
    if type_names(node).contains(&"array") {
        let items = node.get("items").ok_or("a list without a type of item")?;
        let kind = scalar_kind(root, items)?;
        if kind == ParamKind::Switch {
            return Err("a list of switches".to_owned());
        }
        return Ok((kind, true));
    }
    scalar_kind(root, node).map(|kind| (kind, false))
}

/// The parameters of a request whose schema is `schema`, in the order of the schema's properties.
///
/// # Errors
///
/// Fails when the schema is not an object, or when a property has a type a parameter cannot have: an object, a
/// list of lists, a value of several types.
pub fn params_of(schema: &Value) -> Result<Vec<ParamSpec>, ParamsError> {
    if type_names(schema) != ["object"] {
        return Err(ParamsError("the request is not a struct".to_owned()));
    }
    let required: Vec<&str> = schema
        .get("required")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |names| {
            names.iter().filter_map(Value::as_str).collect()
        });
    let empty = Map::new();
    let properties = schema
        .get("properties")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    properties
        .iter()
        .map(|(name, node)| {
            let (kind, repeated) = classify(schema, node).map_err(|why| {
                ParamsError(format!(
                    "parameter `{name}` is {why}, which a parameter cannot be"
                ))
            })?;
            Ok(ParamSpec {
                name: name.clone(),
                long: name.replace('_', "-"),
                kind,
                repeated,
                required: required.contains(&name.as_str()),
                help: node
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim()
                    .to_owned(),
                default: node.get("default").cloned(),
                faces: Faces::ALL,
                place: None,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use schemars::JsonSchema;

    use super::*;

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    enum Mode {
        /// Fast.
        Fast,
        /// Slow.
        Slow,
    }

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    enum Plain {
        One,
        Two,
    }

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    struct Demo {
        /// The name to use.
        name: String,
        /// How many.
        #[schemars(default)]
        count: u32,
        ratio: f64,
        dry_run: bool,
        mode: Mode,
        plain: Option<Plain>,
        items: Vec<String>,
        maybe: Option<String>,
        maybe_list: Option<Vec<u8>>,
        signed: i64,
    }

    fn schema_of<T: JsonSchema>() -> Value {
        serde_json::to_value(schemars::schema_for!(T)).unwrap()
    }

    fn find<'a>(params: &'a [ParamSpec], name: &str) -> &'a ParamSpec {
        params.iter().find(|param| param.name == name).unwrap()
    }

    #[test]
    fn every_property_becomes_a_parameter_with_its_kind() {
        let params = params_of(&schema_of::<Demo>()).unwrap();
        let kinds: Vec<(&str, ParamKind, bool)> = params
            .iter()
            .map(|p| (p.name.as_str(), p.kind.clone(), p.repeated))
            .collect();
        let words =
            |words: &[&str]| ParamKind::Choice(words.iter().map(|w| (*w).to_owned()).collect());
        assert_eq!(
            kinds,
            [
                ("count", ParamKind::Integer, false),
                ("dry_run", ParamKind::Switch, false),
                ("items", ParamKind::Text, true),
                ("maybe", ParamKind::Text, false),
                ("maybe_list", ParamKind::Integer, true),
                ("mode", words(&["Fast", "Slow"]), false),
                ("name", ParamKind::Text, false),
                ("plain", words(&["One", "Two"]), false),
                ("ratio", ParamKind::Number, false),
                ("signed", ParamKind::Integer, false),
            ]
        );
    }

    #[test]
    fn required_help_long_name_and_faces_come_from_the_schema() {
        let params = params_of(&schema_of::<Demo>()).unwrap();
        let name = find(&params, "name");
        assert!(name.required);
        assert_eq!(name.help, "The name to use.");
        assert_eq!(name.long, "name");
        assert_eq!(name.faces, Faces::ALL);
        assert_eq!(find(&params, "dry_run").long, "dry-run");
        assert!(!find(&params, "maybe").required);
        assert!(!find(&params, "plain").required);
        assert_eq!(find(&params, "maybe").help, "");
    }

    #[test]
    fn a_default_is_carried() {
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct WithDefault {
            #[serde(default = "five")]
            n: u8,
        }
        fn five() -> u8 {
            5
        }
        let params = params_of(&schema_of::<WithDefault>()).unwrap();
        assert_eq!(params[0].default, Some(serde_json::json!(5)));
        assert!(!params[0].required);
    }

    #[test]
    fn a_request_with_no_fields_has_no_parameters() {
        #[derive(JsonSchema)]
        struct Nothing {}
        assert_eq!(params_of(&schema_of::<Nothing>()).unwrap(), vec![]);
    }

    #[test]
    fn what_cannot_be_a_parameter_is_refused_with_its_name() {
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct Inner {
            a: u8,
        }
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct HasObject {
            inner: Inner,
        }
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct HasNested {
            rows: Vec<Vec<u8>>,
        }
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct HasSwitches {
            flags: Vec<bool>,
        }
        for error in [
            params_of(&schema_of::<HasObject>()).unwrap_err(),
            params_of(&schema_of::<HasNested>()).unwrap_err(),
            params_of(&schema_of::<HasSwitches>()).unwrap_err(),
        ] {
            assert!(error.0.contains("parameter `"), "{error}");
        }
        assert!(
            params_of(&schema_of::<HasObject>())
                .unwrap_err()
                .0
                .contains("`inner`")
        );
        assert!(
            params_of(&schema_of::<u8>())
                .unwrap_err()
                .0
                .contains("not a struct")
        );
    }

    #[test]
    fn a_list_with_no_item_type_and_an_untyped_property_are_refused() {
        let list = serde_json::json!({"type":"object","properties":{"x":{"type":"array"}}});
        assert!(params_of(&list).unwrap_err().0.contains("item"));
        let untyped = serde_json::json!({"type":"object","properties":{"x":{}}});
        assert!(params_of(&untyped).unwrap_err().0.contains("no type"));
        let several =
            serde_json::json!({"type":"object","properties":{"x":{"type":["string","integer"]}}});
        assert!(params_of(&several).unwrap_err().0.contains("several"));
    }
}
