// SPDX-License-Identifier: GPL-3.0-only

//! Goes from place to place and takes the time there.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::ecs::change_detection::Mut;
use bevy::ecs::entity::Entity;
use bevy::ecs::schedule::{MultiThreadedExecutor, Schedules};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput, NativeKey};
use bevy::math::{Quat, Vec3};
use bevy::platform::time::Instant as Moment;
use bevy::time::TimeUpdateStrategy;
use nvdiag_contract::stability::Outcome;
use nvengine_actors::{FreeCamera, OwnBody};
use nvengine_app::Play;
use nvengine_app::frames::{
    Clock, Frame, Frames, FramesPlugin, Hang, Happens, Stutter, Watch, card_memory, memory, worked,
};
use nvengine_assets::GameFiles;
use nvengine_input::send;
use nvengine_loop::{RunningGame, Saves};
use nvengine_render_wgpu::{RoomForCommands, Work, draw_beside_the_game};
use nvengine_settings::Settings;
use nvengine_ui::screens::load;
use nvengine_ui::screens::{pause, start};
use nvengine_ui::{Did, MenuId, Owner, UiAction, UiAnswer};
use nvengine_ui_bevy::{Answered, LoadingScreen, Menus};
use nvengine_world::axes::{to_bevy, to_plugin};
use nvsim_core::Tick;
use nvsim_time::TimeCommand;
use nvsim_time::commands::set_hour;
use nvsim_world::Space;
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;

use crate::drawing;
use crate::folder::{Town, around};
use crate::guide::{Guide, Stop};
use crate::keeps::Keeps;
use crate::pace::{Heard, Listens};
use crate::passes::{self, Pass};
use crate::places::Finder;
use crate::rays::Lands;
use crate::room::{self, Room};
use crate::shown::{self, Shown};
use crate::suite::{self, Does, Line, Where};
use crate::table::STILL;
use crate::words::Words;

/// So long the engine runs at a place before it counts, in seconds.
const WARMS: f64 = 0.4;
/// A turn all round takes so many seconds, as with somebody who looks behind him quickly.
const TURN: f32 = 1.6;
/// How high the eyes are above the ground, in metres.
const EYES: f32 = 1.7;
/// How far apart the points of a way are, in metres.
const APART: f32 = 1.0;
/// How long a frame may take while the engine starts, while it goes to a place, and while it plays.
const STARTS: Duration = Duration::from_secs(120);
const GOES: Duration = Duration::from_secs(30);
const PLAYS: Duration = Duration::from_secs(10);
/// So many frames in a row no file may be on its way, because one can ask for another.
const QUIET: usize = 8;
/// How many places are looked for in a game without a suite.
const FOUND: usize = 3;
/// And how many for somebody who goes far again and again.
const FAR: usize = 12;
/// So long a player is in the first screen before he chooses a new game, in seconds.
const CHOOSES: f32 = 0.5;
/// So long a game that begins or is loaded may take until all of it is there, in seconds.
const BEGINS: f32 = 60.0;
/// After so many seconds the menu opens and closes as before.
const MENUS: f32 = 3.0;
/// The save that a trip makes and loads again. It belongs to no character.
const SAVE: &str = "lab";

/// Whether the menu is open after so many seconds: once for a moment, and once for more than a second. What the game remembers of
/// its last ticks is gone after such a rest, and the tick after it has more to do.
fn is_menu_open(seconds: f32) -> bool {
    let seconds = seconds % MENUS;
    seconds < 0.5 || (1.0..2.25).contains(&seconds)
}

/// Whether the time of a place is over. A game takes seconds or half a minute, and the place lasts until it is there.
fn is_over(step: &Step, seconds: f32, is_there: bool) -> bool {
    let is_coming = step.does.is_anew() && !is_there && seconds < BEGINS;
    seconds >= step.seconds && !is_coming
}

/// A place with everything that is known before somebody goes there.
#[derive(Debug, Clone)]
pub struct Step {
    pub name: String,
    pub does: Does,
    pub stop: Stop,
    pub seconds: f32,
    /// The place before it, for somebody who comes from there.
    from: Option<Stop>,
    /// The way of a walk, a point for every metre.
    way: Vec<Vec3>,
}

