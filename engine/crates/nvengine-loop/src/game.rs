// SPDX-License-Identifier: GPL-3.0-only

//! The game that runs.

use std::fmt;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::thread::Builder;
use std::time::Duration;

use bevy::ecs::resource::Resource;
use nvdata_resolve::{FormId, PluginKey};
use nvplay_contract::game::Played;
use nvsim_core::{Answer, Answered, CommandEnvelope, CommandSource, EventSeq, Tick};
use nvsim_game::{Command, LoadReport, Loaded, Loader, Roofs, Simulation, UnreadModels, Walls};
use nvsim_save::{SaveError, SaveFile, SectionId};
use nvsim_world::{CellPlace, Position, Space};

use crate::ahead::Ahead;
use crate::deltas::Moment;
use crate::{Frame, GameWorld};

/// How many refused commands get a line of their own in the run log. A mod that asks for the same
/// in every tick would fill the log otherwise. After that the log says how many there are, once for
/// every so many more.
pub const LOG_LIMIT: u64 = 100;

/// Drops this on a thread of its own. What is there for each of a million references takes longer than ten frames for that.
pub fn drop_beside(what: impl Send + 'static) {
    // Without a thread the closure is dropped here, and that with it.
    let _ = Builder::new()
        .name("drop".to_owned())
        .spawn(move || drop(what));
}

/// The game that runs: a [`Simulation`] in the hands of the engine. Put it into the app to start a
/// game, and take it out to end one.
///
/// Only [`Stage::Step`](crate::Stage::Step) makes ticks. Everyone else can read the world, send
/// commands, and save and load between two ticks.
///
/// This is the one resource of the engine without a mark of D18 in `docs/design/README.md`: it holds
/// the simulation itself, which is no mirror and no presentation.
#[derive(Resource, Debug)]
pub struct RunningGame {
    simulation: Simulation,
    /// What is played, by the plugins of the simulation.
    played: Option<&'static Played>,
    /// The next event that no frame has yet.
    next_event: EventSeq,
    /// How many commands were not applied.
    refused: u64,
    /// It was started or loaded, and the settings do not know that yet.
    pub(crate) started: bool,
    /// Makes what the next ticks need beside them.
    ahead: Ahead,
    expected: Option<(Space, [f32; 3])>,
}

/// Works out the state of a save beside the frames, while the game goes on. [`RunningGame::loader`] gives it, and
/// [`RunningGame::take_up`] goes on from what it made.
#[derive(Debug, Clone)]
pub struct GameLoader {
    loader: Arc<Loader>,
    played: Option<&'static Played>,
}

impl GameLoader {
    /// The first part of [`RunningGame::load_without`], which takes nearly all of its time.
    ///
    /// # Errors
    ///
    /// Returns a [`SaveError`] like [`RunningGame::load_without`].
    pub fn load_without(&self, save: SaveFile, without: &[SectionId]) -> Result<Loaded, SaveError> {
        // The head of every save has the plugins, so this holds for one of an older program too.
        if let (Some(saved), Some(running)) = (played(&save.header.plugins), self.played)
            && saved != running
        {
            return Err(SaveError::OtherGame {
                saved: saved.name.to_owned(),
                running: running.name.to_owned(),
            });
        }
        self.loader.load_without(save, without)
    }
}

/// A source has used up the numbers of its commands, so this one was not sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoNumberLeft(pub CommandSource);

impl fmt::Display for NoNumberLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "there is no number left for a command of {:?}", self.0)
    }
}

impl std::error::Error for NoNumberLeft {}

impl RunningGame {
    /// The game goes on from where the simulation is.
    #[must_use]
    pub fn new(simulation: Simulation) -> Self {
        let next_event = simulation.sim().world().events().end();
        Self {
            played: played(simulation.order().iter()),
            simulation,
            next_event,
            refused: 0,
            started: true,
            ahead: Ahead::default(),
            expected: None,
        }
    }

