// SPDX-License-Identifier: GPL-3.0-only

//! A simulation of all domains, from its start.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::{self, Read, Seek};
use std::sync::Arc;

use nvdata_records::Schema;
use nvdata_records::table::LoadedTable;
use nvdata_resolve::{FormId, LoadOrder, PluginKey};
use nvsim_actors::ActorCommand;
use nvsim_actors::commands::use_;
use nvsim_ai::Grounds;
use nvsim_core::{
    Access, Change, CoreSection, FormProblem, FormTable, Forms, Grants, KindTwice, ModId, NoOrder,
    NoStore, Overrides, OverridesSection, Refusal, Schedule, SimLoop, SimSystem, SimWorld, Start,
    StoreTwice, Stores, SystemId, TickClock,
};
use nvsim_save::{SaveFile, SaveHeader, SaveSection as _, SectionId};
use nvsim_script::FunctionTable;
use nvsim_time::FirstDay;
use nvsim_time::stores::clock::begin_on;

use crate::ground::{Ground, Index};
use crate::parts::{Given, Phase, Uses};
use crate::rest::{self, rests};
use crate::save::Loader;
use crate::settings::Settings;
use crate::{Command, Event, GameRules, GameTable, Models, Parts};

/// How many ticks events and marks are remembered before the present one: a second at the usual rate. A reader that
/// falls further behind starts again from the present state.
const KEEP: u64 = 60;

/// What a simulation starts from.
pub struct Setup<'a> {
    /// The plugins in their order.
    pub order: LoadOrder,
    /// The records of these plugins.
    pub records: &'a LoadedTable,
    /// The layouts of the records.
    pub schema: &'a Schema,
    /// The code mods in their order, which is the same on every machine of a session.
    pub mods: Vec<ModId>,
    /// What each source of commands may do. A code mod or a DLL that is not in it may do nothing, and neither may the
    /// player or a tool. In a session these are the grants of the host, on every machine.
    pub grants: Grants,
    /// Systems beside those of the domains, which run after all of them. A test brings its own here, and a game has none.
    pub systems: Vec<Box<dyn SimSystem<Event>>>,
}

/// What a game read from its plugins. A new game with the same plugins begins from it without reading them
/// ([`Simulation::start_again`]).
///
/// It exists because reading them takes seconds in a large game. Nothing in it changes while somebody plays, so any number of
/// games share it, and a copy costs next to nothing.
#[derive(Debug, Clone)]
pub struct FromPlugins {
    pub(crate) order: LoadOrder,
    pub(crate) table: Arc<FormTable>,
    /// The day on which a new game begins.
    pub(crate) first_day: FirstDay,
    /// The rules in which the games differ.
    pub(crate) rules: GameRules,
    /// The functions that the scripts of the plugins call by their numbers. They come from the program, and no game changes them.
    pub(crate) functions: Arc<FunctionTable>,
}

/// What can be different in each new game with the same plugins. [`Setup`] says what each of it is.
#[expect(missing_docs, reason = "the fields of the same name in `Setup` say it")]
pub struct NewGame {
    pub mods: Vec<ModId>,
    pub grants: Grants,
    pub systems: Vec<Box<dyn SimSystem<Event>>>,
}

/// The simulation of a game: every domain, with one state, one event log and one order of the systems.
///
/// It exists so that everything that runs the simulation starts the same one: the engine, a server without a window
/// and the lab.
#[derive(Debug)]
pub struct Simulation {
    pub(crate) sim: SimLoop<Command, Event>,
    /// What the game started from, for every load.
    pub(crate) loader: Arc<Loader>,
    /// What the last load had no place for, as sections, under the header of this session. A new save starts from it.
    pub(crate) asleep: SaveFile,
    /// What holds a body, for the mover and for whoever asks how one would move.
    pub(crate) ground: Arc<Ground>,
    /// Where people can walk.
    pub(crate) paths: Arc<Grounds>,
}