/// What the watch judged of one step: the frames that count, those behind the loading screen, the stutters that the player
/// saw, those in which the loading screen stood still, and the systems that were slow in them.
type Judged = (
    Vec<Frame>,
    Vec<Frame>,
    Vec<Stutter>,
    Vec<Stutter>,
    BTreeMap<u64, String>,
);

/// What was measured at a place.
#[derive(Debug, Clone)]
pub struct Measured {
    pub name: String,
    /// Those that the player sees.
    pub frames: Vec<Frame>,
    /// Where each round of the run begins in `frames`: a run that begins again measures a place again, and the time between
    /// the rounds belongs to no slice.
    pub rounds: Vec<usize>,
    /// Those behind the loading screen, where only the spinner has to turn.
    pub hidden: Vec<Frame>,
    pub passes: Vec<Pass>,
    pub stutters: Vec<Stutter>,
    /// The frames for which the loading screen stood still, the longest first.
    pub still: Vec<Stutter>,
    /// The systems that were slow in a stutter, by the number of its frame. Only a program with the feature `systems` knows them.
    pub slow: BTreeMap<u64, String>,
    pub ticks: u64,
    pub work: Option<Work>,
    /// Whether somebody came there, and after so many milliseconds everything was there.
    pub comes: bool,
    /// See [`Measured::comes`].
    pub there: Option<f64>,
    /// How many threads of the processor other programs had meanwhile, if the system says so.
    pub others: Option<f64>,
    /// How fast the card ran meanwhile, in megahertz, if its driver says so.
    pub clock: Option<f64>,
    /// The most that all programs had meanwhile of the memory of the card that the processor sees, in bytes, if its driver says so.
    pub seen: Option<u64>,
    /// The memory of the program after it and what it has in the memory of the card, in bytes.
    pub memory: [u64; 2],
}

impl Measured {
    /// The same place was measured again.
    pub fn adds(&mut self, again: Self) {
        self.rounds.push(self.frames.len());
        self.frames.extend(again.frames);
        self.hidden.extend(again.hidden);
        self.stutters.extend(again.stutters);
        self.still.extend(again.still);
        self.still.sort_by(is_longer);
        self.slow.extend(again.slow);
        self.ticks += again.ticks;
        self.passes = again.passes;
        self.work = again.work;
        // The slowest time counts, and one that never ended is slower than all.
        self.there = self
            .there
            .zip(again.there)
            .map(|(one, other)| one.max(other));
        let others = self.others.zip(again.others);
        self.others = others.map(|(one, other)| one.max(other));
        self.clock = again.clock;
        self.seen = self.seen.max(again.seen);
        self.memory = again.memory;
    }

    /// The frames of each round, one after another.
    pub fn rounds(&self) -> impl Iterator<Item = &[Frame]> {
        let ends = self
            .rounds
            .iter()
            .copied()
            .skip(1)
            .map(|end| end.min(self.frames.len()))
            .chain([self.frames.len()]);
        self.rounds
            .iter()
            .copied()
            .zip(ends)
            .map(|(begins, ends)| &self.frames[begins..ends])
    }
}

fn is_longer(one: &Stutter, other: &Stutter) -> std::cmp::Ordering {
    other.frame.took.total_cmp(&one.frame.took)
}

/// The engine on its way through the places.
pub struct Trip {
    shown: Shown,
    clock: Arc<Clock>,
    watch: Watch,
    keeps: Keeps,
    is_in_turn: bool,
    room: Option<Room>,
    /// The suite begins again when it is through.
    goes_round: bool,
}

/// Writes the report of a run that hangs.
fn notes(keeps: &Keeps, hang: &Hang) {
    keeps.is_over(Outcome::Hang, Some(hang.to_string()));
}

/// The exit code of a run that did not go on.
const HANGS: i32 = 3;

/// A frame does not end. Nothing can be saved then but what is known about it.
fn hangs(keeps: &Keeps, hang: &Hang) {
    notes(keeps, hang);
    println!("HANGS: {hang}");
    println!("The report is in {}", keeps.folder().display());
    // The driver of the card may wait for the thread that hangs when a program ends in order.
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(2));
        std::process::abort();
    });
    std::process::exit(HANGS);
}