    /// What is played, by the main files among the plugins. A made-up world without one is no game that
    /// the table knows.
    #[must_use]
    pub const fn played(&self) -> Option<&'static Played> {
        self.played
    }

    /// The plugin that first had this form. One that was made in play has none.
    #[must_use]
    pub fn plugin_of(&self, form: FormId) -> Option<&PluginKey> {
        self.simulation.order().key_of(form.slot())
    }

    /// The world, to read it.
    #[must_use]
    pub const fn world(&self) -> &GameWorld {
        self.simulation.sim().world()
    }

    /// What stands around a place now, seen from above. See [`Simulation::roofs_around`].
    #[must_use]
    pub fn roofs_around(&self, space: Space, place: [f32; 3]) -> Roofs {
        self.simulation.roofs_around(space, place)
    }

    /// What stops light around a place now. See [`Simulation::walls_around`].
    ///
    /// # Errors
    ///
    /// It opens no file, and gives the models that somebody has to read first.
    pub fn walls_around(&self, space: Space, place: [f32; 3]) -> Result<Walls, UnreadModels> {
        self.simulation.walls_around(space, place)
    }

    /// The next tick that will be made.
    #[must_use]
    pub const fn next_tick(&self) -> Tick {
        self.simulation.sim().next_tick()
    }

    /// How many ticks a frame with this much wall time makes. The stage `Input` asks for it, so that
    /// each of these ticks gets the input that is meant for it.
    #[must_use]
    pub fn ticks_due(&self, wall: Duration) -> u32 {
        self.simulation.sim().clock().clone().advance(wall).ticks
    }

    /// How many ticks a second of this game has.
    #[must_use]
    pub const fn ticks_per_second(&self) -> NonZeroU32 {
        self.simulation.sim().clock().per_second()
    }

    /// Takes the two numbers of the clock from the settings.
    pub(crate) const fn set_clock(&mut self, rate_from_next_load: NonZeroU32, most: NonZeroU32) {
        let sim = self.simulation.sim_mut();
        sim.set_rate_from_next_load(rate_from_next_load);
        sim.set_most_ticks_at_once(most);
    }

    /// Sends a command for the next tick and returns its number, which is one above the highest that
    /// the simulation took from this source. So it also goes on behind the numbers of a save. The
    /// answer is in the [`Frame`] that makes the tick.
    ///
    /// # Errors
    ///
    /// Returns [`NoNumberLeft`] when that number would not fit any more.
    pub fn send(
        &mut self,
        source: CommandSource,
        command: impl Into<Command>,
    ) -> Result<u64, NoNumberLeft> {
        self.send_for(self.next_tick(), source, command)
    }

    /// Sends a command like [`RunningGame::send`], for this tick. When that one is over already, it is
    /// for the next one.
    ///
    /// # Errors
    ///
    /// Returns [`NoNumberLeft`] like [`RunningGame::send`].
    ///
    /// # Panics
    ///
    /// Never: the number is new and the tick is still to come.
    pub fn send_for(
        &mut self,
        tick: Tick,
        source: CommandSource,
        command: impl Into<Command>,
    ) -> Result<u64, NoNumberLeft> {
        let tick = tick.max(self.next_tick());
        let sim = self.simulation.sim_mut();
        let mut taken = sim.inbox().highest();
        let highest = taken.find(|(from, _)| **from == source);
        let Some(seq) = highest.map_or(0, |(_, seq)| seq).checked_add(1) else {
            return Err(NoNumberLeft(source));
        };
        drop(taken);
        let command = command.into();
        let sent = sim.queue(CommandEnvelope {
            source,
            seq,
            tick,
            command,
        });
        sent.expect("the number is new and the tick is still to come");
        Ok(seq)
    }

    /// The present state as a save. See [`Simulation::save`].
    ///
    /// # Errors
    ///
    /// Returns a [`SaveError`] like [`Simulation::save`].
    pub fn save(&self) -> Result<SaveFile, SaveError> {
        self.simulation.save()
    }

    /// Goes on from a save. The next frame shows it, also when it makes no tick. The report says what did not fit, and
    /// so does the run log.
    ///
    /// # Errors
    ///
    /// Returns a [`SaveError`] like [`Simulation::load`], and [`SaveError::OtherGame`] for a save of another game. Tale of
    /// Two Wastelands is a game of its own: its worlds are not there when New Vegas is played alone. The game is as it was
    /// then.
    pub fn load(&mut self, save: SaveFile) -> Result<LoadReport, SaveError> {
        self.load_without(save, &[])
    }

    /// Goes on from a save like [`RunningGame::load`], also when some of the sections `without` are
    /// damaged and their parts can start empty. See [`Simulation::load_without`].
    ///
    /// # Errors
    ///
    /// Returns a [`SaveError`] like [`RunningGame::load`] and [`Simulation::load_without`]. The game is as it was then.
    pub fn load_without(
        &mut self,
        save: SaveFile,
        without: &[SectionId],
    ) -> Result<LoadReport, SaveError> {
        let loaded = self.loader().load_without(save, without)?;
        Ok(self.take_up(loaded))
    }

    /// What works out the state of a save on another thread, while this game goes on.
    #[must_use]
    pub fn loader(&self) -> GameLoader {
        GameLoader {
            loader: Arc::clone(self.simulation.loader()),
            played: self.played,
        }
    }

    /// Goes on from the state that the [`loader`](Self::loader) of this game made of a save. The next frame shows it, also
    /// when it makes no tick. The report says what did not fit, and so does the run log.
    pub fn take_up(&mut self, loaded: Loaded) -> LoadReport {
        let (report, before) = self.simulation.take_up(loaded);
        drop_beside(before);
        self.next_event = self.world().events().end();
        self.started = true;
        log_report(&report);
        report
    }

    /// Ends the game without a long frame. Take it out of the app for that.
    pub fn ends(self) {
        drop_beside(self);
    }

    /// How often a tick had to read a file or work out what is solid, because nothing had made it before. Such a tick is
    /// slow. See [`Simulation::made_in_ticks`].
    #[must_use]
    pub fn made_in_ticks(&self) -> u64 {
        self.simulation.made_in_ticks()
    }

    /// Whether a load can go on without this section when it is damaged. See
    /// [`Simulation::can_load_without`].
    #[must_use]
    pub fn can_load_without(&self, section: &SectionId) -> bool {
        self.simulation.can_load_without(section)
    }

    /// Makes the ticks that are due after this much wall time. `tell` gets the world before the
    /// first and after each one.
    pub(crate) fn advance(&mut self, wall: Duration, mut tell: impl FnMut(Moment<'_>)) -> Frame {
        tell(Moment::Start(Some(self.world())));
        let mut frame = Frame::default();
        let next_event = &mut self.next_event;
        let advance = self.simulation.sim_mut().advance(wall, |stepped| {
            tell(Moment::Tick(stepped.world));
            let log = stepped.world.events();
            let new = log.since(*next_event);
            let new = new.expect("the events are read after every tick");
            frame.events.extend(new.cloned());
            *next_event = log.end();
            frame.answers.extend(stepped.report.answers);
        });
        frame.ticks = advance.ticks;
        frame.fraction = advance.fraction;
        self.ahead.go_on(&self.simulation, advance.ticks > 0);
        for answered in &frame.answers {
            log(answered, &mut self.refused);
        }
        frame
    }

    /// Somebody goes to this place soon, by a way that the simulation cannot see, such as a fast journey. What the first tick
    /// there needs is made before all else, until something else is expected.
    pub fn expect(&mut self, place: Option<(Space, [f32; 3])>) {
        self.expected = place;
        let cell = place.and_then(|(space, xyz)| {
            let position = Position::new(xyz).ok()?;
            CellPlace::at(space, position)
        });
        self.ahead.expect(cell);
    }

    /// What was last [expected](Self::expect).
    #[must_use]
    pub const fn expected(&self) -> Option<(Space, [f32; 3])> {
        self.expected
    }

    /// Whether all is made that the first tick at the expected place needs. Also when nothing more can be made beforehand.
    #[must_use]
    pub const fn is_ready(&self) -> bool {
        self.ahead.is_ready()
    }
}

