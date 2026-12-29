// SPDX-License-Identifier: GPL-3.0-only

//! One function group file and its rows.

use std::collections::BTreeSet;
use std::fmt;
use std::num::NonZeroU32;

use serde::Deserialize;
use serde::de::{Error as _, MapAccess, SeqAccess, Visitor, value::MapAccessDeserializer};
use toml::Spanned;

mod form_kind;

pub use form_kind::{FormKind, On};

/// The kind of a parameter or of a returned value.
///
/// The set is provisional: a kind is added together with the first documented function that needs it. The kinds from
/// [`ValueType::List`] on are those of the script extender's language, and each names a function that needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueType {
    /// A whole number.
    Int,
    /// A number with a fraction.
    Float,
    /// Text.
    Text,
    /// A form: a reference to a record, as the 64-bit id of a session (ADR 0049). Never "an integer that happens to
    /// be an id".
    Form,
    /// A place in the load order (the "mod index" of a plugin), as wide as a place is (ADR 0049).
    ModIndex,
    /// Nothing; only valid as a return type.
    Nothing,
    /// An array whose keys are the whole numbers from 0 on, without a gap. `Ar_Append` takes one.
    List,
    /// An array with keys of its own: all of them numbers, or all of them texts. `Ar_Map` returns one.
    Map,
    /// A map whose keys are texts. `DispatchEvent` takes one.
    TextMap,
    /// An array of any kind: a list or a map. `Ar_Size` takes one.
    Array,
    /// The key of a value in an array: a number or a text. `Ar_First` returns one.
    Key,
    /// The keys of an array from one to another, both included, as one argument. `Ar_Find` takes them. Where a page
    /// lets one key stand there too, the summary of the row says so.
    Keys,
    /// A key and the value that belongs to it, as one argument. `Ar_Map` takes them.
    Pair,
    /// A variable that holds text, and not only the text in it: the function may change it. `Sv_Erase` takes one.
    TextVar,
    /// A text with places in it, and after it in the call one value for each place. `Sv_Construct` takes one.
    ///
    /// The text says how many values there are, so the next parameter of the row begins after the last of them.
    Format,
    /// A function that a script wrote, by its name or in place. `Call` takes one.
    Function,
    /// An expression that the function works out itself, so that a failure in it is not a failure of the call.
    /// `TestExpr` takes one.
    Expression,
    /// A value of any kind that a variable can hold. `Ar_FindWhere` returns one.
    Any,
}

impl ValueType {
    /// Every kind, in the order the README lists them.
    pub const ALL: &'static [Self] = &[
        Self::Int,
        Self::Float,
        Self::Text,
        Self::Form,
        Self::ModIndex,
        Self::Nothing,
        Self::List,
        Self::Map,
        Self::TextMap,
        Self::Array,
        Self::Key,
        Self::Keys,
        Self::Pair,
        Self::TextVar,
        Self::Format,
        Self::Function,
        Self::Expression,
        Self::Any,
    ];

    /// The word a row writes for the kind.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Int => "int",
            Self::Float => "float",
            Self::Text => "text",
            Self::Form => "form",
            Self::ModIndex => "mod_index",
            Self::Nothing => "nothing",
            Self::List => "list",
            Self::Map => "map",
            Self::TextMap => "text_map",
            Self::Array => "array",
            Self::Key => "key",
            Self::Keys => "keys",
            Self::Pair => "pair",
            Self::TextVar => "text_var",
            Self::Format => "format",
            Self::Function => "function",
            Self::Expression => "expression",
            Self::Any => "any",
        }
    }

    /// Reads a kind as a row writes it.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.name() == text)
    }

    /// What a row writes under `returns` instead of a kind that only an argument can have. `None` for a kind that a
    /// function can return.
    #[must_use]
    pub fn returned_as(self) -> Option<Self> {
        match self {
            Self::Keys => Some(Self::List),
            Self::Pair => Some(Self::Map),
            Self::TextVar | Self::Format => Some(Self::Text),
            Self::Function => Some(Self::Form),
            Self::Expression => Some(Self::Any),
            _ => None,
        }
    }
}

impl fmt::Display for ValueType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl<'de> Deserialize<'de> for ValueType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).ok_or_else(|| {
            let known: Vec<&str> = Self::ALL.iter().map(|kind| kind.name()).collect();
            serde::de::Error::custom(format!(
                "`{text}` is no kind of value: use one of {}",
                known.join(", ")
            ))
        })
    }
}

/// Reads the kind of what a function returns.
fn returned<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<ValueType, D::Error> {
    let kind = ValueType::deserialize(deserializer)?;
    match kind.returned_as() {
        Some(instead) => Err(serde::de::Error::custom(format!(
            "`{kind}` is a kind of parameter, and no function returns it: use `{instead}`"
        ))),
        None => Ok(kind),
    }
}