impl Trip {
    /// Starts the engine and the game.
    pub fn begins(town: &Town, words: &Words, keeps: &Keeps) -> Result<Self, String> {
        let before = room::of_every_card();
        let mut found = None;
        let kept = keeps.clone();
        let add = |app: &mut bevy::app::App| {
            app.add_plugins(FramesPlugin);
            // The lab is a tool: it asks for the times of the passes, which a program of a player never does.
            app.add_plugins(nvengine_wgpu_screen::PassTimesPlugin);
            let clock = Arc::clone(&app.world().resource::<Frames>().0);
            let watch = Watch::new(
                Arc::clone(&clock),
                |_| (),
                move |hang| {
                    hangs(&kept, hang);
                },
            );
            watch.is_at("the start", STARTS);
            let slow = Arc::clone(&keeps.slow);
            watch.asks(move || slow.now());
            found = Some((clock, watch));
        };
        let mut shown = Shown::with(
            town.play.clone(),
            words.size,
            words.style,
            words.quality,
            add,
        )?;
        let world = shown.app.world_mut();
        for (name, value) in &words.set {
            shown::set(world, name, value)?;
        }
        if words.has_many_threads {
            let mut schedules = shown.app.world_mut().resource_mut::<Schedules>();
            for (_, schedule) in schedules.iter_mut() {
                schedule.set_executor(MultiThreadedExecutor::new());
            }
        }
        let (clock, watch) = found.ok_or("the engine did not start")?;
        Ok(Self {
            shown,
            clock,
            watch,
            keeps: keeps.clone(),
            is_in_turn: words.is_in_turn,
            room: Room::of_this_program(&before),
            goes_round: words.minutes.is_some(),
        })
    }

    /// The memory of the card that the processor sees, when its driver says it.
    pub const fn room(&self) -> Option<Room> {
        self.room
    }

    /// How many frames made room for the commands of a frame.
    pub fn frames_that_made_room(&self) -> usize {
        let world = self.shown.app.world();
        world.resource::<RoomForCommands>().frames()
    }

    /// The places of the suite in this town or game.
    pub fn steps(&self, town: &Town, words: &Words) -> Result<Vec<Step>, String> {
        let world = self.shown.app.world();
        let game = world.resource::<RunningGame>().world();
        let forms = game.stores().forms();
        let files = &world.resource::<GameFiles>().0;
        let mut finder = None;
        let text = match &words.places {
            Some(file) => std::fs::read_to_string(file)
                .map_err(|error| format!("{}: {error}", file.display()))?,
            None if words.is_soak() => suite::SOAK.to_owned(),
            None => suite::QUICK.to_owned(),
        };
        let mut steps = Vec::new();
        if words.is_game && words.places.is_none() {
            let finder = finder.get_or_insert_with(|| Finder::new(forms, files));
            let (count, far) = if words.is_soak() {
                (FAR, Does::Comes)
            } else {
                (FOUND, Does::Stands)
            };
            for (number, place) in (1..).zip(finder.places(count, &[10.0])) {
                let mut add = |word: &str, does: Does| {
                    steps.push(Step {
                        name: format!("{word}-{number}"),
                        does,
                        stop: place.stop,
                        seconds: does.seconds(),
                        from: None,
                        way: Vec::new(),
                    });
                };
                add(if far == Does::Comes { "come" } else { "stand" }, far);
                if number == 1 {
                    add("turn", Does::Turns);
                    add("menu", Does::Opens);
                    add("hours", Does::Sees(6.0));
                    add("walk", Does::Walks(12.0));
                    if words.is_soak() {
                        add("anew-begin", Does::Begins);
                        add("anew-load", Does::Loads);
                        add("anew-continue", Does::Continues);
                    }
                }
            }
        } else {
            for line in suite::read(&text)? {
                let Line {
                    name,
                    does,
                    place,
                    seconds,
                } = line;
                let stop = match place {
                    Where::View(view) => {
                        let views = town.views.as_ref();
                        let views = views.ok_or("a game has no views, so its places need --at")?;
                        views.all[views.find(&view)?].stop(views)?
                    }
                    Where::At(at, hour) if at.look.is_some() => at.there(forms, hour)?,
                    Where::At(at, hour) => {
                        let finder = finder.get_or_insert_with(|| Finder::new(forms, files));
                        at.stop(finder, hour)?
                    }
                };
                steps.push(Step {
                    name,
                    does,
                    stop,
                    seconds,
                    from: None,
                    way: Vec::new(),
                });
            }
        }
        for at in 0..steps.len() {
            // Whoever comes to the first one comes from the last.
            let before = at.checked_sub(1).unwrap_or(steps.len() - 1);
            steps[at].from = Some(steps[before].stop);
        }
        if let Some(only) = &words.only {
            steps.retain(|step| step.name.contains(only.as_str()));
        }
        if steps.is_empty() {
            return Err("the suite has no such place".to_owned());
        }
        let mut lands = None;
        for step in &mut steps {
            step.seconds = words.seconds.unwrap_or(step.seconds);
            if let Does::Walks(speed) = step.does {
                let lands = lands.get_or_insert_with(|| Lands::of(forms));
                step.way = way(lands, &step.stop, speed * step.seconds);
            }
        }
        Ok(steps)
    }

