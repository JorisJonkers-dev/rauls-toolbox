// SPDX-License-Identifier: GPL-3.0-only

//! A made-up runtime, and a made-up game for its mods.
//!
//! A program of the runtime is text. A line in brackets starts the part for one entry point, and
//! every other line is one step of work:
//!
//! | Line | Does |
//! | --- | --- |
//! | `work <n>`, `hold <n>` | Uses n more steps; holds n bytes |
//! | `fail <words>` | Traps |
//! | `call <row> <values>` | Calls a row by its name, or `#` and its number, and keeps its value as `last` |
//! | `log <words>` | Logs a line |
//! | `remember` | Adds one to a number in the memory of the mod |
//! | `give <value>` | Returns this value |
//! | `take <old> <new>` | In `[migrate]`: gives everything that was kept under one name under another |
//! | `add <number> <name> <value>` | In `[migrate]`: gives this value, for the game with the number `game` |
//!
//! A runtime that is `lax` counts, and never stops a mod itself.
//!
//! A value is a number, `nan`, `long` for a text that is too long, `nothing`, `input` for the value
//! that came in, `last`, or a word. What a mod sees goes into the journal of the runtime.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::rc::Rc;

use nvdata_resolve::LoadOrder;
use nvdata_script::{Function, parse_group};
use nvengine_codemod::{
    Budget, Caller, CodeModHost, Cost, Delivery, EngineRows, FunctionId, GrantSet, HookId,
    HostCalls, KeptValue, Limits, MOST_TEXT_BYTES, Manifest, ModFiles, ModInstance, ModRuntime,
    Names, News, Offer, Offered, Ran, Refused, Reply, Setup, Started, Trap, Turn, parse_manifest,
};
use nvsim_core::{Answer, Guarded, Level, ModId, Permission, Tick};
use nvsim_moddata::DataLimits;
use nvsim_script::{CallError, Value};

/// What the mods of a runtime saw, one line each, with the mod in front.
pub type Journal = Rc<RefCell<Vec<String>>>;

#[derive(Default)]
pub struct MadeUpRuntime {
    pub lax: bool,
    pub journal: Journal,
}

struct MadeUpMod {
    id: String,
    parts: BTreeMap<String, Vec<String>>,
    functions: BTreeMap<String, FunctionId>,
    /// The memory of the mod.
    remembers: u64,
    /// What it kept, and what it makes of that, while it migrates.
    old: Vec<KeptValue>,
    new: Vec<KeptValue>,
    lax: bool,
    journal: Journal,
}

impl ModRuntime for MadeUpRuntime {
    fn load(
        &mut self,
        manifest: &Manifest,
        program: &[u8],
        names: &Names<'_>,
        budget: Budget,
    ) -> Ran<Box<dyn ModInstance>> {
        let Ok(text) = std::str::from_utf8(program) else {
            let trap = Trap::Failed("the program is not text".to_owned());
            return Ran {
                cost: Cost::default(),
                result: Err(trap),
            };
        };
        let mut parts: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut part = "events".to_owned();
        for line in text.lines() {
            match line
                .strip_prefix('[')
                .and_then(|line| line.strip_suffix(']'))
            {
                Some(name) => name.clone_into(&mut part),
                None => parts.entry(part.clone()).or_default().push(line.to_owned()),
            }
        }
        let functions = names.functions.iter();
        let mut loaded = MadeUpMod {
            id: manifest.id.to_string(),
            parts,
            functions: functions
                .map(|(name, id)| ((*name).to_owned(), *id))
                .collect(),
            remembers: 0,
            old: Vec::new(),
            new: Vec::new(),
            lax: self.lax,
            journal: Rc::clone(&self.journal),
        };
        let ran = loaded.run("load", &Value::Nothing, None, budget);
        Ran {
            cost: ran.cost,
            result: ran.result.map(|_| Box::new(loaded) as Box<dyn ModInstance>),
        }
    }
}

impl MadeUpMod {
    fn see(&self, what: &str) {
        self.journal
            .borrow_mut()
            .push(format!("{}: {what}", self.id));
    }

    /// The number behind a name, or one that no row has.
    fn function(&self, name: &str) -> FunctionId {
        let number = name.strip_prefix('#');
        let number = number.map(|number| FunctionId(number.parse().unwrap()));
        let known = || self.functions.get(name).copied();
        number.or_else(known).unwrap_or(FunctionId(u32::MAX))
    }