/// How a parameter is stored in the bytes of a compiled script, where that is not the tagged value that most
/// parameters are.
///
/// The names of the encodings are this crate's own words for what a reader of the bytes sees; the layouts are in
/// `specs/script/bytecode.md`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum Encoding {
    /// A tagged value: a letter that says what follows (an integer, a float, a reference, a variable).
    #[default]
    Value,
    /// A bare 16-bit code of the named enumeration. Only the kind's name is kept here: the spellings of the codes
    /// are game text and come from the player's files at run time.
    Enum(String),
    /// One ASCII letter that names an axis.
    Axis,
    /// A 16-bit length and that many bytes.
    String,
    /// A tagged value among the format variables of the [`Trailer`] and not among the parameters. More of them may
    /// follow it there than the row has parameters.
    InTrailer,
}

impl Encoding {
    /// Reads an encoding as a row writes it: `value`, `axis`, `string`, `enum:<kind>` or `in_trailer`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "value" => Some(Self::Value),
            "axis" => Some(Self::Axis),
            "string" => Some(Self::String),
            "in_trailer" => Some(Self::InTrailer),
            _ => text
                .strip_prefix("enum:")
                .filter(|kind| {
                    !kind.is_empty() && kind.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                })
                .map(|kind| Self::Enum(kind.to_owned())),
        }
    }
}

impl<'de> Deserialize<'de> for Encoding {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "`{text}` is no encoding: use `value`, `axis`, `string`, `enum:<kind>` or `in_trailer`"
            ))
        })
    }
}

/// What follows the parameters of a function whose message has format variables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trailer {
    /// A 16-bit count and that many tagged values.
    FormatVars,
    /// A bare 32-bit integer.
    Int32,
}

/// The evidence for a row (docs/research-method.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A made-up row that shows the format. Never a claim about the game.
    Synthetic,
    /// A page of public documentation.
    Documented(String),
    /// An observation request under `specs/observations/`, by id.
    Observation(String),
    /// An approved analysis request under `specs/analysis-requests/`, by id.
    Analysis(String),
}

impl Source {
    /// Reads a source as a row writes it: `synthetic`, an `https://` address,
    /// `observation:<id>` or `analysis:<id>`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let id = |id: &str| {
            (!id.is_empty()
                && id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .then(|| id.to_owned())
        };
        if text == "synthetic" {
            Some(Self::Synthetic)
        } else if let Some(rest) = text.strip_prefix("observation:") {
            id(rest).map(Self::Observation)
        } else if let Some(rest) = text.strip_prefix("analysis:") {
            id(rest).map(Self::Analysis)
        } else if text
            .strip_prefix("https://")
            .is_some_and(|rest| rest.contains('.') && !rest.chars().any(char::is_whitespace))
        {
            Some(Self::Documented(text.to_owned()))
        } else {
            None
        }
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Synthetic => f.write_str("synthetic"),
            Self::Documented(address) => f.write_str(address),
            Self::Observation(id) => write!(f, "observation:{id}"),
            Self::Analysis(id) => write!(f, "analysis:{id}"),
        }
    }
}

impl<'de> Deserialize<'de> for Source {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "`{text}` is no source: use an https address of public documentation, \
                 `observation:<id>`, `analysis:<id>` or `synthetic`"
            ))
        })
    }
}

/// One place that a function comes from: the game, or an extender that has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    /// `vanilla`, an extender's id, or `example`.
    pub id: String,
    /// The version of the extender that brought the function, where a page names it: numbers with points between
    /// them, and `beta` with a number after them for a version that came before.
    pub since: Option<String>,
}

impl Origin {
    /// An origin of which no page names the version.
    #[must_use]
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            since: None,
        }
    }
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.since {
            Some(since) => write!(f, "{} since {since}", self.id),
            None => f.write_str(&self.id),
        }
    }
}

/// Whether a text is an id: letters, digits, `_` and `-`.
pub(crate) fn is_id(text: &str) -> bool {
    let fits = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    !text.is_empty() && text.chars().all(fits)
}

/// Whether a text is a version as a page names one, such as `4`, `6.1.6` or `1.0 beta 9`.
fn is_version(text: &str) -> bool {
    let number = |text: &str| !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
    let (numbers, beta) = text.split_once(" beta ").unwrap_or((text, "0"));
    numbers.split('.').all(number) && number(beta)
}

/// Reads one text that has to fit. The error says what fits.
struct Fits(&'static str, fn(&str) -> bool);

impl Visitor<'_> for Fits {
    type Value = String;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }

    fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<String, E> {
        if self.1(text) {
            Ok(text.to_owned())
        } else {
            Err(E::invalid_value(serde::de::Unexpected::Str(text), &self))
        }
    }
}

fn origin_id<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    deserializer.deserialize_str(Fits("the id of an origin, such as \"xnvse\"", is_id))
}