    /// The seconds in which the system let the program work until now.
    pub fn now(&self) -> f64 {
        let [all, stopped] = self.watch.time();
        all - stopped
    }

    /// And those in which it had stopped the whole program.
    pub fn stopped(&self) -> f64 {
        self.watch.time()[1]
    }

    /// Goes there, and takes the time of all frames for as long as the step says.
    pub fn measures(&mut self, step: &Step) -> Result<Measured, String> {
        self.is_at(&format!("on the way to {}", step.name), GOES);
        let first = step.from.filter(|_| step.does == Does::Comes);
        self.shown.goes_to(first.unwrap_or(step.stop))?;
        let comes = step.does == Does::Comes || step.does.is_anew();
        self.shown.draws(true);
        self.shown
            .app
            .insert_resource(TimeUpdateStrategy::Automatic);
        if !self.is_in_turn {
            draw_beside_the_game(&mut self.shown.app);
        }
        self.watch.forgets();
        // The first frame after the change has all the time since the last one in it.
        let begins = self.now();
        while self.now() - begins < WARMS {
            self.shown.app.update();
        }
        self.is_at(&step.name, PLAYS);
        let since = Moment::now();
        let worked_before = worked();
        let listens = Listens::begins();
        let begins = self.now();
        let first = self.clock.number() + 1;
        let tick = self.tick();
        let mut hand = Hand {
            sent: tick,
            is_open: false,
            begun: None,
        };
        self.starts(step)?;
        let (mut there, mut quiet) = (None, 0);
        // The watch keeps only so many frames and stutters, and a step can be long, so what it has judged is taken during
        // the step and not at its end, or the oldest would be lost.
        let (mut frames, mut stutters) = (Vec::new(), Vec::new());
        loop {
            #[expect(clippy::cast_possible_truncation, reason = "some seconds")]
            let seconds = (self.now() - begins) as f32;
            if is_over(step, seconds, there.is_some()) {
                break;
            }
            self.moves(step, seconds, &mut hand);
            self.shown.app.update();
            frames.extend(self.watch.takes());
            stutters.extend(self.watch.stutters());
            let is_begun = !step.does.is_from_the_first_screen() || self.is_in_a_new_game(&hand);
            if comes && is_begun && there.is_none() {
                quiet = if self.is_all_there() { quiet + 1 } else { 0 };
                let from = hand.begun.unwrap_or(begins);
                there = (quiet == QUIET).then(|| (self.now() - from) * 1000.0);
            }
        }
        let last = self.clock.number();
        if step.does.is_from_the_first_screen() && !self.is_in_a_new_game(&hand) {
            return Err(format!("no game began in the time of {}", step.name));
        }
        let others = worked_before.zip(worked()).map(|(before, now)| {
            let [all, own] = [0, 1].map(|of| now[of] - before[of]);
            (all - own).max(0.0) / (self.now() - begins)
        });
        let before = if hand.begun.is_some() { Tick(0) } else { tick };
        let ticks = self.tick().0.saturating_sub(before.0);
        if hand.is_open {
            self.presses(KeyCode::Escape);
        }
        // The card is some frames behind.
        for _ in 0..8 {
            self.shown.app.update();
        }
        // This waits for a thread, so it is not before the last frame that counts has ended.
        let Heard { clock, seen } = listens.map_or_else(Heard::default, Listens::ends);
        // Nobody can look at the render world before that, and in a soak nobody looks at all.
        let work = drawing::work(&mut self.shown.app, self.goes_round);
        let passes = passes::since(self.shown.app.world(), since);
        // It looks each millisecond.
        std::thread::sleep(Duration::from_millis(10));
        let (frames, hidden, stutters, still, slow) = self.judged(first, last, frames, stutters);
        self.keeps.stands(&self.watch.stops(), first..=last)?;
        self.shown.draws(false);
        self.shown.app.insert_resource(FreeCamera(None));
        Ok(Measured {
            name: step.name.clone(),
            frames,
            rounds: vec![0],
            hidden,
            passes,
            stutters,
            still,
            slow,
            ticks,
            work,
            comes,
            there,
            others,
            clock,
            seen,
            memory: [memory(), card_memory()],
        })
    }

