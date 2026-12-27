// SPDX-License-Identifier: GPL-3.0-only

//! A made-up game for the mods of the tests, and the host around it.
//!
//! The programs are text, and [`crate::runtime`] says what a line of one does.

use std::collections::BTreeMap;

use nvdata_resolve::{FormId, LoadOrder};
use nvdata_script::{Function, parse_group};
use nvengine_codemod::{
    Budget, Caller, CodeModHost, EngineRows, GrantSet, HookId, Limits, ModFiles, News, Offer,
    Offered, Setup, Started, Turn, Usage, parse_manifest,
};
use nvsim_core::{Guarded, Level, ModId, Permission, Tick};
use nvsim_moddata::DataLimits;
use nvsim_script::{CallError, Value};

use crate::runtime::UNITS;
use crate::watched::{Journal, Watched};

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

[[function]]
name = "FormAfter"
returns = "form"
source = "synthetic"
summary = "The form with the next number, or no form. Without one it gives the first."
needs = ["world"]
effect = "reads"
built = true
params = [{ name = "which", type = "form", optional = true }]

[[function]]
name = "SetFormCount"
returns = "nothing"
source = "synthetic"
summary = "Gives a form a count."
needs = ["world"]
effect = "writes"
built = true
params = [{ name = "which", type = "form" }, { name = "count", type = "int" }]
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

/// The numbers of the forms that are there: some of the plugin, and one that was made in play.
pub const FORMS: [u64; 3] = [0x10, 0x11, 0xFF00_0010];

pub fn form(number: u64) -> FormId {
    FormId::from_u64(number).unwrap()
}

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
            ("FormAfter", [] | [Value::Form(None)]) => Ok(Value::Form(Some(form(FORMS[0])))),
            ("FormAfter", [Value::Form(Some(which))]) => {
                let next = form(which.as_u64() + 1);
                Ok(Value::Form(self.has_form(next).then_some(next)))
            }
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
        let args = match (&*row.name, args) {
            ("SetCount", args) => args,
            ("SetFormCount", [Value::Form(Some(which)), count]) => {
                let which = i64::try_from(which.as_u64()).unwrap();
                &[Value::Int(which), count.clone()]
            }
            other => panic!("the host lets no such call through: {other:?}"),
        };
        set_count(args)
    }

    fn test(&mut self, _: Caller<'_>, row: &Function, args: &[Value]) -> Result<Value, CallError> {
        match (&*row.name, args) {
            ("Last", [.., last]) => Ok(last.clone()),
            other => panic!("the host lets no such call through: {other:?}"),
        }
    }

    fn has_form(&mut self, form: FormId) -> bool {
        FORMS.contains(&form.as_u64())
    }
}

/// A manifest with this id and more lines at its end.
pub fn manifest(id: &str, more: &str) -> String {
    let interface = Offer::default().packages[nvengine_modsdk::PACKAGE].clone();
    let interface = interface.last().unwrap();
    format!(
        "schema_version = 2\nid = \"{id}\"\nname = \"Made-up mod\"\nversion = \"1.0.0\"\n\
         license = \"GPL-3.0-only\"\nruntime = \"component\"\nprogram = \"made_up.wasm\"\n\
         requires = {{ \"{}\" = \"{interface}\" }}\n{more}",
        nvengine_modsdk::PACKAGE
    )
}

/// The same manifest of a mod that was built for version 0.4 of the interface.
pub fn for_0_4(manifest: &str) -> String {
    let interface = |version| {
        format!(
            "requires = {{ \"{}\" = \"{version}\" }}",
            nvengine_modsdk::PACKAGE
        )
    };
    let older = manifest.replace(&interface("0.5.0"), &interface("0.4"));
    assert_ne!(older, manifest);
    older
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

/// What the numbers of the tests stand for. A line of a program is one step of the tests, and a real
/// runtime needs many of its own for one. It also needs some that no line asks for: they fit into what
/// is spare, so every number of the tests is right when it is rounded down.
#[derive(Debug, Clone, Copy)]
pub struct Units {
    /// The steps for one line.
    pub step: u64,
    /// What one call can take without a line.
    pub spare_steps: u64,
    /// What stands for one byte.
    pub byte: u64,
    /// What a program holds before it asks for anything.
    pub spare_bytes: u64,
}

impl Units {
    const fn steps(self, lines: u64, calls: u64) -> u64 {
        lines * self.step + calls * self.spare_steps
    }

    const fn bytes(self, bytes: u64) -> u64 {
        bytes * self.byte + self.spare_bytes
    }

    /// The cost in the numbers of the tests.
    pub fn usage(self, usage: Usage) -> Usage {
        let mut usage = usage;
        usage.cost.steps /= self.step;
        usage.cost.memory_bytes /= self.byte;
        usage
    }

    /// The words with the numbers of the tests in them.
    pub fn words(self, text: &str) -> String {
        let more = "more than ";
        let mut parts = text.split(more);
        let first = parts.next().unwrap_or_default().to_owned();
        parts.fold(first, |words, part| {
            let digits = part.chars().take_while(char::is_ascii_digit).count();
            let (number, rest) = part.split_at(digits);
            let unit = match rest {
                rest if rest.starts_with(" steps") => self.step,
                rest if rest.starts_with(" bytes of memory") => self.byte,
                _ => 1,
            };
            let number = number.parse::<u64>().unwrap() / unit;
            format!("{words}{more}{number}{rest}")
        })
    }
}

/// Limits that a few steps reach.
pub const SMALL: Limits = Limits {
    call: Budget {
        steps: UNITS.steps(10, 1),
        memory_bytes: UNITS.bytes(100),
        commands: 2,
        calls: 4,
    },
    tick: Budget {
        steps: UNITS.steps(30, 2),
        memory_bytes: UNITS.bytes(100),
        commands: 3,
        calls: 12,
    },
    migrate: Budget {
        steps: UNITS.steps(10, 1),
        memory_bytes: UNITS.bytes(100),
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
    runtime: &mut Watched,
    granted: &BTreeMap<ModId, GrantSet>,
    profile: &[Files<'_>],
) -> Started<SetCount> {
    let plugins = &["Made Up.esm"];
    start_with(runtime, offer(), plugins, granted, profile, "a page")
}

/// Starts a host for any game, with mods that all came from the same place.
pub fn start_with<C>(
    runtime: &mut Watched,
    offer: Offer,
    plugins: &[&str],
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
        plugins: &LoadOrder::from_names(plugins.iter().copied()).unwrap(),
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
        Self::on(Watched::default(), profile)
    }

    pub fn on(mut runtime: Watched, profile: &[Files<'_>]) -> Self {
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
    let notes = turn.notes.iter();
    notes.map(|note| UNITS.words(&note.to_string())).collect()
}