fn version<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let version = "a version between quotes, such as \"6.1.6\" or \"1.0 beta 9\"";
    let read = deserializer.deserialize_str(Fits(version, is_version));
    read.map(Some)
}

/// An origin as a row writes it: its id alone, or a table with the id and the version.
impl<'de> Deserialize<'de> for Origin {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Written {
            #[serde(deserialize_with = "origin_id")]
            id: String,
            #[serde(default, deserialize_with = "version")]
            since: Option<String>,
        }
        struct Either;
        impl<'de> Visitor<'de> for Either {
            type Value = Origin;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an origin, such as \"xnvse\" or { id = \"xnvse\", since = \"6.1.6\" }")
            }

            fn visit_str<E: serde::de::Error>(self, id: &str) -> Result<Origin, E> {
                let unexpected = serde::de::Unexpected::Str(id);
                is_id(id)
                    .then(|| Origin::new(id))
                    .ok_or_else(|| E::invalid_value(unexpected, &self))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Origin, A::Error> {
                let Written { id, since } = Written::deserialize(MapAccessDeserializer::new(map))?;
                Ok(Origin { id, since })
            }
        }
        deserializer.deserialize_any(Either)
    }
}

/// Reads the origins of a row that states them.
fn origins<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<Origin>, D::Error> {
    let origins = Vec::<Origin>::deserialize(deserializer)?;
    if origins.is_empty() {
        return Err(D::Error::custom(
            "`origins` names no origin: name one, or leave it out for the origin of the file",
        ));
    }
    let mut seen = BTreeSet::new();
    match origins.iter().find(|origin| !seen.insert(&origin.id)) {
        Some(Origin { id, .. }) => Err(D::Error::custom(format!(
            "`origins` names `{id}` twice: keep one of them"
        ))),
        None => Ok(origins),
    }
}

/// Reads the other names of a function: one name, or a list of them.
fn names<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    struct OneOrMore;
    impl<'de> Visitor<'de> for OneOrMore {
        type Value = Vec<String>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a name, or a list of names such as [\"One\", \"Another\"]")
        }

        fn visit_str<E: serde::de::Error>(self, name: &str) -> Result<Vec<String>, E> {
            Ok(vec![name.to_owned()])
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut names: A) -> Result<Vec<String>, A::Error> {
            let mut all = Vec::new();
            while let Some(name) = names.next_element()? {
                all.push(name);
            }
            Ok(all)
        }
    }
    deserializer.deserialize_any(OneOrMore)
}

/// A part of the outside that a body asks for: one capability trait of the simulation
/// (docs/design/engine-extension.md, Capability traits).
///
/// The set is provisional, like [`ValueType`]: a capability is added together with the first row that needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Capability {
    /// Lines for the developer in the run log.
    Log,
    /// Windows and messages on the player's screen.
    Ui,
    /// Sounds the player hears.
    Sound,
    /// The actors of the world and their values.
    Actors,
    /// The forms of the load order and of the session, and the plugins they come from.
    Forms,
    /// References, cells and worldspaces.
    World,
    /// What a reference holds, and the items in it.
    Inventory,
    /// Quests and their objectives.
    Quests,
    /// The light of rooms, and the lamps.
    Light,
    /// The weather, and what weathers, climates and regions say.
    Weather,
    /// Keys, buttons and the controls bound to them.
    Input,
    /// Game settings and the settings files of the game.
    Settings,
    /// Files under the data folder, read or written by name.
    Files,
    /// Data that a mod keeps on a form or for itself, saved with the game.
    ModData,
    /// The clock and the calendar of the game.
    Time,
    /// The state of the running script and of the mod it belongs to.
    Script,
}

impl Capability {
    /// Every capability, in the order a row lists them.
    pub const ALL: &'static [Self] = &[
        Self::Log,
        Self::Ui,
        Self::Sound,
        Self::Actors,
        Self::Forms,
        Self::World,
        Self::Inventory,
        Self::Quests,
        Self::Light,
        Self::Weather,
        Self::Input,
        Self::Settings,
        Self::Files,
        Self::ModData,
        Self::Time,
        Self::Script,
    ];

    /// The word a row writes for the capability.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Log => "log",
            Self::Ui => "ui",
            Self::Sound => "sound",
            Self::Actors => "actors",
            Self::Forms => "forms",
            Self::World => "world",
            Self::Inventory => "inventory",
            Self::Quests => "quests",
            Self::Light => "light",
            Self::Weather => "weather",
            Self::Input => "input",
            Self::Settings => "settings",
            Self::Files => "files",
            Self::ModData => "mod_data",
            Self::Time => "time",
            Self::Script => "script",
        }
    }

    /// Reads a capability as a row writes it.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|capability| capability.name() == text)
    }
}