    /// Keeps of this step only what the watch judged of it: the frames that count, those behind the loading screen, the
    /// stutters that the player saw, those in which it stood still, and the systems that were slow in them.
    fn judged(
        &self,
        first: u64,
        last: u64,
        mut frames: Vec<Frame>,
        mut stutters: Vec<Stutter>,
    ) -> Judged {
        let is_of_this = |frame: &Frame| (first..=last).contains(&frame.number);
        frames.extend(self.watch.takes());
        stutters.extend(self.watch.stutters());
        frames.retain(is_of_this);
        let (hidden, frames) = frames.into_iter().partition(is_hidden);
        stutters.retain(|Stutter { frame, .. }| is_of_this(frame) && !is_hidden(frame));
        let (still, stutters) = still_and_seen(stutters);
        let slow = stutters.iter().chain(&still).map(|Stutter { frame, .. }| {
            let systems = self.keeps.slow.during(&self.clock, frame);
            (frame.number, systems)
        });
        let slow = slow.filter(|(_, systems)| !systems.is_empty()).collect();
        (frames, hidden, stutters, still, slow)
    }

    /// Tells everybody who asks what the program does.
    fn is_at(&self, place: &str, patience: Duration) {
        self.watch.is_at(place, patience);
        self.keeps.is_at(place);
    }