impl Simulation {
    /// The simulation before its first tick, with everything where the plugins put it. `open` gives the file of a
    /// plugin.
    ///
    /// A record that gives no form is a [`FormProblem`], and the game starts without that form.
    ///
    /// This is for a made-up world: it begins on the day of nobody, which is that of [`FirstDay::default`], and has only the
    /// settings of its plugins. A real game has a table of its own ([`Simulation::start_as`]).
    ///
    /// # Errors
    ///
    /// Returns [`StartError`] when the parts of the domains do not fit together. That is a fault in the code and no
    /// plugin can cause it.
    pub fn start<R: Read + Seek>(
        setup: Setup<'_>,
        open: impl Fn(&PluginKey) -> io::Result<R> + Sync,
    ) -> Result<(Self, Vec<FormProblem>), StartError> {
        Self::of(Parts::of_every_domain(), setup, open)
    }

    /// The simulation of [`Simulation::start`] for a game that begins on this day. The day is part of the state and of
    /// every save, and a game that is loaded keeps the one of its save.
    ///
    /// # Errors
    ///
    /// Like [`Simulation::start`].
    pub fn start_on<R: Read + Seek>(
        first_day: FirstDay,
        setup: Setup<'_>,
        open: impl Fn(&PluginKey) -> io::Result<R> + Sync,
    ) -> Result<(Self, Vec<FormProblem>), StartError> {
        let game = GameTable {
            first_day,
            ..GameTable::default()
        };
        Self::start_as(&game, setup, open)
    }

    /// The simulation of [`Simulation::start`] for the game of this table, with the rules that follow from it and from the
    /// plugins ([`Simulation::rules`]). A setting with a value that no rule can use is among the problems.
    ///
    /// # Errors
    ///
    /// Like [`Simulation::start`].
    pub fn start_as<R: Read + Seek>(
        game: &GameTable,
        setup: Setup<'_>,
        open: impl Fn(&PluginKey) -> io::Result<R> + Sync,
    ) -> Result<(Self, Vec<FormProblem>), StartError> {
        Self::begin(game, Parts::of_every_domain(), setup, open)
    }

    /// The simulation of [`Simulation::start`], whose scripts call the functions of this table: those of
    /// [`nvsim_script::built_in`] and more, or the made-up ones of a test. Every machine of a session has the same table.
    /// It begins on the day of nobody too.
    ///
    /// # Errors
    ///
    /// Like [`Simulation::start`].
    pub fn start_with<R: Read + Seek>(
        functions: FunctionTable,
        setup: Setup<'_>,
        open: impl Fn(&PluginKey) -> io::Result<R> + Sync,
    ) -> Result<(Self, Vec<FormProblem>), StartError> {
        let parts = Parts {
            functions,
            ..Parts::of_every_domain()
        };
        Self::of(parts, setup, open)
    }

    /// The simulation before the first tick of another new game with the same plugins, which are those of a game that began
    /// already ([`Simulation::plugins`]). No plugin is read. It is the same as a simulation from the plugins, and it shares
    /// nothing that changes with the game before: that one can go on.
    ///
    /// The models know no files yet, as after a start ([`Simulation::with_models`]).
    ///
    /// # Errors
    ///
    /// Like [`Simulation::start`].
    pub fn start_again(plugins: &FromPlugins, new: NewGame) -> Result<Self, StartError> {
        Self::begin_with(plugins.clone(), Parts::of_every_domain(), new)
    }

    /// The simulation of these parts, on the day of nobody.
    pub(crate) fn of<R: Read + Seek>(
        parts: Parts,
        setup: Setup<'_>,
        open: impl Fn(&PluginKey) -> io::Result<R> + Sync,
    ) -> Result<(Self, Vec<FormProblem>), StartError> {
        Self::begin(&GameTable::default(), parts, setup, open)
    }