impl fmt::Display for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl<'de> Deserialize<'de> for Capability {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).ok_or_else(|| {
            let known: Vec<&str> = Self::ALL
                .iter()
                .map(|capability| capability.name())
                .collect();
            serde::de::Error::custom(format!(
                "`{text}` is no capability: use one of {}",
                known.join(", ")
            ))
        })
    }
}

/// Whether a function reads the state of the game or changes it.
///
/// A code mod is answered at once by a row that reads, gets a ticket from a row that writes, and cannot call a
/// row that does both or that nobody sorted yet (docs/design/code-mods.md, Calling the function table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Effect {
    /// The function changes nothing.
    Reads,
    /// The function changes something. It returns nothing, or only whether the change was made.
    Writes,
    /// The function changes something and returns a value that a caller needs at once.
    Both,
    /// Nobody sorted the row yet. What a row without `effect` is.
    #[default]
    Unsorted,
}

impl Effect {
    /// Every effect.
    pub const ALL: &'static [Self] = &[Self::Reads, Self::Writes, Self::Both, Self::Unsorted];

    /// The word a row writes for the effect.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Reads => "reads",
            Self::Writes => "writes",
            Self::Both => "both",
            Self::Unsorted => "unsorted",
        }
    }

    /// Reads an effect as a row writes it.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|effect| effect.name() == text)
    }
}

impl fmt::Display for Effect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl<'de> Deserialize<'de> for Effect {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "`{text}` is no effect: use `reads`, `writes`, `both` or `unsorted`"
            ))
        })
    }
}

/// One parameter of a function.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Param {
    /// The parameter's name, for documentation and error messages.
    pub name: String,
    /// The parameter's kind.
    #[serde(rename = "type")]
    pub ty: ValueType,
    /// The sort of form that a parameter of the type `form` takes, where the page says it. Without it, any form may fit.
    #[serde(default)]
    pub kind: Option<FormKind>,
    /// Whether a caller may leave the parameter out.
    #[serde(default)]
    pub optional: bool,
    /// How the parameter is stored in compiled bytes. Tagged value unless the row says otherwise.
    #[serde(default)]
    pub encoding: Encoding,
}

/// The values that a call may give after the parameters, all of them under one name and of one kind.
///
/// `Call` hands them to the function that it calls, and `Ar_List` makes a list of them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rest {
    /// The name of each value, for documentation and error messages.
    pub name: String,
    /// The kind of each value.
    #[serde(rename = "type", deserialize_with = "again_and_again")]
    pub ty: ValueType,
    /// The most values that a call may give. It may always give fewer, and none.
    #[serde(deserialize_with = "at_least_one")]
    pub most: usize,
}

/// Reads the kind of each value of a [`Rest`].
fn again_and_again<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<ValueType, D::Error> {
    let kind = ValueType::deserialize(deserializer)?;
    if matches!(kind, ValueType::Nothing | ValueType::Format) {
        return Err(serde::de::Error::custom(format!(
            "`{kind}` cannot be given again and again: use the kind of one value, or `any`"
        )));
    }
    Ok(kind)
}

fn at_least_one<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<usize, D::Error> {
    match usize::deserialize(deserializer)? {
        0 => Err(serde::de::Error::custom(
            "`most` is at least 1: leave `rest` out when nothing can follow the parameters",
        )),
        most => Ok(most),
    }
}

/// One row: a script function.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Function {
    /// The name scripts use. Names are compared without regard to case.
    pub name: String,
    /// The other names that scripts may use for the same function, where the documentation gives them. A row
    /// writes one name, or a list of names.
    #[serde(default, deserialize_with = "names")]
    pub alias: Vec<String>,
    /// The number that stands for the function in compiled scripts, when a source states it. The pages that
    /// document a function rarely do, so most rows have none.
    #[serde(default)]
    pub opcode: Option<u32>,
    /// The evidence for the opcode, which is seldom the page that documents the function. A row of the game or
    /// of an extender that has an opcode must name it.
    #[serde(default)]
    pub opcode_source: Option<Source>,
    /// What the function is called on, where the page says it. A row that says nothing may still be called on
    /// something, because its page says nothing about it.
    #[serde(default)]
    pub on: Option<On>,
    /// The parameters, in order.
    #[serde(default)]
    pub params: Vec<Param>,
    /// The values that a call may give after the parameters. Most functions take none.
    #[serde(default)]
    pub rest: Option<Rest>,
    /// The kind of the returned value.
    #[serde(deserialize_with = "returned")]
    pub returns: ValueType,
    /// What follows the parameters in compiled bytes; most functions have nothing.
    #[serde(default)]
    pub trailer: Vec<Trailer>,
    /// The evidence for the row. Required.
    pub source: Source,
    /// One sentence on what the function does.
    pub summary: String,
    /// The capabilities the body asks for. A function of values only needs none.
    #[serde(default)]
    pub needs: Vec<Capability>,
    /// Whether the function reads or writes. A row that does not say is unsorted.
    #[serde(default)]
    pub effect: Effect,
    /// Whether a body is bound to the row. A row from documentation starts without one and says nothing here;
    /// the table that binds bodies refuses a row whose word and whose body disagree.
    #[serde(default)]
    pub built: bool,
    /// The version of the table in which the row got its body. An engine with an older table answers a call with
    /// `NoBody`.
    #[serde(default)]
    pub since: Option<NonZeroU32>,
    /// Every origin that has the function. A row that does not say has the one of its group file; a row that does
    /// names that one too.
    #[serde(default, deserialize_with = "origins")]
    pub origins: Vec<Origin>,
    /// The origin of the group file, which is the one that `source` is about; filled when the file is read.
    #[serde(skip)]
    pub origin: String,
    /// The group file's stem; filled when the file is read.
    #[serde(skip)]
    pub group: String,
    /// The line of the group file on which the row begins, counted from 1; filled when the file is read, and 0 for a
    /// row that is in no file.
    #[serde(skip)]
    pub line: usize,
}