    /// Saves the game, as a player does who chooses that in the pause.
    fn saves(&mut self) -> Result<(), String> {
        let world = self.shown.app.world_mut();
        world.resource_scope(|world, mut saves: Mut<'_, Saves>| {
            let name = SAVE.parse().map_err(|_| "it is no name for a save")?;
            let saved = saves.save(world.resource::<RunningGame>(), name);
            saved.map_err(|why| why.to_string())
        })
    }

    /// What the player does first at a place, in the first frame that counts.
    fn starts(&mut self, step: &Step) -> Result<(), String> {
        match step.does {
            Does::Loads => {
                self.saves()?;
                self.chooses(pause::id(), "load", "pause.load");
                // With saves by character that only opens the list: the save that this made is asked for.
                let world = self.shown.app.world_mut();
                let player = world.resource::<Menus>().0.player();
                let loads = load::Wish::Load(SAVE.to_owned()).answer(player);
                world.write_message(Answered(loads));
            }
            Does::Continues => {
                self.saves()?;
                self.chooses(pause::id(), "first-screen", "pause.first-screen");
            }
            Does::Comes => self.guide().goes_to(step.stop),
            Does::Begins => {
                // Where the new game begins, its player looks for himself.
                let world = self.shown.app.world_mut();
                world.insert_resource(FreeCamera(None));
                let Stop {
                    eye,
                    looks_at,
                    space,
                    ..
                } = step.stop;
                // A folder with a game does not say where it begins.
                let enters = &mut world.resource_mut::<Play>().enters;
                enters.space = space;
                enters.at = to_plugin(eye - Vec3::Y * EYES);
                enters.around = around(looks_at - eye);
                self.chooses(pause::id(), "first-screen", "pause.first-screen");
            }
            _ => {}
        }
        Ok(())
    }

    /// Whether the player is where he goes and sees it, and no file of it is on its way.
    fn is_all_there(&self) -> bool {
        let world = self.shown.app.world();
        let screen = world.get_resource::<LoadingScreen>();
        let is_seen = screen.is_none_or(|screen| !screen.is_there());
        is_seen && world.resource::<Guide>().is_there() && self.shown.has_all_files()
    }

    /// The player chooses this in a menu, and it counts for the next frame.
    fn chooses(&mut self, menu: MenuId, node: &str, action: &str) {
        let world = self.shown.app.world_mut();
        let answer = UiAnswer {
            owner: Owner::Engine,
            player: world.resource::<Menus>().0.player(),
            menu,
            did: Did::Used {
                node: node.into(),
                action: UiAction::new(action),
                value: None,
            },
        };
        world.write_message(Answered(answer));
    }

    /// Whether the player chose a game in the first screen and it is there.
    fn is_in_a_new_game(&self, hand: &Hand) -> bool {
        hand.begun.is_some() && self.shown.app.world().contains_resource::<RunningGame>()
    }

    fn tick(&self) -> Tick {
        let game = self.shown.app.world().resource::<RunningGame>();
        game.world().tick()
    }

    fn guide(&mut self) -> Mut<'_, Guide> {
        self.shown.app.world_mut().resource_mut::<Guide>()
    }

    /// A key goes down and up again, as the window of a player says it.
    fn presses(&mut self, key_code: KeyCode) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.shown.app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Unidentified(NativeKey::Unidentified),
                state,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            self.shown.app.update();
        }
    }

    /// Does what the player does after so many seconds.
    fn moves(&mut self, step: &Step, seconds: f32, hand: &mut Hand) {
        if step.does == Does::Opens && is_menu_open(seconds) != hand.is_open {
            hand.is_open = !hand.is_open;
            self.presses(KeyCode::Escape);
        }
        if step.does.is_from_the_first_screen() && hand.begun.is_none() && seconds >= CHOOSES {
            hand.begun = Some(self.now());
            if step.does == Does::Begins {
                self.chooses(start::id(), "new-game", "start.new-game");
            } else {
                self.chooses(start::id(), "go-on", "start.go-on");
            }
        }
        let world = self.shown.app.world_mut();
        let mut camera = step.stop.camera(world.resource::<Settings>());
        match step.does {
            Does::Stands
            | Does::Comes
            | Does::Loads
            | Does::Begins
            | Does::Continues
            | Does::Opens => return,
            Does::Sees(speed) => {
                let mut game = world.resource_mut::<RunningGame>();
                let next = game.next_tick();
                if next != hand.sent {
                    hand.sent = next;
                    let hour = (step.stop.hour + seconds * speed) % 24.0;
                    let command = TimeCommand::from(set_hour::Command { hour });
                    // What is not sent is in the log.
                    let _ = send(&mut game, next, command.into());
                }
                return;
            }
            Does::Turns => {
                let turned = Quat::from_rotation_y(-std::f32::consts::TAU * seconds / TURN);
                camera.rotation = turned * camera.rotation;
            }
            Does::Walks(speed) => {
                camera.place = along(&step.way, seconds * speed);
                let body = world.resource::<OwnBody>().id();
                let mut game = world.resource_mut::<RunningGame>();
                let next = game.next_tick();
                if let Some(reference) = body.filter(|_| next != hand.sent) {
                    hand.sent = next;
                    let to = to_plugin(camera.place - Vec3::Y * EYES);
                    let command = WorldCommand::Move(move_::Command { reference, to });
                    let _ = send(&mut game, next, command.into());
                }
            }
        }
        world.resource_mut::<FreeCamera>().0 = Some((camera, step.stop.space));
    }
}