/// What is played with these plugins.
fn played<'a>(plugins: impl IntoIterator<Item = &'a PluginKey>) -> Option<&'static Played> {
    let names: Vec<_> = plugins.into_iter().map(ToString::to_string).collect();
    Played::by_plugins(&names)
}

/// Writes what a load said to the run log. A save can be made with thousands of plugins that are not there, so after
/// [`LOG_LIMIT`] lines it only says how many more there are.
fn log_report(report: &LoadReport) {
    let mut lines = report.lines();
    for (_, said) in (0..LOG_LIMIT).zip(lines.by_ref()) {
        tracing::warn!(said, "a save was not found as it was left");
    }
    let more = lines.count();
    if more > 0 {
        tracing::warn!(more, "there is more like that in the save");
    }
}

/// Writes a command that was not applied to the run log.
fn log(answered: &Answered, refused: &mut u64) {
    let reason = match &answered.answer {
        Answer::Applied { .. } => return,
        Answer::Refused(refusal) => refusal.to_string(),
        Answer::Dropped => "its source sent too many commands in one tick".to_owned(),
    };
    *refused += 1;
    if *refused <= LOG_LIMIT {
        tracing::warn!(source = ?answered.source, seq = answered.seq, reason, "a command was refused");
    } else if refused.is_multiple_of(LOG_LIMIT) {
        tracing::warn!(commands = *refused, "so many commands were refused");
    }
}