impl Function {
    /// A row made in code, with what every row must state and nothing else. It is in no group file, so its group is
    /// its origin.
    ///
    /// Whoever makes a row this way does not change when a row can say more.
    #[must_use]
    pub fn new(
        origin: &str,
        name: String,
        returns: ValueType,
        source: Source,
        summary: String,
    ) -> Self {
        Self {
            name,
            alias: Vec::new(),
            opcode: None,
            opcode_source: None,
            on: None,
            params: Vec::new(),
            rest: None,
            returns,
            trailer: Vec::new(),
            source,
            summary,
            needs: Vec::new(),
            effect: Effect::default(),
            built: false,
            since: None,
            origins: vec![Origin::new(origin)],
            origin: origin.to_owned(),
            group: origin.to_owned(),
            line: 0,
        }
    }

    /// The fewest arguments a call may pass.
    #[must_use]
    pub fn required_params(&self) -> usize {
        self.params.iter().filter(|param| !param.optional).count()
    }

    /// Every name of the function: the name of the row, and then the others.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(&self.name)
            .chain(&self.alias)
            .map(String::as_str)
    }

    /// The parameters that compiled bytes have in the block of parameters, which are all but those in the trailer.
    pub fn params_of_the_block(&self) -> impl Iterator<Item = &Param> {
        let mut params = self.params.iter();
        std::iter::from_fn(move || params.find(|param| param.encoding != Encoding::InTrailer))
    }

    /// Whether any number of values can stand behind the parameters: the format variables of a message.
    #[must_use]
    pub fn has_format_vars(&self) -> bool {
        self.trailer.contains(&Trailer::FormatVars)
    }

    /// Whether scripts may call the function by this name: one of its names, without regard to case.
    #[must_use]
    pub fn is_called(&self, name: &str) -> bool {
        self.names().any(|own| own.eq_ignore_ascii_case(name))
    }
}

/// One block event: the number a `Begin` statement carries and the names scripts use for it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockEvent {
    /// The event code of a compiled `Begin` statement.
    pub code: u16,
    /// The name scripts use. Names are compared without regard to case.
    pub name: String,
    /// The other names that scripts may use for the same event, where the documentation gives them. A row
    /// writes one name, or a list of names.
    #[serde(default, deserialize_with = "names")]
    pub alias: Vec<String>,
    /// Whether the `Begin` statement of this event carries a parameter block.
    #[serde(default)]
    pub params: bool,
    /// The evidence for the row. Required, as for a function.
    pub source: Source,
}

impl BlockEvent {
    /// Every name of the event: the name of the row, and then the others.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(&self.name)
            .chain(&self.alias)
            .map(String::as_str)
    }
}

/// One function group file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// The file's stem.
    pub name: String,
    /// Where the group's functions come from: `vanilla`, an extender's id, or `example`.
    pub origin: String,
    /// The rows.
    pub functions: Vec<Function>,
    /// The block events the group names.
    pub blocks: Vec<BlockEvent>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupFile {
    origin: String,
    #[serde(default, rename = "function")]
    functions: Vec<Spanned<Function>>,
    #[serde(default, rename = "block")]
    blocks: Vec<BlockEvent>,
}

/// A group file that cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// The group's name.
    pub group: String,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "catalogue/{}.toml: {}", self.group, self.message)
    }
}

impl std::error::Error for ParseError {}