/// What the player did last.
struct Hand {
    /// The tick for which the last command was sent.
    sent: Tick,
    /// Whether the menu is open.
    is_open: bool,
    /// When the player chose a game in the first screen, by [`Trip::now`].
    begun: Option<f64>,
}

/// The way straight ahead from a place, on the ground, a point for every metre.
fn way(lands: &Lands, stop: &Stop, far: f32) -> Vec<Vec3> {
    let ahead = (stop.looks_at - stop.eye).with_y(0.0).normalize_or_zero();
    let mut height = stop.eye.y;
    let mut points = Vec::new();
    let mut gone = 0.0;
    while gone <= far + APART {
        let place = stop.eye + ahead * gone;
        let [x, y, _] = to_plugin(place);
        let is_outside = matches!(stop.space, Space::World(_));
        if let Some(ground) = lands.height(stop.space, [x, y]).filter(|_| is_outside) {
            height = to_bevy([x, y, ground]).y + EYES;
        }
        points.push(place.with_y(height));
        gone += APART;
    }
    points
}

/// The place after so many metres of a way.
fn along(way: &[Vec3], metres: f32) -> Vec3 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a way has some hundred metres"
    )]
    let point = (metres / APART) as usize;
    let point = point.min(way.len().saturating_sub(2));
    way[point].lerp(way[point + 1], (metres / APART).fract())
}

/// Whether the loading screen covered this frame.
fn is_hidden(frame: &Frame) -> bool {
    frame.happened(Happens::Hidden) > 0
}

/// The late frames in which the loading screen stood still, the longest first, and those that the player saw.
fn still_and_seen(stutters: Vec<Stutter>) -> (Vec<Stutter>, Vec<Stutter>) {
    let (mut still, seen): (Vec<_>, Vec<_>) = stutters
        .into_iter()
        .partition(|Stutter { frame, .. }| is_hidden(frame));
    still.retain(|Stutter { frame, .. }| frame.took > STILL);
    still.sort_by(is_longer);
    (still, seen)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use nvdata_testkit::TempDir;
    use nvdiag_contract::stability::StabilityReport;
    use nvengine_app::frames::Part;

    use super::*;

    #[test]
    fn a_menu_opens_for_a_moment_and_for_longer() {
        let open = [0.0, 0.4, 0.6, 0.9, 1.1, 2.2, 2.3, 2.9, 3.1].map(is_menu_open);
        let is = [true, true, false, false, true, true, false, false, true];
        assert_eq!(open, is);
    }

    #[test]
    fn a_run_that_hangs_has_a_report_that_names_the_place() {
        let folder = TempDir::new("hangs");
        let keeps = Keeps::begins(folder.path(), "quick").unwrap();
        let clock = Arc::new(Clock::new());
        let (sends, hears) = channel();
        let kept = keeps.clone();
        let watch = Watch::new(
            Arc::clone(&clock),
            |_| (),
            move |hang| {
                notes(&kept, hang);
                sends.send(()).unwrap();
            },
        );
        watch.is_at("the walk", Duration::from_millis(100));
        clock.begins();
        clock.goes_on(Part::Ticks);
        // Nothing ends this frame.
        hears.recv_timeout(Duration::from_secs(4)).unwrap();
        let text = std::fs::read_to_string(keeps.folder().join("stability.json"));
        let report = StabilityReport::from_json(&text.unwrap()).unwrap();
        assert_eq!(report.outcome, Outcome::Hang);
        let why = report.crash_summary.unwrap();
        assert!(why.starts_with("the walk: nothing for "), "{why}");
        assert!(why.contains("ticks of the game"), "{why}");
    }

    #[test]
    fn a_way_is_followed_metre_by_metre_and_ends_at_its_end() {
        let way = [Vec3::ZERO, Vec3::X, Vec3::X * 2.0 + Vec3::Y];
        assert_eq!(along(&way, 0.5), Vec3::X * 0.5);
        assert_eq!(along(&way, 1.5), Vec3::new(1.5, 0.5, 0.0));
        assert!(along(&way, 9.0).x <= 2.0);
    }
}