#[cfg(test)]
mod tests {
    use nvsim_core::{Refusal, Tick};
    use nvsim_save::Section;
    use nvsim_testkit::{Plugin, id, placed};

    use super::*;
    use crate::testing::{logged, moved, of, simulation, there};

    /// The time of one tick and a little.
    const ONE: Duration = Duration::from_millis(17);

    #[test]
    fn a_command_gets_the_next_number_of_its_source_also_after_a_load() {
        let mut game = RunningGame::new(simulation(false));
        let to = moved(there(), [1.0; 3]);
        assert_eq!(game.send(CommandSource::Lab, to.clone()), Ok(1));
        assert_eq!(game.send(CommandSource::Lab, to.clone()), Ok(2));
        assert_eq!(game.send(CommandSource::Input, to.clone()), Ok(1));
        game.advance(ONE, |_| ());
        let save = game.save().unwrap();
        assert_eq!(game.send(CommandSource::Lab, to.clone()), Ok(3));

        let mut other = RunningGame::new(simulation(false));
        other.load(save).unwrap();
        assert_eq!(other.send(CommandSource::Lab, to.clone()), Ok(3));
        assert_eq!(other.send(CommandSource::Input, to), Ok(2));
        let answers = other.advance(ONE, |_| ()).answers;
        assert_eq!(answers.len(), 2);
    }

    /// A game with these plugins, which have nothing in them.
    fn with(plugins: &[&str]) -> RunningGame {
        let plugins: Vec<Plugin<'_>> = plugins
            .iter()
            .map(|&name| (name, &[][..], &[][..]))
            .collect();
        RunningGame::new(of(&plugins))
    }

    #[test]
    fn a_save_of_another_game_is_refused_with_both_names() {
        let new_vegas = ["FalloutNV.esm", "Lamps.esp"];
        let fallout3 = ["Fallout3.esm"];
        let both = ["FalloutNV.esm", "Fallout3.esm", "TaleOfTwoWastelands.esm"];
        let games = [&new_vegas[..], &fallout3, &both];
        for saved in games {
            let of_save = with(saved);
            let was = of_save.played().unwrap().name;
            for running in games {
                let mut game = with(running);
                let is = game.played().unwrap().name;
                let before = game.save().unwrap().to_bytes().unwrap();
                let loaded = game.load(of_save.save().unwrap());
                if saved == running {
                    loaded.unwrap();
                    continue;
                }
                let told =
                    format!("this is a save of {was}, and {is} is running; nothing was changed");
                assert_eq!(loaded.unwrap_err().to_string(), told);
                assert_eq!(game.save().unwrap().to_bytes().unwrap(), before);
            }
        }
        // A made-up world is no game of the table, so nobody can say that it is another one.
        let mut made_up = with(&["Base.esm"]);
        assert_eq!(made_up.played(), None);
        made_up.load(with(&new_vegas).save().unwrap()).unwrap();
    }

    #[test]
    fn a_form_is_of_the_plugin_that_first_had_it() {
        let plugins: [Plugin<'_>; 2] = [
            ("Base.esm", &[], &[placed(0x10, 7, [0.0; 3])]),
            ("Lamps.esp", &["Base.esm"], &[placed(0x10, 7, [1.0; 3])]),
        ];
        let game = RunningGame::new(of(&plugins));
        let plugin = |form| game.plugin_of(form).map(PluginKey::as_str);
        assert_eq!(plugin(id(0, 0x10)), Some("Base.esm"));
        assert_eq!(plugin(id(1, 0x11)), Some("Lamps.esp"));
        assert_eq!(plugin(id(2, 0x11)), None);
        assert_eq!(plugin(FormId::MAX), None);
    }