/// Reads one group file.
///
/// # Errors
///
/// Returns a [`ParseError`] when the text is not a group file: a key is unknown or missing, a
/// word is unknown, a source has none of the allowed forms, or a row names origins and not the one of its file.
pub fn parse_group(name: &str, text: &str) -> Result<Group, ParseError> {
    let refused = |line: usize, message: &str| ParseError {
        group: name.to_owned(),
        message: format!("line {line}: {message}"),
    };
    let file: GroupFile = toml::from_str(text).map_err(|error| match error.span() {
        Some(span) => refused(line_of(text, span.start), error.message()),
        None => ParseError {
            group: name.to_owned(),
            message: error.message().to_owned(),
        },
    })?;
    let mut functions = Vec::with_capacity(file.functions.len());
    for written in file.functions {
        let line = line_of(text, written.span().start);
        let mut function = written.into_inner();
        if function.origins.is_empty() {
            function.origins.push(Origin::new(&file.origin));
        } else if !function.origins.iter().any(|one| one.id == file.origin) {
            return Err(refused(
                line,
                &format!(
                    "`{}` names its origins, and `{}`, the origin of this file, is not among them: add it, or move \
                     the row to a file of one of its origins",
                    function.name, file.origin
                ),
            ));
        }
        function.origin.clone_from(&file.origin);
        name.clone_into(&mut function.group);
        function.line = line;
        functions.push(function);
    }
    Ok(Group {
        name: name.to_owned(),
        origin: file.origin,
        functions,
        blocks: file.blocks,
    })
}

/// The line, counted from 1, that holds the byte at `offset`.
fn line_of(text: &str, offset: usize) -> usize {
    text.get(..offset).unwrap_or(text).matches('\n').count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: &str = r#"
origin = "example"

[[function]]
name = "MadeUp"
opcode = 0xFF10
returns = "nothing"
source = "synthetic"
summary = "Does nothing."
"#;

    #[test]
    fn a_group_file_is_read_with_its_origin_on_every_row() {
        let group = parse_group("made_up", ROW).expect("a group");
        assert_eq!(group.origin, "example");
        assert_eq!(group.functions[0].name, "MadeUp");
        assert_eq!(group.functions[0].origin, "example");
        assert_eq!(group.functions[0].group, "made_up");
        assert_eq!(group.functions[0].required_params(), 0);
    }

    #[test]
    fn a_row_made_in_code_is_the_row_of_a_file_that_states_no_more() {
        let text = ROW.replace("opcode = 0xFF10\n", "");
        let group = parse_group("example", &text).expect("a group");
        let made = Function::new(
            "example",
            "MadeUp".to_owned(),
            ValueType::Nothing,
            Source::Synthetic,
            "Does nothing.".to_owned(),
        );
        assert_eq!(made.line, 0);
        assert_eq!(group.functions, [Function { line: 4, ..made }]);
    }

    #[test]
    fn a_row_without_a_source_is_refused() {
        let text = ROW.replace("source = \"synthetic\"\n", "");
        let error = parse_group("made_up", &text).expect_err("no source");
        assert!(error.message.contains("source"), "{error}");
    }

    #[test]
    fn unknown_keys_unknown_types_and_bad_sources_are_refused() {
        for (from, to) in [
            ("summary = ", "sumary = "),
            ("returns = \"nothing\"", "returns = \"widget\""),
            ("source = \"synthetic\"", "source = \"a forum post\""),
            (
                "source = \"synthetic\"",
                "source = \"http://plain.example/page\"",
            ),
            ("source = \"synthetic\"", "source = \"observation:\""),
        ] {
            assert!(
                parse_group("made_up", &ROW.replace(from, to)).is_err(),
                "{to}"
            );
        }
    }

    #[test]
    fn every_source_form_reads_and_writes_back() {
        for text in [
            "synthetic",
            "https://docs.example.org/functions/MadeUp",
            "observation:made-up-adds",
            "analysis:2026-001",
        ] {
            let source = Source::parse(text).expect(text);
            assert_eq!(source.to_string(), text);
        }
    }

    #[test]
    fn optional_parameters_do_not_count_as_required() {
        let text = format!(
            "{ROW}params = [{{ name = \"a\", type = \"int\" }}, {{ name = \"b\", type = \"float\", optional = true }}]\n"
        );
        let group = parse_group("made_up", &text).expect("a group");
        assert_eq!(group.functions[0].params.len(), 2);
        assert_eq!(group.functions[0].required_params(), 1);
    }
}

#[cfg(test)]
mod encoding_tests {
    use super::*;

    const ROW: &str = r#"
origin = "example"

[[function]]
name = "MadeUp"
opcode = 0xFF10
returns = "form"
source = "synthetic"
summary = "Does nothing."
trailer = ["format_vars", "int32"]
params = [
    { name = "who", type = "form" },
    { name = "place", type = "mod_index", encoding = "enum:made_up" },
]

[[block]]
code = 7
name = "MadeUpBlock"
alias = "MadeUpStage"
params = true
source = "https://docs.example.org/blocks/MadeUpBlock"
"#;

