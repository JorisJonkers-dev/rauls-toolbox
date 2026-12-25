// SPDX-License-Identifier: GPL-3.0-only

//! What a mod is written with: the types of `mod.wit` as those of Rust, what the engine offers and
//! what a mod has.
//!
//! Nothing here belongs to WebAssembly, so a mod can be tested like any other Rust code. The macro
//! [`export_mod!`](crate::export_mod) makes the program out of it.

/// A value that crosses the border. NaN never does, and `-0.0` arrives as `0.0`.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Value {
    /// Nothing.
    #[default]
    Nothing,
    /// A whole number.
    Int(i64),
    /// A number with a fraction.
    Float(f64),
    /// Text.
    Text(String),
}

impl From<i64> for Value {
    fn from(int: i64) -> Self {
        Self::Int(int)
    }
}

impl From<f64> for Value {
    fn from(float: f64) -> Self {
        Self::Float(float)
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

/// The ticket of a call that writes. The answer comes under it, with a later [`News`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ticket(pub u64);

/// What a call gave.
#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    /// The row reads, and this is its value.
    Value(Value),
    /// The row writes. Until its answer comes the mod still sees how it was.
    Ticket(Ticket),
}

/// What became of a call that writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// It was applied.
    Applied {
        /// The tick in which it was applied.
        tick: u64,
        /// The form that it made, when it made one.
        created: Option<u64>,
    },
    /// It was refused, and this is why.
    Refused(String),
    /// The mod sent more in one tick than it may. Nobody looked at it.
    Dropped,
}

/// Something that happened.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Its kind: a number that [`Engine::event_number`] gives.
    pub kind: u32,
    /// The tick in which it happened.
    pub tick: u64,
    /// The form that it is about.
    pub about: Option<u64>,
    /// What there is to say about it.
    pub values: Vec<Value>,
}

/// A row that changed.
#[derive(Debug, Clone, PartialEq)]
pub struct RowChange {
    /// Its kind: a number that [`Engine::row_number`] gives.
    pub kind: u32,
    /// The form that it is about.
    pub form: u64,
    /// Whether the row is new.
    pub added: bool,
    /// The row as it is now. Without values it is gone.
    pub values: Option<Vec<Value>>,
}

/// What a mod is told after a tick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct News {
    /// The tick that was just made.
    pub tick: u64,
    /// What became of the calls that write.
    pub answers: Vec<(Ticket, Answer)>,
    /// The events of the manifest's subscriptions, the oldest first.
    pub events: Vec<Event>,
    /// The changes of the manifest's projections, the oldest first. A row that changed more than
    /// once is here once, as it is now.
    pub changes: Vec<RowChange>,
    /// Something happened that the mod will never be told. It has to read how things are now.
    pub missing: bool,
    /// Not everything fitted. The rest comes with the next tick.
    pub more: bool,
}

/// A value that the mod keeps, for [`Mod::migrate`].
#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    /// The name that a manifest declares.
    pub name: String,
    /// What the value is about: nothing for the game, or a form. The number is no form and counts
    /// for this one call. It says which values belong together.
    pub about: Option<u32>,
    /// The value.
    pub value: Value,
}

/// What the engine offers to a mod. The rows of the function table have functions of their own in
/// [`rows`](crate::rows).
pub trait Engine {
    /// Calls a row of the function table by its number.
    ///
    /// # Errors
    ///
    /// Returns why the call was refused. The mod goes on.
    fn call(&mut self, function: u32, arguments: &[Value]) -> Result<Reply, String>;

    /// Writes a line for the author of the mod into the run log. It needs `log.write`.
    ///
    /// # Errors
    ///
    /// Returns why the line was refused.
    fn log(&mut self, line: &str) -> Result<(), String>;

    /// The number of a row by its name, or of a function `<mod>:<function>` of this mod or of one
    /// that it needs.
    fn function_number(&mut self, name: &str) -> Option<u32>;

    /// The number of a kind of event that the manifest names.
    fn event_number(&mut self, name: &str) -> Option<u32>;

    /// The number of a kind of row that the manifest names.
    fn row_number(&mut self, name: &str) -> Option<u32>;

    /// The number of a hook that the manifest names.
    fn hook_number(&mut self, name: &str) -> Option<u32>;
}

/// What a mod has. A mod writes the functions that its manifest names, and the others do nothing.
///
/// There is no `self`: the memory of a mod is cleared before every tick. What has to last is kept
/// through the rows for the data of a mod, such as
/// [`set_mod_data_int`](crate::rows::set_mod_data_int).
pub trait Mod {
    /// Is told what happened in a tick.
    fn on_events(engine: &mut dyn Engine, news: News) {
        let _ = (engine, news);
    }

    /// Changes a value inside a rule. It can only read, and its value has to have the type of the
    /// one that came in.
    fn on_hook(engine: &mut dyn Engine, hook: u32, input: Value) -> Value {
        let _ = (engine, hook);
        input
    }

    /// Runs a function that the manifest of the mod declares.
    fn call_function(engine: &mut dyn Engine, function: u32, arguments: Vec<Value>) -> Value {
        let _ = (engine, function, arguments);
        Value::Nothing
    }

    /// Makes the data for the schema of this version out of that of an older one. What it does not
    /// give is gone. It gives back everything when the mod does not write it.
    fn migrate(engine: &mut dyn Engine, old_schema: u32, old: Vec<Kept>) -> Vec<Kept> {
        let _ = (engine, old_schema);
        old
    }
}