    #[test]
    fn a_command_can_be_for_a_later_tick_and_never_for_one_that_is_over() {
        let mut game = RunningGame::new(simulation(false));
        let to = moved(there(), [1.0; 3]);
        assert_eq!((game.next_tick(), game.ticks_due(3 * ONE)), (Tick(1), 3));
        for tick in [3, 0] {
            game.send_for(Tick(tick), CommandSource::Lab, to.clone())
                .unwrap();
        }
        let answers = |game: &mut RunningGame| {
            let answers = game.advance(ONE, |_| ()).answers.into_iter();
            answers.map(|answered| answered.seq).collect::<Vec<_>>()
        };
        assert_eq!(answers(&mut game), [2]);
        assert_eq!(answers(&mut game), [0_u64; 0]);
        assert_eq!(answers(&mut game), [1]);
    }

    #[test]
    fn a_command_behind_the_last_number_is_not_sent() {
        let mut simulation = simulation(false);
        let last = CommandEnvelope {
            source: CommandSource::Lab,
            seq: u64::MAX,
            tick: Tick(1),
            command: moved(there(), [1.0; 3]),
        };
        simulation.sim_mut().queue(last).unwrap();
        let mut game = RunningGame::new(simulation);
        let refused = game.send(CommandSource::Lab, moved(there(), [2.0; 3]));
        let refused = refused.unwrap_err();
        assert_eq!(refused, NoNumberLeft(CommandSource::Lab));
        let told = "there is no number left for a command of Lab";
        assert_eq!(refused.to_string(), told);
        assert_eq!(game.advance(ONE, |_| ()).answers.len(), 1);
    }

    #[test]
    fn what_a_load_says_is_in_the_run_log() {
        let mut game = RunningGame::new(simulation(false));
        let save = game.save().unwrap();
        let lines = logged(|| assert!(game.load(save.clone()).unwrap().is_empty()));
        assert_eq!(lines, [""; 0]);

        // As many sections as have a line of their own, and three more.
        let mut unknown = save;
        for number in 0..LOG_LIMIT + 3 {
            let name: &'static str = format!("of-a-mod-{number:03}").leak();
            unknown.insert(Section::new(SectionId::new(name), 1, vec![1]));
        }
        let lines = logged(|| assert_eq!(game.load(unknown).unwrap().unknown.len(), 103));
        assert_eq!(lines.len(), 101);
        assert_eq!(
            lines[0],
            "message=a save was not found as it was left;said=\"no part of this program knows the section \
             `of-a-mod-000`, which is kept as it is\";"
        );
        assert_eq!(
            lines[100],
            "message=there is more like that in the save;more=3;"
        );
    }

    #[test]
    fn a_refused_command_is_in_the_run_log_with_its_sender_and_reason() {
        let mut game = RunningGame::new(simulation(false));
        let nowhere = moved(id(0, 0x99), [1.0; 3]);
        game.send(CommandSource::Lab, nowhere).unwrap();
        game.send(CommandSource::Lab, moved(there(), [1.0; 3]))
            .unwrap();
        // The player has no grant in this game.
        game.send(CommandSource::Input, moved(there(), [1.0; 3]))
            .unwrap();
        let lines = logged(|| assert_eq!(game.advance(ONE, |_| ()).answers.len(), 3));
        assert_eq!(
            lines,
            [
                "message=a command was refused;source=Input;seq=1;\
                 reason=\"the permission `world.write` is missing\";",
                "message=a command was refused;source=Lab;seq=1;\
                 reason=\"there is no placed reference with the id 00000099\";",
            ]
        );
    }

    #[test]
    fn many_refused_commands_are_counted_and_not_logged_one_by_one() {
        let mut refused = 0;
        let reason = String::new();
        let answers = [
            Answer::Refused(Refusal::Impossible { reason }),
            Answer::Dropped,
            Answer::Applied {
                tick: Tick(1),
                created: None,
            },
        ];
        let lines = logged(|| {
            for answer in answers.iter().cycle().take(3 * 104) {
                let answered = Answered {
                    source: CommandSource::Lab,
                    seq: 1,
                    answer: answer.clone(),
                };
                log(&answered, &mut refused);
            }
        });
        assert_eq!((refused, lines.len()), (208, 101));
        assert!(lines[1].contains("too many commands in one tick"));
        assert_eq!(
            lines[100],
            "message=so many commands were refused;commands=200;"
        );
    }
}