    #[test]
    fn encodings_trailers_form_types_and_block_events_read() {
        let group = parse_group("made_up", ROW).expect("a group");
        let function = &group.functions[0];
        assert_eq!(function.returns, ValueType::Form);
        assert_eq!(function.params[0].ty, ValueType::Form);
        assert_eq!(function.params[1].ty, ValueType::ModIndex);
        assert_eq!(function.params[0].encoding, Encoding::Value);
        assert_eq!(
            function.params[1].encoding,
            Encoding::Enum("made_up".into())
        );
        assert_eq!(function.trailer, [Trailer::FormatVars, Trailer::Int32]);
        assert_eq!(group.blocks.len(), 1);
        assert_eq!(group.blocks[0].code, 7);
        assert!(group.blocks[0].params);
        assert_eq!(
            group.blocks[0].names().collect::<Vec<_>>(),
            ["MadeUpBlock", "MadeUpStage"]
        );
    }

    #[test]
    fn every_encoding_reads_and_a_bad_one_is_refused() {
        assert_eq!(Encoding::parse("value"), Some(Encoding::Value));
        assert_eq!(Encoding::parse("axis"), Some(Encoding::Axis));
        assert_eq!(Encoding::parse("string"), Some(Encoding::String));
        assert_eq!(Encoding::parse("in_trailer"), Some(Encoding::InTrailer));
        assert_eq!(
            Encoding::parse("enum:x_1"),
            Some(Encoding::Enum("x_1".into()))
        );
        for bad in ["enum:", "enum:a b", "Value", "", "enum"] {
            assert_eq!(Encoding::parse(bad), None, "{bad}");
        }
        assert!(parse_group("g", &ROW.replace("enum:made_up", "bytes")).is_err());
    }

    #[test]
    fn a_bad_trailer_or_a_block_without_a_source_is_refused() {
        assert!(parse_group("g", &ROW.replace("int32", "int64")).is_err());
        let no_source = ROW.replace(
            "source = \"https://docs.example.org/blocks/MadeUpBlock\"\n",
            "",
        );
        assert!(parse_group("g", &no_source).is_err());
        assert!(parse_group("g", &ROW.replace("code = 7", "code = 70000")).is_err());
    }
}

#[cfg(test)]
mod needs_and_effect_tests {
    use super::*;

    const ROW: &str = r#"origin = "example"

[[function]]
name = "MadeUp"
opcode = 0xFF10
returns = "nothing"
source = "synthetic"
summary = "Does nothing."
"#;

    fn row(extra: &str) -> Result<Function, ParseError> {
        parse_group("made_up", &format!("{ROW}{extra}\n"))
            .map(|mut group| group.functions.remove(0))
    }

    #[test]
    fn a_row_names_the_capabilities_it_needs() {
        let function = row("needs = [\"ui\", \"actors\"]\neffect = \"writes\"").expect("a row");
        assert_eq!(function.needs, [Capability::Ui, Capability::Actors]);
        assert_eq!(function.effect, Effect::Writes);
        // A function of values only asks for nothing.
        assert_eq!(row("effect = \"reads\"").expect("a row").needs, []);
        // Every capability and every effect reads back from the word it writes.
        for capability in Capability::ALL {
            assert_eq!(Capability::parse(capability.name()), Some(*capability));
            assert_eq!(capability.to_string(), capability.name());
        }
        for effect in Effect::ALL {
            assert_eq!(Effect::parse(effect.name()), Some(*effect));
            assert_eq!(effect.to_string(), effect.name());
            let text = format!("effect = \"{effect}\"");
            assert_eq!(row(&text).expect("a row").effect, *effect);
        }
    }

    #[test]
    fn a_row_without_an_effect_is_unsorted() {
        let function = row("").expect("a row");
        assert_eq!(function.effect, Effect::Unsorted);
        assert_eq!(function.needs, []);
        // Naming what the body needs does not sort the row.
        assert_eq!(
            row("needs = [\"log\"]").expect("a row").effect,
            Effect::Unsorted
        );
    }

    #[test]
    fn an_unknown_capability_or_effect_is_a_problem() {
        let capability = row("needs = [\"log\", \"telepathy\"]").expect_err("no such capability");
        assert!(
            capability.message.contains("`telepathy` is no capability"),
            "{capability}"
        );
        assert!(
            capability.message.contains("log, ui, sound, actors, forms"),
            "{capability}"
        );
        // The error names the line, so the row is found in a long file.
        assert!(capability.message.starts_with("line 9: "), "{capability}");
        let effect = row("effect = \"reads and writes\"").expect_err("no such effect");
        assert!(effect.message.contains("is no effect"), "{effect}");
        assert!(effect.message.starts_with("line 9: "), "{effect}");
        // The words are exact: no other case, and one word per place.
        assert!(row("effect = \"Reads\"").is_err());
        assert!(row("needs = \"ui\"").is_err());
        assert!(row("needs = [\"UI\"]").is_err());
    }