    fn begin<R: Read + Seek>(
        game: &GameTable,
        parts: Parts,
        setup: Setup<'_>,
        open: impl Fn(&PluginKey) -> io::Result<R> + Sync,
    ) -> Result<(Self, Vec<FormProblem>), StartError> {
        let Setup {
            order,
            records,
            schema,
            mods,
            grants,
            systems,
        } = setup;
        let (table, mut problems) = FormTable::build(&parts.kinds, &order, records, schema, &open)?;
        let mut settings = Settings::of_table(&game.settings);
        settings.read(&order, records, open, &mut problems);
        problems.sort_by_key(|problem| order.slot_of(&problem.plugin));
        let plugins = FromPlugins {
            order,
            table: Arc::new(table),
            first_day: game.first_day,
            rules: GameRules::of(game, &settings),
            functions: Arc::new(parts.functions.clone()),
        };
        let new = NewGame {
            mods,
            grants,
            systems,
        };
        let simulation = Self::begin_with(plugins, parts, new)?;
        Ok((simulation, problems))
    }

    /// The simulation of these parts, with the functions of what was read from the plugins.
    fn begin_with(
        plugins: FromPlugins,
        mut parts: Parts,
        new: NewGame,
    ) -> Result<Self, StartError> {
        let NewGame {
            mods,
            grants,
            systems,
        } = new;
        let mut names = BTreeSet::from([SectionId::CORE, SectionId::DAMAGED, OverridesSection::ID]);
        for section in &parts.sections {
            if !names.insert(section.id.clone()) {
                return Err(StartError::Section(section.id.clone()));
            }
        }
        parts.sections.sort_by_key(|section| section.comes_last);
        let forms = Forms::new(&plugins.table);
        let ground = Arc::new(Ground::of(forms));
        let paths = Arc::new(Grounds::of(forms));
        let given = Given {
            forms,
            answers: &Arc::new(parts.answers),
            functions: &plugins.functions,
            ground: &ground,
            paths: &paths,
        };
        let made = parts.systems_from.iter();
        let made = made.filter_map(|(phase, make)| Some((*phase, make(given)?)));
        parts.systems.extend(made);
        let schedule = Schedule::new(in_order(parts.systems, systems))?;
        let stores = first_stores(&plugins, &Overrides::default(), &parts.stores)?;
        let uses = parts.uses;
        let apply = move |command: &Command, change: &mut Change<'_, Event>| match command {
            Command::Actors(ActorCommand::Use(command)) => use_thing(&uses, *command, change),
            _ => command.apply(change),
        };
        let world = SimWorld::new(stores, schedule, apply, grants, KEEP)?;
        let header = SaveHeader::new(plugins.order.iter().cloned().collect(), 0);
        let simulation = Self {
            sim: SimLoop::new(world, TickClock::default(), mods),
            loader: Arc::new(Loader {
                plugins,
                stores: parts.stores,
                sections: parts.sections,
            }),
            asleep: SaveFile::new(header),
            ground,
            paths,
        };
        let index = Index::of(simulation.sim.world());
        simulation.ground.begin_again(index);
        Ok(simulation)
    }

    /// The plugins in their order.
    #[must_use]
    pub fn order(&self) -> &LoadOrder {
        &self.loader.plugins.order
    }

    /// What this game read from its plugins, for another new game with them.
    #[must_use]
    pub fn plugins(&self) -> &FromPlugins {
        &self.loader.plugins
    }

    /// The rules in which the games differ, as this game has them.
    #[must_use]
    pub fn rules(&self) -> &GameRules {
        &self.loader.plugins.rules
    }

    /// The same simulation, whose things are as solid as their models. `read` gives the bytes of a file by its path in the
    /// game, such as `meshes\\made\\up.nif`, whose capitals do not count. It is called before the first tick or in it, on
    /// every machine of a session, and then once for each model.
    ///
    /// Without it only the land holds a body. What was worked out before it is worked out anew, so that asking before it
    /// changes no answer after it.
    #[must_use]
    pub fn with_models(
        self,
        read: impl Fn(&str) -> io::Result<Vec<u8>> + Send + Sync + 'static,
    ) -> Self {
        self.ground.models().read_with(read);
        self.ground.forget_solids();
        self
    }

    /// What is solid of the models: to read some beforehand on another thread, and to report what is left out of them.
    #[must_use]
    pub fn models(&self) -> &Arc<Models> {
        self.ground.models()
    }

    /// How often a tick had to read a model or work out what is solid in a cell, because nobody had made what
    /// [`NeededSoon`](crate::NeededSoon) gives. It is no part of the game: a tick is slow then and never different.
    #[must_use]
    pub fn made_in_ticks(&self) -> u64 {
        self.ground.models().late() + self.ground.cache().late()
    }

    /// Goes on from other stores. Every way in which the stores of a game are replaced comes here: a save, and the state
    /// that a machine gets when it joins. A repair of a session changes values in the stores that are there, which marks
    /// them like any other change. What was there before comes back.
    pub(crate) fn go_on_from(
        &mut self,
        core: CoreSection<Command>,
        stores: Stores,
        index: Index,
    ) -> (Stores, Index) {
        let before = self.sim.load(core, stores);
        (before, self.ground.begin_again(index))
    }

    /// The loop, to read the world and to see what is due.
    #[must_use]
    pub const fn sim(&self) -> &SimLoop<Command, Event> {
        &self.sim
    }

    /// The loop, to queue commands and to make ticks.
    pub const fn sim_mut(&mut self) -> &mut SimLoop<Command, Event> {
        &mut self.sim
    }
}