    fn run(
        &mut self,
        part: &str,
        input: &Value,
        mut host: Option<&mut dyn HostCalls>,
        budget: Budget,
    ) -> Ran<Value> {
        let mut cost = Cost::default();
        let mut last = Value::Nothing;
        let mut given = Value::Nothing;
        let value = |word: &str, last: &Value| match word {
            "input" => input.clone(),
            "last" => last.clone(),
            "nothing" => Value::Nothing,
            "nan" => Value::Float(f64::NAN),
            "long" => Value::Text("x".repeat(MOST_TEXT_BYTES + 1)),
            word => match (word.parse(), word.parse()) {
                (Ok(int), _) => Value::Int(int),
                (_, Ok(float)) => Value::Float(float),
                _ => Value::Text(word.to_owned()),
            },
        };
        let steps = self.parts.get(part).cloned().unwrap_or_default();
        for step in steps {
            cost.steps += 1;
            let (verb, rest) = step.split_once(' ').unwrap_or((&step, ""));
            match (verb, &mut host) {
                ("work", _) => cost.steps += rest.parse::<u64>().unwrap(),
                ("hold", _) => cost.memory_bytes += rest.parse::<u64>().unwrap(),
                ("fail", _) => {
                    let result = Err(Trap::Failed(rest.to_owned()));
                    return Ran { cost, result };
                }
                ("give", _) => given = value(rest, &last),
                ("take", _) => {
                    let (from, to) = rest.split_once(' ').unwrap();
                    let taken = self.old.iter().filter(|kept| kept.name == from);
                    let taken = taken.map(|kept| KeptValue {
                        name: to.to_owned(),
                        ..kept.clone()
                    });
                    self.new.extend(taken);
                }
                ("add", _) => {
                    let mut words = rest.split(' ');
                    let mut word = || words.next().unwrap();
                    self.new.push(KeptValue {
                        about: word().parse().ok(),
                        name: word().to_owned(),
                        value: value(word(), &last),
                    });
                }
                ("remember", _) => {
                    self.remembers += 1;
                    self.see(&format!("remembers {}", self.remembers));
                }
                ("log", Some(host)) => {
                    if let Err(refused) = host.log(cost.steps, rest) {
                        self.see(&format!("refused: {refused}"));
                    }
                }
                ("call", Some(host)) => {
                    let mut words = rest.split(' ');
                    let name = words.next().unwrap();
                    let args = words.map(|word| value(word, &last)).collect();
                    match host.call(cost.steps, self.function(name), args) {
                        Ok(Reply::Value(value)) => {
                            self.see(&format!("{name} = {value:?}"));
                            last = value;
                        }
                        Ok(Reply::Ticket(ticket)) => {
                            self.see(&format!("{name} = ticket {}", ticket.0));
                        }
                        Err(Refused::Stopped(over)) if !self.lax => {
                            let result = Err(Trap::OverBudget(over));
                            return Ran { cost, result };
                        }
                        Err(refused) => self.see(&format!("refused: {refused}")),
                    }
                }
                (verb, _) => panic!("there is no step `{verb}` here"),
            }
            if let Some(over) = cost.over(budget).filter(|_| !self.lax) {
                let result = Err(Trap::OverBudget(over));
                return Ran { cost, result };
            }
        }
        let result = Ok(given);
        Ran { cost, result }
    }
}

/// A delivery in one line.
fn told(delivery: &Delivery) -> String {
    let mut line = format!("tick {}", delivery.tick);
    for (ticket, answer) in &delivery.answers {
        let answer = match answer {
            Answer::Applied { tick, .. } => format!("applied in {tick}"),
            Answer::Refused(refusal) => format!("refused, {refusal}"),
            Answer::Dropped => "dropped".to_owned(),
        };
        let _ = write!(line, "; ticket {} {answer}", ticket.0);
    }
    for record in &delivery.events {
        let _ = write!(line, "; event {:?}", record.event.values);
    }
    for change in &delivery.changes {
        let _ = write!(line, "; row {:?}", change.change);
    }
    for (mark, set) in [("missing", delivery.missing), ("more", delivery.more)] {
        if set {
            let _ = write!(line, "; {mark}");
        }
    }
    line
}

impl ModInstance for MadeUpMod {
    fn clear(&mut self) {
        self.remembers = 0;
    }

