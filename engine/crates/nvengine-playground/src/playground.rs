// SPDX-License-Identifier: GPL-3.0-only

//! What a test does with the world, in the order in which it says so.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use nvdata_resolve::{FormId, FormKey, LoadOrder};
use nvengine_codemod::{
    CodeModHost, EngineRows, GrantSet, LoadedMod, ModFiles, ModRuntime, ModStatus, News, Offer,
    Setup, Turn, Usage, What, data_rows, parse_manifest,
};
use nvengine_codemod_wasm::WasmRuntime;
use nvengine_modsdk::guest::{self, Mod};
use nvsim_core::{Answer, EventRecord, EventSeq, ModId};
use nvsim_moddata::{DataValue, ModData, kept};
use nvsim_script::{ScriptEvent, Value};
use nvsim_testkit::Plugins;

use crate::came::{Came, in_words};
use crate::event::{Event, offered};
use crate::moment::Moment;
use crate::native::Native;
use crate::scene::{Scene, object, player, words};
use crate::things;
use crate::values::{to_guest, to_guest_form, to_host};
use crate::world::{Command, World};

/// How much of what was said a failure repeats.
const REPEATED: usize = 12;

/// A small made-up world with one mod in it, or with none.
///
/// Nothing happens by itself: a tick is made when [`Playground::tick`] says so. What a test does between two ticks
/// happens at once and belongs to the next one, so a mod is told of it when that is made. What the mod asks for then
/// comes with the tick after it, as in a game.
pub struct Playground {
    pub(crate) world: World,
    plugins: Plugins,
    host: CodeModHost<Command>,
    /// The mod that is played.
    id: Option<ModId>,
    /// Up to where the mod was told what happened.
    told: EventSeq,
    /// What the things that the test placed are called, and how many there are of each kind.
    names: BTreeMap<FormId, String>,
    placed: BTreeMap<String, u32>,
    lines: Vec<Line>,
    messages: Vec<Message>,
    /// Every tick, for one of two runs that are compared.
    pub(crate) moments: Option<Vec<Moment>>,
}

/// A message that somebody showed to the player.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    /// The tick in which it was shown.
    pub tick: u64,
    /// Which one: a form of a plugin, which has the text.
    pub message: guest::FormId,
    /// The values that go into its text.
    pub values: Vec<guest::Value>,
}

/// A line of the mod, or one of the game about it.
struct Line {
    tick: u64,
    by_mod: bool,
    text: String,
}

impl Scene {
    /// The world of this scene with this mod, as it was compiled into the test. `manifest` is the text of its
    /// `mod.toml`. The mod has everything that it asks for there.
    ///
    /// # Errors
    ///
    /// Returns why the engine would not load the mod.
    pub fn play<M: Mod + 'static>(&self, manifest: &str) -> Result<Playground, String> {
        self.start(&mut Native::<M>::default(), Some((manifest, b"")))
    }

    /// The same with the program of a mod, in the sandbox and with the limits that a player has.
    ///
    /// # Errors
    ///
    /// Returns why the engine would not load the mod.
    pub fn play_program(&self, manifest: &str, program: &[u8]) -> Result<Playground, String> {
        let mut runtime = WasmRuntime::new().map_err(|error| error.to_string())?;
        self.play_on(&mut runtime, manifest, program)
    }

    /// The same on a runtime that is there already, such as one that knows the interpreter of a language.
    ///
    /// # Errors
    ///
    /// Returns why the engine would not load the mod.
    pub fn play_on(
        &self,
        runtime: &mut dyn ModRuntime,
        manifest: &str,
        program: &[u8],
    ) -> Result<Playground, String> {
        self.start(runtime, Some((manifest, program)))
    }

    /// The world without a mod. The scripts of the plugins run.
    ///
    /// # Panics
    ///
    /// Panics when the host does not start without a mod, which is a fault in this crate.
    #[must_use]
    pub fn play_without_mod(&self) -> Playground {
        let started = self.start(&mut Native::<NoMod>::default(), None);
        started.expect("there is no mod that could be refused")
    }

    fn start(
        &self,
        runtime: &mut dyn ModRuntime,
        files: Option<(&str, &[u8])>,
    ) -> Result<Playground, String> {
        let plugins = self.plugins();
        let mut world = World::new(self, &plugins);
        // The player agrees to everything that the mod asks for. One that cannot be read is refused below.
        let manifest = files.and_then(|(manifest, _)| parse_manifest(manifest).ok());
        let granted = manifest.iter().zip(files);
        let granted = granted
            .map(|(manifest, (_, program))| (manifest.id.clone(), GrantSet::of(manifest, program)));
        let profile = files.map(|(manifest, program)| ModFiles {
            manifest,
            program,
            came_from: "a test",
        });
        let started = CodeModHost::start(
            runtime,
            &Setup {
                offer: offer(&world),
                plugins: plugins.order(),
                granted: &granted.collect(),
                limits: self.limits(),
                profile: profile.as_slice(),
            },
        );
        if let Some(refused) = started.not_loaded.first() {
            return Err(refused.to_string());
        }
        let mut host = started.host;
        // The mod has its data before the first tick, so a test can call a function of it at once.
        let nothing = ModData::default();
        let opened = host.open_data(&mut world, &nothing, &[].into());
        let opened = opened.commands.into_iter();
        let answers: Vec<_> = opened.map(|command| world.apply(command)).collect();
        let answers = &answers;
        let turn = host.deliver(
            &mut world,
            &News {
                answers,
                ..News::default()
            },
        );
        let left_out = world.left_out().iter().map(|left_out| Line {
            tick: 0,
            by_mod: false,
            text: format!("the game does not read this: {left_out}"),
        });
        let lines = left_out.collect();
        let mut playground = Playground {
            world,
            plugins,
            host,
            id: manifest.map(|manifest| manifest.id),
            told: EventSeq(0),
            names: BTreeMap::from([(player(), "the player".to_owned())]),
            placed: BTreeMap::new(),
            lines,
            messages: Vec::new(),
            moments: None,
        };
        // The mod was given its data, and has nothing to be told of that.
        playground.told = playground.world.events_since(EventSeq(0)).1;
        playground.hear(turn)?;
        Ok(playground)
    }
}