/// A player uses a thing. The table of the domains says what happens with one of its kind.
fn use_thing(
    table: &Uses,
    command: use_::Command,
    change: &mut Change<'_, Event>,
) -> Result<Option<FormId>, Refusal> {
    let used = command.used(change)?;
    if let Some(refusal) = rest::refusal(change, used.thing) {
        return Err(refusal);
    }
    let kind = change.forms().record_kind(used.base);
    let does = kind.and_then(|kind| table.get(&kind));
    let does = does.ok_or_else(|| used.useless())?;
    does(change, used).map(|()| None)
}

/// The systems in the order that has to be stated: those of the domains by their [`Phase`], and then those of the caller.
/// Nobody but the caller knows what his systems do, so they come last and do not rest.
fn in_order(
    domains: Vec<(Phase, Box<dyn SimSystem<Event>>)>,
    callers: Vec<Box<dyn SimSystem<Event>>>,
) -> Vec<Box<dyn SimSystem<Event>>> {
    let mut phases: BTreeMap<Phase, Vec<Box<dyn SimSystem<Event>>>> = BTreeMap::new();
    for (phase, system) in domains {
        let system = if phase.rests() {
            Box::new(Rests(system))
        } else {
            system
        };
        phases.entry(phase).or_default().push(system);
    }
    let (mut before, mut all) = (Vec::new(), Vec::new());
    for systems in phases.into_values().chain([callers]) {
        let ids: Vec<_> = systems.iter().map(|system| system.id()).collect();
        for system in systems {
            let before = before.clone();
            all.push(Box::new(After { before, system }) as Box<_>);
        }
        before.extend(ids);
    }
    all
}

/// A system of the world, which stands still while the world [`rests`].
struct Rests(Box<dyn SimSystem<Event>>);

impl SimSystem<Event> for Rests {
    fn id(&self) -> SystemId {
        self.0.id()
    }

    fn access(&self) -> Access {
        rest::reads(self.0.access())
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        if !rests(change) {
            self.0.run(change);
        }
    }
}

/// A system that runs after others of its tick.
struct After {
    before: Vec<SystemId>,
    system: Box<dyn SimSystem<Event>>,
}

impl SimSystem<Event> for After {
    fn id(&self) -> SystemId {
        self.system.id()
    }

    fn access(&self) -> Access {
        // One that has the name of another is refused for that, and not because it cannot run after itself.
        let before = self.before.iter().filter(|id| **id != self.id());
        before.fold(self.system.access(), |access, id| access.after(*id))
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        self.system.run(change);
    }
}