    fn on_events(
        &mut self,
        delivery: &Delivery,
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<()> {
        self.see(&told(delivery));
        let ran = self.run("events", &Value::Nothing, Some(host), budget);
        Ran {
            cost: ran.cost,
            result: ran.result.map(|_| ()),
        }
    }

    fn on_hook(
        &mut self,
        _: HookId,
        input: &Value,
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Value> {
        self.run("hook", input, Some(host), budget)
    }

    fn call_function(
        &mut self,
        function: FunctionId,
        args: &[Value],
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Value> {
        let own = self.functions.iter().find(|(_, id)| **id == function);
        let (_, name) = own.unwrap().0.split_once(':').unwrap();
        let name = name.to_owned();
        self.run(
            &name,
            args.first().unwrap_or(&Value::Nothing),
            Some(host),
            budget,
        )
    }

    fn migrate(
        &mut self,
        from: u32,
        old: &[KeptValue],
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Vec<KeptValue>> {
        self.see(&format!("migrates from {from}: {}", kept(old)));
        self.old = old.to_vec();
        self.new.clear();
        let ran = self.run("migrate", &Value::Nothing, Some(host), budget);
        let new = std::mem::take(&mut self.new);
        Ran {
            cost: ran.cost,
            result: ran.result.map(|_| new),
        }
    }
}

/// What a mod kept, in one line.
fn kept(old: &[KeptValue]) -> String {
    let each = old.iter().map(|kept| {
        let about = kept
            .about
            .map_or("game".to_owned(), |about| about.to_string());
        format!("{about} {} {:?}", kept.name, kept.value)
    });
    each.collect::<Vec<_>>().join(", ")
}

/// The rows of the made-up engine: forms that hold a count, which is a number of the script.
const ROWS: &str = r#"
origin = "example"

[[function]]
name = "CountOf"
returns = "int"
source = "synthetic"
summary = "The count of a form."
needs = ["world"]
effect = "reads"
built = true
params = [{ name = "which", type = "int" }]

[[function]]
name = "SetCount"
returns = "nothing"
source = "synthetic"
summary = "Gives a form a count."
needs = ["world"]
effect = "writes"
built = true
params = [{ name = "which", type = "int" }, { name = "count", type = "int" }]

[[function]]
name = "Broken"
returns = "float"
source = "synthetic"
summary = "Gives what is no number."
effect = "reads"
built = true
params = [{ name = "of", type = "float", optional = true }]

[[function]]
name = "TakeCount"
returns = "int"
source = "synthetic"
summary = "Takes a count and returns it."
needs = ["world"]
effect = "both"
built = true

[[function]]
name = "Unsorted"
returns = "nothing"
source = "synthetic"
summary = "Nobody said what it does."
built = true

[[function]]
name = "Careless"
returns = "nothing"
source = "synthetic"
summary = "Writes, and does not say what it needs."
effect = "writes"
built = true
"#;

/// The rows of [`ROWS`].
pub fn rows() -> Vec<Function> {
    parse_group("made_up", ROWS).expect("rows").functions
}

pub const READ: Permission = Permission::new("world", Level::Read);
pub const WRITE: Permission = Permission::new("world", Level::Write);

/// The one command of the made-up game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetCount {
    pub which: i64,
    pub count: i64,
}

impl Guarded for SetCount {
    fn permission(&self) -> Permission {
        WRITE
    }
}

/// What the rows read: every form has the double of its number as its count.
pub struct Doubles;

/// The command of the row `SetCount`.
pub fn set_count(args: &[Value]) -> Result<SetCount, CallError> {
    match args {
        [Value::Int(which), _] if *which < 0 => {
            Err(CallError::Failed("there is no such form".to_owned()))
        }
        [Value::Int(which), Value::Int(count)] => Ok(SetCount {
            which: *which,
            count: *count,
        }),
        _ => panic!("the host lets no such arguments through: {args:?}"),
    }
}

impl EngineRows<SetCount> for Doubles {
    fn read(&mut self, _: Caller<'_>, row: &Function, args: &[Value]) -> Result<Value, CallError> {
        match (&*row.name, args) {
            ("CountOf", [Value::Int(which)]) => Ok(Value::Int(2 * which)),
            ("Broken", _) => Ok(Value::Float(f64::NAN)),
            other => panic!("the host lets no such call through: {other:?}"),
        }
    }

    fn command(
        &mut self,
        _: Caller<'_>,
        row: &Function,
        args: &[Value],
    ) -> Result<SetCount, CallError> {
        assert_eq!(row.name, "SetCount");
        set_count(args)
    }
}

/// A manifest with this id and more lines at its end.
pub fn manifest(id: &str, more: &str) -> String {
    let interface = Offer::default().packages[nvengine_modsdk::PACKAGE].clone();
    format!(
        "schema_version = 2\nid = \"{id}\"\nname = \"Made-up mod\"\nversion = \"1.0.0\"\n\
         license = \"GPL-3.0-only\"\nruntime = \"component\"\nprogram = \"made_up.wasm\"\n\
         requires = {{ \"{}\" = \"{interface}\" }}\n{more}",
        nvengine_modsdk::PACKAGE
    )
}

/// A manifest that asks for everything that the made-up engine has.
pub fn asks_for_all(id: &str, more: &str) -> String {
    let all = "permissions = [\"world.read\", \"world.write\", \"log.write\"]\n\
               hooks = [\"weight\"]\n\
               [[subscription]]\nkind = \"counted\"\n\
               [[projection]]\nkind = \"counts\"\n\
               [[function]]\nname = \"Half\"\nsummary = \"\"\nreturns = \"float\"\n\
               params = [{ name = \"of\", type = \"float\" }]\n";
    manifest(id, &format!("{all}{more}"))
}

pub fn id(id: &str) -> ModId {
    id.parse().unwrap()
}

/// What the made-up engine offers.
pub fn offer() -> Offer {
    let offered = |name, permission| vec![Offered { name, permission }];
    Offer {
        rows: rows(),
        events: offered("counted", READ),
        projections: offered("counts", READ),
        hooks: offered("weight", WRITE),
        ..Offer::default()
    }
}

/// Limits that a few steps reach.
pub const SMALL: Limits = Limits {
    call: Budget {
        steps: 10,
        memory_bytes: 100,
        commands: 2,
        calls: 4,
    },
    tick: Budget {
        steps: 30,
        memory_bytes: 100,
        commands: 3,
        calls: 12,
    },
    migrate: Budget {
        steps: 10,
        memory_bytes: 100,
        commands: 0,
        calls: 4,
    },
    nesting: 1,
    delivery: 4,
    lines: 4,
    failures: 3,
    failures_within: 10,
    data: DataLimits {
        values: 3,
        bytes: 60,
    },
};

/// One mod of a Profile: a manifest and a program.
pub type Files<'a> = (String, &'a [u8]);

/// The grants of a player who agreed to everything that these mods ask for.
pub fn agreed(profile: &[Files<'_>]) -> BTreeMap<ModId, GrantSet> {
    let read = profile.iter().filter_map(|(manifest, program)| {
        let manifest = parse_manifest(manifest).ok()?;
        Some((manifest.id.clone(), GrantSet::of(&manifest, program)))
    });
    read.collect()
}

/// Starts a host with these grants.
pub fn start(
    runtime: &mut MadeUpRuntime,
    granted: &BTreeMap<ModId, GrantSet>,
    profile: &[Files<'_>],
) -> Started<SetCount> {
    start_with(runtime, offer(), granted, profile, "a page")
}

/// Starts a host for any game, with mods that all came from the same place.
pub fn start_with<C>(
    runtime: &mut MadeUpRuntime,
    offer: Offer,
    granted: &BTreeMap<ModId, GrantSet>,
    profile: &[Files<'_>],
    came_from: &str,
) -> Started<C> {
    let files = profile.iter();
    let profile: Vec<ModFiles<'_>> = files
        .map(|(manifest, program)| ModFiles {
            manifest,
            program,
            came_from,
        })
        .collect();
    let setup = Setup {
        offer,
        plugins: &LoadOrder::from_names(["Made Up.esm"]).unwrap(),
        granted,
        limits: SMALL,
        profile: &profile,
    };
    CodeModHost::start(runtime, &setup)
}

/// A host whose mods are all loaded, in its first tick, with what they saw.
pub struct Running {
    pub host: CodeModHost<SetCount>,
    pub journal: Journal,
}

impl Running {
    pub fn new(profile: &[Files<'_>]) -> Self {
        Self::on(MadeUpRuntime::default(), profile)
    }

    pub fn on(mut runtime: MadeUpRuntime, profile: &[Files<'_>]) -> Self {
        let started = start(&mut runtime, &agreed(profile), profile);
        assert_eq!((started.not_loaded, started.renewed), (vec![], vec![]));
        let mut host = started.host;
        host.begin(Tick(1));
        let journal = runtime.journal;
        Self { host, journal }
    }

    /// What the mods saw since the last time.
    pub fn saw(&self) -> Vec<String> {
        self.journal.take()
    }

    /// Delivers the news after a tick, and starts the next one.
    pub fn deliver(&mut self, news: &News<'_>) -> Turn<SetCount> {
        let turn = self.host.deliver(&mut Doubles, news);
        let next = self.next_tick();
        self.host.begin(next);
        turn
    }

    fn next_tick(&self) -> Tick {
        self.host.tick().next()
    }

    /// Lets the mods answer the one hook there is.
    pub fn hook(&mut self, input: f64) -> nvengine_codemod::HookResult {
        self.host
            .run_hook(&mut Doubles, HookId(0), Value::Float(input))
    }

    /// Calls the function of a mod by the name of its row.
    pub fn function(&mut self, name: &str, input: f64) -> Result<Value, CallError> {
        let mut functions = self.host.functions();
        let (function, _) = functions.find(|(_, row)| row.name == name).expect(name);
        drop(functions);
        self.host
            .call_function(&mut Doubles, function, &[Value::Float(input)])
    }
}

/// The notes of a turn, as text.
pub fn notes<C>(turn: &Turn<C>) -> Vec<String> {
    turn.notes.iter().map(ToString::to_string).collect()
}