    #[test]
    fn the_line_of_an_error_is_counted_from_one_and_survives_a_bad_offset() {
        assert_eq!(line_of("a\nb\nc", 0), 1);
        assert_eq!(line_of("a\nb\nc", 2), 2);
        assert_eq!(line_of("a\nb\nc", 4), 3);
        assert_eq!(line_of("a\nb", 99), 2);
    }
}

#[cfg(test)]
mod optional_parts_tests {
    use super::*;

    const ROW: &str = r#"origin = "made-up"

[[function]]
name = "MadeUpCount"
returns = "int"
source = "https://docs.example.org/functions/MadeUpCount"
summary = "Counts something."
"#;

    fn row(extra: &str) -> Function {
        parse_group("made_up", &format!("{ROW}{extra}\n"))
            .expect("a group")
            .functions
            .remove(0)
    }

    #[test]
    fn a_row_from_documentation_needs_no_opcode_and_has_no_body() {
        let function = row("");
        assert_eq!(function.opcode, None);
        assert_eq!(function.opcode_source, None);
        assert_eq!(function.alias, [""; 0]);
        assert!(!function.built);
    }

    #[test]
    fn an_opcode_comes_with_its_own_source_and_a_built_row_says_so() {
        let function =
            row("opcode = 0x1234\nopcode_source = \"observation:made-up-opcodes\"\nbuilt = true");
        assert_eq!(function.opcode, Some(0x1234));
        assert_eq!(
            function.opcode_source,
            Some(Source::Observation("made-up-opcodes".to_owned()))
        );
        assert!(function.built);
        assert!(parse_group("g", &format!("{ROW}opcode_source = \"a forum post\"\n")).is_err());
        assert!(parse_group("g", &format!("{ROW}built = \"yes\"\n")).is_err());
    }

    #[test]
    fn a_function_is_called_by_its_name_or_its_alias_in_any_case() {
        let function = row("alias = \"muc\"");
        assert!(function.is_called("madeupcount"));
        assert!(function.is_called("MUC"));
        assert!(!function.is_called("MadeUp"));
        assert!(!row("").is_called(""));
    }

    #[test]
    fn a_row_says_what_the_function_is_called_on_and_which_form_can_be_given_instead() {
        assert_eq!(row("").on, None);
        let on = |text: &str| row(&format!("on = {text}")).on;
        let kind = FormKind::Actor;
        assert_eq!(on("\"actor\""), Some(On { kind, or: None }));
        assert_eq!(
            on("{ kind = \"actor\", or = \"who\" }"),
            Some(On {
                kind,
                or: Some("who".to_owned())
            })
        );
    }

    #[test]
    fn every_kind_of_form_reads_back_and_only_what_is_in_the_world_is_called_on() {
        for kind in FormKind::ALL {
            assert_eq!(FormKind::parse(kind.name()), Some(*kind));
        }
        let kinds = FormKind::ALL.iter().filter(|kind| kind.is_called_on());
        let words: Vec<&str> = kinds.map(|kind| kind.name()).collect();
        let in_the_world = "reference actor player container door item weapon armour";
        assert_eq!(words.join(" "), in_the_world);
    }

    #[test]
    fn nothing_is_called_on_a_form_that_is_never_in_the_world() {
        for (on, says) in [
            ("\"weather\"", "no function is called on `weather`"),
            ("{ kind = \"quest\" }", "no function is called on `quest`"),
            ("\"somebody\"", "`somebody` is no kind of form"),
            ("{ kind = \"actor\", instead = \"who\" }", "`instead`"),
            ("1", "a kind of form, such as"),
        ] {
            let error = parse_group("g", &format!("{ROW}on = {on}\n")).expect_err(on);
            assert!(error.message.contains(says), "{on}: {error}");
        }
    }

    #[test]
    fn a_form_in_a_parameter_has_a_kind_when_the_row_says_so() {
        let function = row(
            "params = [{ name = \"sky\", type = \"form\", kind = \"weather\" }, { name = \"any\", type = \"form\" }]",
        );
        let kinds: Vec<_> = function.params.iter().map(|param| param.kind).collect();
        assert_eq!(kinds, [Some(FormKind::Weather), None]);
        let unknown =
            format!("{ROW}params = [{{ name = \"sky\", type = \"form\", kind = \"storm\" }}]\n");
        let error = parse_group("g", &unknown).expect_err("no such kind");
        assert!(
            error.message.contains("lighting_template, "),
            "the error names the kinds: {error}"
        );
    }

    #[test]
    fn a_row_says_since_which_version_of_the_table_it_has_a_body() {
        assert_eq!(row("").since, None);
        let since = row("built = true\nsince = 3").since;
        assert_eq!(since.map(NonZeroU32::get), Some(3));
        assert!(parse_group("g", &format!("{ROW}since = 0\n")).is_err());
        assert!(parse_group("g", &format!("{ROW}since = \"3\"\n")).is_err());
    }
}