/// The stores before the first tick, with what follows from the plugins and from what play changed of their forms.
pub fn first_stores(
    plugins: &FromPlugins,
    overrides: &Overrides,
    domains: &[fn(&mut Start<'_>)],
) -> Result<Stores, StoreTwice> {
    let mut start = Start::with_overrides(&plugins.table, overrides);
    for stores in domains {
        stores(&mut start);
    }
    let mut stores = start.finish()?;
    begin_on(&mut stores, plugins.first_day);
    plugins.rules.hand_in(&mut stores);
    Ok(stores)
}

/// Why the parts of the domains do not fit together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartError {
    /// Two kinds of form are made from one type of record.
    Kind(KindTwice),
    /// Two stores have one name.
    Store(StoreTwice),
    /// Two parts of a save have this name.
    Section(SectionId),
    /// The systems have no order.
    Order(NoOrder),
    /// A system states a store that no domain has.
    NoStore(NoStore),
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kind(error) => error.fmt(f),
            Self::Store(error) => error.fmt(f),
            Self::Section(name) => write!(f, "two sections of a save are called `{name}`"),
            Self::Order(error) => error.fmt(f),
            Self::NoStore(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for StartError {}

impl From<KindTwice> for StartError {
    fn from(error: KindTwice) -> Self {
        Self::Kind(error)
    }
}

impl From<StoreTwice> for StartError {
    fn from(error: StoreTwice) -> Self {
        Self::Store(error)
    }
}

impl From<NoOrder> for StartError {
    fn from(error: NoOrder) -> Self {
        Self::Order(error)
    }
}

impl From<NoStore> for StartError {
    fn from(error: NoStore) -> Self {
        Self::NoStore(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::script::References;
    use crate::parts::Kept;
    use crate::testing::{moved, setup, simulation, two_places};
    use nvdata_resolve::FormId;
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::{
        Access, Answer, Answered, Change, CommandEnvelope, CommandSource, EventSeq, Form, Level,
        Origin, Permission, Refusal, StoreId, StoreKey, SystemId, Tick,
    };
    use nvsim_save::SaveSection;
    use nvsim_script::GameMode;
    use nvsim_testkit::{Plugins, id, placed};
    use nvsim_world::WorldSection;
    use nvsim_world::forms::reference::ReferenceForm;
    use nvsim_world::rows::reference::ReferenceRow;
    use nvsim_world::stores::positions::POSITIONS;

    #[test]
    fn a_generated_plugin_starts_a_simulation() {
        let plugins = Plugins::new(&[
            ("Base.esm", &[], &[placed(0x10, 7, [1.0; 3])]),
            (
                "Mod.esp",
                &["Base.esm"],
                &[
                    placed(0x10, 8, [2.0; 3]),
                    placed(0x0100_0011, 7, [3.0; 3]),
                    RecordSpec::new(b"REFR", 0x0100_0012),
                ],
            ),
        ]);
        let started = Simulation::start(setup(&plugins), |plugin| plugins.open(plugin));
        let (simulation, problems) = started.unwrap();
        let said: Vec<_> = problems.iter().map(ToString::to_string).collect();
        assert_eq!(
            said,
            ["Mod.esp: REFR Mod.esp:000012 is left out: it has no NAME"]
        );
        let world = simulation.sim().world();
        assert_eq!(world.tick(), Tick(0));
        let mut systems = world.schedule().order();
        assert!(
            systems.all(|system| system != GameMode::<References>::ID),
            "no plugin has a script"
        );
        let (_, first) = world.subscribe::<ReferenceRow>();
        let rows: Vec<_> = first
            .added
            .iter()
            .map(|(id, row)| (*id, row.base, row.position.xyz()))
            .collect();
        assert_eq!(
            rows,
            [
                (id(0, 0x10), id(0, 8), [2.0; 3]),
                (id(1, 0x11), id(0, 7), [3.0; 3])
            ]
        );
    }

    #[test]
    fn a_move_from_the_lab_is_applied_and_reported() {
        let mut simulation = simulation(&two_places());
        let sim = simulation.sim_mut();
        let (mut reader, _) = sim.world().subscribe::<ReferenceRow>();
        let (there, gone) = (id(0, 0x10), id(0, 0x99));
        let lab = |seq, reference| CommandEnvelope {
            source: CommandSource::Lab,
            seq,
            tick: Tick(1),
            command: moved(reference, [4.0, 5.0, 6.0]),
        };
        sim.queue(lab(1, there)).unwrap();
        sim.queue(lab(2, gone)).unwrap();
        let mut answers = Vec::new();
        sim.run(1, |stepped| answers = stepped.report.answers);

        let answered = |seq, answer| Answered {
            source: CommandSource::Lab,
            seq,
            answer,
        };
        let (tick, created) = (Tick(1), None);
        let reason = "there is no placed reference with the id 00000099".to_owned();
        assert_eq!(
            answers,
            [
                answered(1, Answer::Applied { tick, created }),
                answered(2, Answer::Refused(Refusal::Impossible { reason })),
            ]
        );
        let changed = sim.world().project(&mut reader).changed;
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].1.position.xyz(), [4.0, 5.0, 6.0]);
        let said: Vec<_> = sim
            .world()
            .events()
            .since(EventSeq(0))
            .unwrap()
            .map(|record| (record.origin.clone(), record.event.name()))
            .collect();
        let origin = Origin::Command {
            source: CommandSource::Lab,
            seq: 1,
        };
        assert_eq!(said, [(origin, "world")]);
    }

    fn from(source: CommandSource, reference: FormId) -> CommandEnvelope<Command> {
        CommandEnvelope {
            source,
            seq: 1,
            tick: Tick(1),
            command: moved(reference, [4.0; 3]),
        }
    }

    #[test]
    fn a_code_mod_without_world_write_cannot_move_a_reference() {
        let plugins = two_places();
        let mut setup = setup(&plugins);
        let a_mod = |id: &str| CommandSource::CodeMod(id.parse().unwrap());
        setup.grants = Grants::new()
            .with(a_mod("lamps"), Permission::new("world", Level::Write))
            .with(a_mod("doors"), Permission::new("world", Level::Read));
        let started = Simulation::start(setup, |plugin| plugins.open(plugin));
        let mut simulation = started.unwrap().0;
        let sim = simulation.sim_mut();
        let (first, second) = (id(0, 0x10), id(0, 0x11));
        sim.queue(from(a_mod("lamps"), first)).unwrap();
        sim.queue(from(a_mod("doors"), second)).unwrap();
        let mut answers = Vec::new();
        sim.run(1, |stepped| answers = stepped.report.answers);

        let of = |id: &str| {
            let answered = answers.iter().find(|answered| answered.source == a_mod(id));
            answered.unwrap().answer.clone()
        };
        assert!(matches!(of("lamps"), Answer::Applied { .. }));
        let permission = nvsim_world::WRITE;
        let refusal = Refusal::NotAllowed { permission };
        assert_eq!(
            refusal.to_string(),
            "the permission `world.write` is missing"
        );
        assert_eq!(of("doors"), Answer::Refused(refusal));
        let positions = sim.world().stores().get(POSITIONS);
        assert_eq!(positions.get(first).unwrap().xyz(), [4.0; 3]);
        assert_eq!(positions.get(second).unwrap().xyz(), [2.0; 3]);
    }

    #[test]
    fn a_refusal_is_not_in_the_event_log() {
        let mut simulation = simulation(&two_places());
        let sim = simulation.sim_mut();
        // The lab may do everything, but not this, and the mod may do nothing.
        let guest = CommandSource::CodeMod("doors".parse().unwrap());
        sim.queue(from(CommandSource::Lab, id(0, 0x99))).unwrap();
        sim.queue(from(guest, id(0, 0x10))).unwrap();
        let mut refused = 0;
        sim.run(1, |stepped| {
            for answered in stepped.report.answers {
                assert!(matches!(answered.answer, Answer::Refused(_)));
                refused += 1;
            }
        });
        assert_eq!(refused, 2);
        assert_eq!(sim.world().events().end(), EventSeq(0));
    }

    /// A made-up system that writes to one store and does nothing.
    struct Writes(&'static str, StoreKey<u8>);

    impl SimSystem<Event> for Writes {
        fn id(&self) -> SystemId {
            SystemId(self.0)
        }

        fn access(&self) -> Access {
            Access::new().writes(self.1)
        }

        fn run(&self, _: &mut Change<'_, Event>) {}
    }

    /// The error of a start with one part that does not fit.
    fn refused(spoil: impl FnOnce(&mut Parts)) -> StartError {
        let plugins = two_places();
        let mut parts = Parts::of_every_domain();
        spoil(&mut parts);
        let started = Simulation::of(parts, setup(&plugins), |plugin| plugins.open(plugin));
        started.unwrap_err()
    }

    #[test]
    fn parts_that_do_not_fit_together_are_found_at_the_start() {
        let nowhere = StoreKey::new("test.nowhere");
        let kind = refused(|parts| parts.kinds.add::<ReferenceForm>());
        assert!(matches!(kind, StartError::Kind(twice) if twice.kind == ReferenceForm::KIND));
        let store = refused(|parts| parts.stores.push(nvsim_world::stores::positions::register));
        assert_eq!(store, StartError::Store(StoreTwice(POSITIONS.id())));
        let section = refused(|parts| parts.sections.push(Kept::of::<WorldSection>()));
        assert_eq!(section, StartError::Section(WorldSection::ID));
        for taken in [SectionId::CORE, SectionId::DAMAGED, OverridesSection::ID] {
            let of_the_core = refused(|parts| parts.sections[0].id = taken.clone());
            assert_eq!(of_the_core, StartError::Section(taken));
        }
        let order = refused(|parts| {
            parts
                .systems
                .push((Phase::End, Box::new(Writes("one", nowhere))));
            parts
                .systems
                .push((Phase::End, Box::new(Writes("two", nowhere))));
        });
        assert!(matches!(
            order,
            StartError::Order(NoOrder::TwoWriters { .. })
        ));
        let missing = refused(|parts| {
            parts
                .systems
                .push((Phase::End, Box::new(Writes("one", nowhere))));
        });
        let (system, store) = (SystemId("one"), StoreId("test.nowhere"));
        assert_eq!(missing, StartError::NoStore(NoStore { system, store }));
        for error in [
            kind,
            StartError::Store(StoreTwice(store)),
            section,
            order,
            missing,
        ] {
            let shown = error.to_string();
            assert!(shown.contains('`'), "it names what does not fit: {shown}");
        }
    }

    #[test]
    fn the_systems_of_the_caller_run_too() {
        let plugins = two_places();
        let mut setup = setup(&plugins);
        setup.systems = vec![Box::new(Slide)];
        let started = Simulation::start(setup, |plugin| plugins.open(plugin));
        let mut simulation = started.unwrap().0;
        simulation.sim_mut().run(3, |_| ());
        let positions = simulation.sim().world().stores().get(POSITIONS);
        assert_eq!(positions.get(id(0, 0x10)).unwrap().xyz(), [4.0, 1.0, 1.0]);
    }

    /// Moves a reference by one in every tick, with the function of its domain.
    struct Slide;

    impl SimSystem<Event> for Slide {
        fn id(&self) -> SystemId {
            SystemId("slide")
        }

        fn access(&self) -> Access {
            Access::new().writes(POSITIONS)
        }

        fn run(&self, change: &mut Change<'_, Event>) {
            let reference = id(0, 0x10);
            let [x, y, z] = change.read(POSITIONS).get(reference).unwrap().xyz();
            nvsim_world::stores::positions::move_reference(change, reference, [x + 1.0, y, z])
                .unwrap();
        }
    }
}