/// What a playground without a mod is started with.
struct NoMod;

impl Mod for NoMod {}

/// What this world has for a mod: the functions with a body, and the events.
fn offer(world: &World) -> Offer {
    let functions = world.functions();
    let rows = functions.catalogue().functions();
    let rows = rows.filter(|row| functions.is_built(&row.name)).cloned();
    Offer {
        rows: data_rows().into_iter().chain(rows).collect(),
        events: offered(),
        ..Offer::default()
    }
}

impl Playground {
    /// A new world with this mod, as [`Scene::play`] makes it.
    ///
    /// # Panics
    ///
    /// Panics with the reason when the engine would not load the mod.
    #[must_use]
    #[track_caller]
    pub fn with_mod<M: Mod + 'static>(manifest: &str) -> Self {
        match Scene::new().play::<M>(manifest) {
            Ok(playground) => playground,
            Err(why) => panic!("{why}"),
        }
    }

    /// A new world with this program of a mod, as [`Scene::play_program`] makes it.
    ///
    /// # Panics
    ///
    /// Panics with the reason when the engine would not load the mod.
    #[must_use]
    #[track_caller]
    pub fn with_program(manifest: &str, program: &[u8]) -> Self {
        match Scene::new().play_program(manifest, program) {
            Ok(playground) => playground,
            Err(why) => panic!("{why}"),
        }
    }

    /// A new world without a mod.
    #[must_use]
    pub fn without_mod() -> Self {
        Scene::new().play_without_mod()
    }

    /// The last tick that was made. It is 0 before the first.
    #[must_use]
    pub const fn now(&self) -> u64 {
        self.world.tick().0
    }

    /// Makes one tick: what the mod asked for happens, then the scripts of the plugins run, and then the mod is told what
    /// happened since the tick before.
    ///
    /// # Panics
    ///
    /// Panics when the mod fails, like [`Playground::try_tick`].
    #[track_caller]
    pub fn tick(&mut self) {
        if let Err(why) = self.try_tick() {
            panic!("{why}");
        }
    }

    /// The same for a test that wants to see how the mod fails.
    ///
    /// # Errors
    ///
    /// Returns the tick, why the mod failed, what it did cost in that tick, and what was said until then. The tick was
    /// made all the same, and the game would go on.
    pub fn try_tick(&mut self) -> Result<(), String> {
        self.host.begin(self.world.tick().next());
        let before = self.moments.is_some().then(|| self.seen());
        let answers = self.world.step();
        let (happened, told) = self.world.events_since(self.told);
        self.told = told;
        if let Some(before) = before {
            let mut own = self.kept();
            let events = self.happened(&happened, &mut own);
            let moment = Moment {
                tick: self.now(),
                hash: self.world.hash(),
                stores: self.digests(),
                before,
                after: self.seen(),
                events,
                own,
            };
            self.moments.get_or_insert_default().push(moment);
        }
        self.show(&happened);
        for answer in &answers {
            let why = match &answer.answer {
                Answer::Applied { .. } => continue,
                Answer::Refused(why) => format!("the game refused what the mod sent: {why}"),
                Answer::Dropped => "the mod sent too much, and this is dropped".to_owned(),
            };
            self.say(false, why);
        }
        let events = happened.into_iter().filter_map(|record| {
            Some(EventRecord {
                tick: record.tick,
                seq: record.seq,
                cause: record.cause,
                event: record.event.told()?,
                origin: record.origin,
            })
        });
        let events: Vec<_> = events.collect();
        let news = News {
            events: &events,
            answers: &answers,
            ..News::default()
        };
        let turn = self.host.deliver(&mut self.world, &news);
        self.hear(turn)
    }

    /// Keeps the messages among what happened.
    fn show(&mut self, happened: &[EventRecord<Event>]) {
        for record in happened {
            if let Event::Script(ScriptEvent::MessageShown(shown)) = &record.event {
                self.messages.push(Message {
                    tick: record.tick.0,
                    message: to_guest_form(shown.message),
                    values: shown.args.iter().cloned().map(to_guest).collect(),
                });
            }
        }
    }

    fn say(&mut self, by_mod: bool, text: String) {
        let tick = self.now();
        self.lines.push(Line { tick, by_mod, text });
    }

    /// Takes what a call into the mod left behind, and says whether the mod failed.
    fn hear(&mut self, turn: Turn<Command>) -> Result<(), String> {
        for command in turn.commands {
            self.world.send(command);
        }
        let mut failed = String::new();
        for note in turn.notes {
            match note.what {
                What::Said(line) => self.say(true, line),
                what @ (What::NotLogged(_) | What::NoPlugin(_)) => {
                    self.say(false, what.to_string());
                }
                what => {
                    let _ = write!(failed, "\n{what}");
                }
            }
        }
        if failed.is_empty() {
            return Ok(());
        }
        let Usage {
            cost,
            commands,
            calls,
        } = self.cost();
        Err(format!(
            "tick {}: the mod failed{failed}\nin this tick it did {} steps of work, held {} bytes of memory, called the \
             engine {calls} times and sent {commands} commands{}",
            self.now(),
            cost.steps,
            cost.memory_bytes,
            self.said()
        ))
    }

    /// The last lines of the mod and of the game, for a test that fails.
    pub(crate) fn said(&self) -> String {
        let from = self.lines.len().saturating_sub(REPEATED);
        let mut said = String::new();
        for Line { tick, by_mod, text } in &self.lines[from..] {
            let who = if *by_mod { "the mod said: " } else { "" };
            let _ = write!(said, "\n  tick {tick}: {who}{text}");
        }
        if said.is_empty() {
            return "\nthe mod said nothing until then".to_owned();
        }
        format!("\nuntil then:{said}")
    }

    /// The lines that the mod wrote into the log, the oldest first.
    pub fn log(&self) -> impl DoubleEndedIterator<Item = &str> {
        let lines = self.lines.iter().filter(|line| line.by_mod);
        lines.map(|line| line.text.as_str())
    }

    /// The messages that the player was shown, the oldest first.
    #[must_use]
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// What the mod did cost in the last tick. Steps and memory are only known of a program in the sandbox.
    #[must_use]
    pub fn cost(&self) -> Usage {
        let loaded = self.id.as_ref().and_then(|id| self.host.get(id));
        loaded.map_or_default(LoadedMod::spent)
    }

    /// Places a thing in the room, and gives it. The words are `lamp`, `switch`, `chest`, `person`, `stone`, `coin` and
    /// `message`; an object of a plugin of the scene goes by its name, such as `Old.esp:000801`.
    ///
    /// Everything can have a place, `x`, `y` and `z`, and stands at 0 without one. A lamp can have a `radius`.
    ///
    /// # Panics
    ///
    /// Panics when there is no such object, or when it cannot have such a number.
    #[track_caller]
    pub fn place(&mut self, what: &str, with: &[(&str, f64)]) -> guest::FormId {
        match self.try_place(what, with) {
            Ok(thing) => thing,
            Err(why) => panic!("`place`: {why}"),
        }
    }

    /// The same for a test that is itself a program.
    pub(crate) fn try_place(
        &mut self,
        what: &str,
        with: &[(&str, f64)],
    ) -> Result<guest::FormId, String> {
        let base = self.find(what)?;
        let thing = things::place(&mut self.world, base, with)?;
        let nth = self.placed.entry(what.to_owned()).or_default();
        *nth += 1;
        self.names.insert(thing, format!("{what} {nth}"));
        Ok(to_guest_form(thing))
    }

    fn find(&self, what: &str) -> Result<FormId, String> {
        if let Some(object) = object(what) {
            return Ok(object);
        }
        if !what.contains(':') {
            let words = words().map(|word| format!("`{word}`"));
            let words = words.collect::<Vec<_>>().join(", ");
            return Err(format!(
                "there is no `{what}` here. There are {words}, and the objects of the plugins by a name like \
                 `Old.esp:000801`"
            ));
        }
        let key: FormKey = what
            .parse()
            .map_err(|_| format!("`{what}` is no name of a form like `Old.esp:000801`"))?;
        let form = self.plugins.order().from_key(&key);
        let form = form.map_err(|error| format!("`{what}`: {error}"))?;
        let is_there = self.world.stores().forms().record_kind(form).is_some();
        is_there
            .then_some(form)
            .ok_or_else(|| format!("no plugin has the form `{what}`"))
    }

    /// The form with this name, for a function that takes one: a word as for [`Playground::place`], or the name of a form
    /// of a plugin.
    ///
    /// # Panics
    ///
    /// Panics when there is no such form.
    #[must_use]
    #[track_caller]
    pub fn form(&self, name: &str) -> guest::FormId {
        match self.try_form(name) {
            Ok(form) => form,
            Err(why) => panic!("`form`: {why}"),
        }
    }

    pub(crate) fn try_form(&self, name: &str) -> Result<guest::FormId, String> {
        self.find(name).map(to_guest_form)
    }

    /// Whether this form is there now.
    pub(crate) fn has_form(&mut self, form: FormId) -> bool {
        self.world.has_form(form)
    }

    pub(crate) const fn plugins(&self) -> &LoadOrder {
        self.plugins.order()
    }

    /// Who plays. It stands in the room and can hold things.
    #[must_use]
    pub fn player(&self) -> guest::FormId {
        to_guest_form(player())
    }

    /// The player uses a thing, as with the key for that.
    ///
    /// # Panics
    ///
    /// Panics when the thing does not stand in the world, or is switched off.
    #[track_caller]
    pub fn activate(&mut self, thing: guest::FormId) {
        if let Err(why) = self.try_activate(thing) {
            panic!("`activate`: {why}");
        }
    }

    pub(crate) fn try_activate(&mut self, thing: guest::FormId) -> Result<(), String> {
        let form = nvengine_codemod::form(thing.0).map_err(|error| error.to_string())?;
        let used = things::activate(&mut self.world, form);
        used.map_err(|why| format!("{} {why}", self.word(form)))
    }

    /// Calls a function by its name, at once and as a script does it. A function of the mod goes by `<mod>:<function>`.
    ///
    /// When the first argument stands in the world, it is the thing on which the function is called: where a script says
    /// `Lamp.SetRadius 200`, this is `call("SetRadius", &[lamp.into(), 200.0.into()])`.
    ///
    /// # Panics
    ///
    /// Panics with the reason when the call is refused, or when the function of the mod fails.
    #[track_caller]
    pub fn call(&mut self, name: &str, arguments: &[guest::Value]) -> Came {
        match self.try_call(name, arguments) {
            Ok(came) => came,
            Err(why) => panic!("{why}"),
        }
    }

    /// The same for a test that wants to see how a call is refused.
    ///
    /// # Errors
    ///
    /// Returns why.
    pub fn try_call(&mut self, name: &str, arguments: &[guest::Value]) -> Result<Came, String> {
        let asked = self.question(name, arguments);
        let args: Result<Vec<_>, _> = arguments.iter().cloned().map(to_host).collect();
        let refused =
            |why: String| format!("tick {}: {asked}\nrefused: {why}", self.world.tick().0);
        let args = args.map_err(|error| refused(error.to_string()))?;
        let value = if name.contains(':') {
            self.call_mod(name, &args)
        } else {
            let (on, args) = match &args[..] {
                [Value::Form(Some(on)), args @ ..] if self.world.is_placed(*on) => {
                    (Some(*on), args)
                }
                args => (None, args),
            };
            let called = self.world.call(on, name, args);
            called.map_err(|error| error.to_string())
        };
        let value = value.map_err(|why| format!("tick {}: {asked}\nrefused: {why}", self.now()))?;
        Ok(self.came(asked, to_guest(value)))
    }

    /// Calls a function of the mod. What it sends comes with the next tick.
    fn call_mod(&mut self, name: &str, args: &[Value]) -> Result<Value, String> {
        let mut functions = self.host.functions();
        let known = functions.find(|(_, row)| row.name == name);
        let (id, _) = known.ok_or_else(|| format!("no mod here has the function `{name}`"))?;
        drop(functions);
        let value = self.host.call_function(&mut self.world, id, args);
        let value = value.map_err(|error| error.to_string())?;
        // Nothing happened that the mod could be told; this only gives what the call left behind.
        let turn = self.host.deliver(&mut self.world, &News::default());
        self.hear(turn)?;
        Ok(value)
    }

    /// What the mod keeps under this name: for the game, or for a thing. It is nothing as long as the mod has not kept
    /// anything there.
    ///
    /// # Panics
    ///
    /// Panics when there is no mod, or when its manifest does not have the name.
    #[must_use]
    #[track_caller]
    pub fn value(&self, name: &str, about: Option<guest::FormId>) -> Came {
        match self.try_value(name, about) {
            Ok(came) => came,
            Err(why) => panic!("`value`: {why}"),
        }
    }

    pub(crate) fn try_value(
        &self,
        name: &str,
        about: Option<guest::FormId>,
    ) -> Result<Came, String> {
        let id = self.id.as_ref().ok_or("there is no mod here")?;
        let form = about.map(|form| nvengine_codemod::form(form.0));
        let form = form.transpose().map_err(|error| error.to_string())?;
        let value = kept(self.world.stores()).get(id, form, name);
        let value = value.map_err(|problem| problem.to_string())?;
        let value = match value {
            None => guest::Value::Nothing,
            Some(DataValue::Int(int)) => guest::Value::Int(*int),
            Some(DataValue::Float(float)) => guest::Value::Float(*float),
            Some(DataValue::Text(text)) => guest::Value::Text(text.clone()),
        };
        let of = form.map_or_else(String::new, |form| format!(" for {}", self.word(form)));
        let asked = format!("what the mod keeps as `{name}`{of}");
        Ok(self.came(asked, value))
    }

    /// Whether the mod runs. One that failed too often does not any more.
    #[must_use]
    pub fn runs(&self) -> bool {
        let loaded = self.id.as_ref().and_then(|id| self.host.get(id));
        loaded.is_some_and(|loaded| !matches!(loaded.status(), ModStatus::Disabled(_)))
    }

    pub(crate) const fn id(&self) -> Option<&ModId> {
        self.id.as_ref()
    }

    /// Everything that the test placed, and the player.
    pub(crate) fn things(&self) -> impl Iterator<Item = FormId> {
        self.names.keys().copied()
    }

    /// What came out for a question, with everything that a failure says about it.
    pub(crate) fn came(&self, asked: String, value: guest::Value) -> Came {
        let thing = match value {
            guest::Value::Form(form) => nvengine_codemod::form(form.0).ok(),
            _ => None,
        };
        let thing = thing.map(|form| self.word(form));
        Came {
            asked,
            tick: self.now(),
            thing,
            value,
            said: self.said(),
        }
    }

    /// A call as a test wrote it, with the names of the things.
    fn question(&self, name: &str, arguments: &[guest::Value]) -> String {
        let arguments = arguments.iter().map(|argument| match argument {
            guest::Value::Form(form) => nvengine_codemod::form(form.0)
                .map_or_else(|_| in_words(argument), |form| self.word(form)),
            other => in_words(other),
        });
        let arguments = arguments.collect::<Vec<_>>().join(", ");
        format!("`{name}` with ({arguments})")
    }

    /// What a form is called: the word that the test has for it, or its name in the plugin.
    pub(crate) fn word(&self, form: FormId) -> String {
        if let Some(name) = self.names.get(&form) {
            return name.clone();
        }
        let key = self.plugins.order().to_key(form);
        key.map_or_else(|_| format!("the form {form}"), |key| key.to_string())
    }
}
