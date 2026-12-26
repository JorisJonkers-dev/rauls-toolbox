// SPDX-License-Identifier: GPL-3.0-only

//! The films of the engine: who wants one, which one is on, and what waits for it meanwhile.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::VecDeque;
use std::fmt;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use bevy::app::{App, Plugin, Update};
use bevy::ecs::message::{Message, MessageWriter};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut, SystemParam};
use bevy::time::{Real, Time};
use nvengine_assets::GameFiles;
use nvengine_audio::{Group, SoundRequest, SoundSystems, Sounds, VoiceId};
use nvengine_input::{
    Act, ActionChange, ActionDef, ActionId, Acts, Controls, Hands, InputContext, MenuSteps,
    declare_actions,
};
use nvengine_loop::{RunningGame, Stage};
use nvengine_settings::{SettingValue, Settings};
use nvengine_ui_bevy::LESS_MOTION;

use crate::files::{FilmFile, FilmFiles};
use crate::player::{FilmEnd, FilmPlayer, Heard};
use crate::slide::SlideFilm;
use crate::source::{FilmFrame, FilmSource};
use crate::world::World;

/// How long the words stay that tell the player to press again. A press after that is a first one again.
pub const ASKS: Duration = Duration::from_secs(4);

/// How many films wait at most. More are left out.
const MOST_WAITING: usize = 16;

/// A film that somebody wants to be shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilmRequest {
    /// Its path among the files of the game, such as `video/mine.film`, or of the engine.
    pub path: String,
    /// Whether the player can end it.
    pub can_end: bool,
    /// Which of its sounds is heard, when it has several.
    pub sound: usize,
}

impl FilmRequest {
    /// A film that the player can end, with its first sound.
    #[must_use]
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            can_end: true,
            sound: 0,
        }
    }
}

/// One film that was asked for. No two have the same number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FilmId(pub u64);

/// A film is over, or was not shown at all. Whoever asked for it can go on.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct FilmOver {
    /// Which one.
    pub id: FilmId,
    /// How it ended.
    pub end: FilmEnd,
}

/// Opens the films of one kind of file.
pub trait FilmReader: Send + Sync + 'static {
    /// The ending of the names of these files, in lower case and without its dot.
    fn ending(&self) -> &'static str;

    /// Opens a film, on the thread that reads it. The first picture may take its time.
    ///
    /// # Errors
    ///
    /// Returns why nothing of it can be shown.
    fn open(&self, file: FilmFile) -> Result<Box<dyn FilmSource>, String>;
}

/// Opens slide films.
#[derive(Debug, Clone, Copy)]
struct Slides;

impl FilmReader for Slides {
    fn ending(&self) -> &'static str {
        SlideFilm::ENDING
    }

    fn open(&self, file: FilmFile) -> Result<Box<dyn FilmSource>, String> {
        Ok(Box::new(SlideFilm::open(file)?))
    }
}

/// The films. Whoever wants one asks here, and hears in a [`FilmOver`] when it is over.
///
/// One film is on at a time, and the next one waits for it. While one is on, everything else that is heard is held, no key and no
/// button reaches a menu or the world, and the world of a player who is alone rests.
#[derive(Resource)]
// state: presentation
pub struct Films {
    readers: Vec<Arc<dyn FilmReader>>,
    /// The files of the engine itself.
    own: Option<Arc<dyn FilmFiles>>,
    asked: VecDeque<(FilmId, FilmRequest)>,
    /// Those that there was no room for, until somebody was told.
    left_out: Vec<(FilmId, FilmRequest)>,
    next: u64,
    on: Option<On>,
    ends: Vec<FilmId>,
    /// What the player did before the first film, and does again after the last one.
    before: Option<InputContext>,
    world: World,
}

/// The film that is on.
struct On {
    id: FilmId,
    request: FilmRequest,
    player: FilmPlayer,
    voice: Option<VoiceId>,
    /// For how long the player is still told to press again.
    asks: Duration,
}

impl Default for Films {
    fn default() -> Self {
        Self {
            readers: vec![Arc::new(Slides)],
            own: None,
            asked: VecDeque::new(),
            left_out: Vec::new(),
            next: 0,
            on: None,
            ends: Vec::new(),
            before: None,
            world: World::default(),
        }
    }
}

impl fmt::Debug for Films {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let on = self.on.as_ref().map(|on| &on.request);
        f.debug_struct("Films")
            .field("on", &on)
            .field("asked", &self.asked)
            .finish_non_exhaustive()
    }
}

impl Films {
    /// Asks for a film. It is shown as soon as those before it are over. One that is missing, that nothing reads or that is
    /// damaged costs one line in the run log and nothing else.
    pub fn play(&mut self, request: FilmRequest) -> FilmId {
        let id = FilmId(self.next);
        self.next += 1;
        if self.asked.len() < MOST_WAITING {
            self.asked.push_back((id, request));
        } else {
            self.left_out.push((id, request));
        }
        id
    }

    /// Ends a film, or takes it back when it has not begun.
    pub fn end(&mut self, id: FilmId) {
        self.ends.push(id);
    }

    /// Whether a film is on or waits.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.on.is_some() || !self.asked.is_empty()
    }

    /// Reads one more kind of film. It takes the place of the one before with the same ending.
    pub fn add_reader(&mut self, reader: impl FilmReader) {
        self.readers.retain(|one| one.ending() != reader.ending());
        self.readers.push(Arc::new(reader));
    }

    /// Says where the films of the engine itself are. A file of the game or of a mod with the same path goes before.
    pub fn use_files(&mut self, files: impl FilmFiles) {
        self.own = Some(Arc::new(files));
    }

    /// How far the film is that is on.
    #[must_use]
    pub fn now(&self) -> Option<Duration> {
        Some(self.on.as_ref()?.player.now())
    }

    /// What is seen of the film that is on: its picture with its words, when the first one is there.
    pub(crate) fn seen(&self) -> Option<Seen<'_>> {
        let on = self.on.as_ref()?;
        Some(Seen {
            id: on.id,
            frame: on.player.seen(),
            asks: !on.asks.is_zero(),
        })
    }

    /// The thread of the film that is on is as far ahead as it goes.
    #[cfg(test)]
    pub(crate) fn settle(&self) {
        if let Some(on) = &self.on {
            on.player.settle();
        }
    }

    /// Finds the file of a film and what reads it.
    fn open(
        &self,
        request: &FilmRequest,
        game: Option<&GameFiles>,
        less_motion: bool,
    ) -> Result<FilmPlayer, String> {
        let path = &request.path;
        let ending = Path::new(path).extension().unwrap_or_default();
        let ending = ending.to_string_lossy().to_lowercase();
        let game = game.map(|files| Arc::clone(&files.0) as Arc<dyn FilmFiles>);
        let mut places = game.into_iter().chain(self.own.clone());
        let files = places.find(|files| files.has(path));
        let files = files.ok_or("there is no such file")?;
        let reader = self.readers.iter().find(|one| one.ending() == ending);
        let reader = reader.ok_or("nothing reads films of this kind yet")?;
        let (reader, file) = (Arc::clone(reader), FilmFile::new(path.clone(), files));
        let file = file.with_less_motion(less_motion);
        Ok(FilmPlayer::new(move || reader.open(file), request.sound))
    }
}

/// What is seen of a film.
pub struct Seen<'a> {
    pub id: FilmId,
    pub frame: Option<&'a FilmFrame>,
    /// Whether the player is told to press again.
    pub asks: bool,
}

/// Ends the film that is on. Its keys are a choice of this engine.
fn end_action() -> ActionDef {
    let about =
        "Ends a film. The first press asks whether you mean it, and the second one ends it.";
    let keys =
        "key:Escape key:Enter key:NumpadEnter key:Space mouse:Left pad:South pad:East pad:Start";
    ActionDef::button(id(), InputContext::Film, "End the film", about, keys).told()
}

fn id() -> ActionId {
    ActionId::new("film.end")
}

/// What a film holds while it is on. None of it has to be there.
#[derive(SystemParam)]
struct Held<'w> {
    controls: Option<ResMut<'w, Controls>>,
    hands: Option<ResMut<'w, Hands>>,
    steps: Option<ResMut<'w, MenuSteps>>,
    sounds: Option<ResMut<'w, Sounds>>,
    game: Option<ResMut<'w, RunningGame>>,
}

/// Hears the player, ends what is over and begins what was asked for. It comes right after the input, so a press that ends a film
/// reaches nothing else.
fn direct(
    mut films: ResMut<'_, Films>,
    mut held: Held<'_>,
    mut over: MessageWriter<'_, FilmOver>,
    acts: Option<Res<'_, Acts>>,
    of_the_game: Option<Res<'_, GameFiles>>,
    settings: Option<Res<'_, Settings>>,
) {
    let films = &mut *films;
    for (id, request) in films.left_out.drain(..) {
        let end = FilmEnd::Refused("too many films wait already".to_owned());
        tell(&request.path, &end);
        over.write(FilmOver { id, end });
    }
    let ends = std::mem::take(&mut films.ends);
    films.asked.retain(|(id, _)| {
        let is_taken_back = ends.contains(id);
        if is_taken_back {
            let end = FilmEnd::Ended;
            over.write(FilmOver { id: *id, end });
        }
        !is_taken_back
    });
    if let Some(on) = &mut films.on {
        let is_ended = acts.is_some_and(|acts| on.hear(&acts)) || ends.contains(&on.id);
        let end = on.player.end().cloned();
        if let Some(end) = end.or_else(|| is_ended.then_some(FilmEnd::Ended)) {
            tell(&on.request.path, &end);
            if let (Some(voice), Some(sounds)) = (on.voice, &mut held.sounds) {
                sounds.stop(voice);
            }
            over.write(FilmOver { id: on.id, end });
            films.on = None;
        }
    }
    while films.on.is_none()
        && let Some((id, request)) = films.asked.pop_front()
    {
        let less_motion = settings.as_ref().is_some_and(|settings| {
            settings.value(LESS_MOTION.name()) == Some(&SettingValue::Bool(true))
        });
        match films.open(&request, of_the_game.as_deref(), less_motion) {
            Ok(player) => {
                tracing::info!(film = request.path, "a film begins");
                films.on = Some(On {
                    id,
                    request,
                    player,
                    voice: None,
                    asks: Duration::ZERO,
                });
            }
            Err(reason) => {
                let end = FilmEnd::Refused(reason);
                tell(&request.path, &end);
                over.write(FilmOver { id, end });
            }
        }
    }
    films.hold(&mut held);
}

impl On {
    /// Whether the player ends the film with what he did in this frame. Two keys in one frame are one press, because he has to
    /// see the hint before the second one counts.
    fn hear(&mut self, acts: &Acts) -> bool {
        let press = Act::Change(id(), ActionChange::Pressed);
        if !self.request.can_end || !acts.0.contains(&press) {
            return false;
        }
        let is_second = !self.asks.is_zero();
        self.asks = ASKS;
        is_second
    }
}

/// One line for a film that was not shown as it is.
fn tell(film: &str, end: &FilmEnd) {
    match end {
        FilmEnd::Whole | FilmEnd::Ended => tracing::info!(film, "a film is over"),
        FilmEnd::Damaged(reason) => {
            tracing::warn!(
                film,
                reason,
                "a film is damaged, and what can be read of it was shown"
            );
        }
        FilmEnd::Refused(reason) => tracing::warn!(film, reason, "a film is left out"),
    }
}

impl Films {
    /// Holds everything else while a film is on, and lets go of it after the last one.
    fn hold(&mut self, held: &mut Held<'_>) {
        let is_on = self.on.is_some();
        // Also in the frame in which the last film ends: the press that ended it is no press on a menu.
        let hides = is_on || self.before.is_some();
        if let Some(controls) = &mut held.controls {
            let now = controls.context();
            if now != InputContext::Film && (is_on || self.before.is_some()) {
                // Somebody else can choose what the player does meanwhile, such as a menu that opens. That is for after the film.
                self.before = Some(now);
            }
            if !is_on {
                if let Some(before) = self.before.take() {
                    controls.enter(before);
                }
            } else if now != InputContext::Film {
                controls.enter(InputContext::Film);
            }
        }
        if hides {
            // A menu below the film sees neither the mouse nor a key, also in the frame in which somebody opened it.
            if let Some(hands) = &mut held.hands {
                **hands = Hands::default();
            }
            if let Some(steps) = &mut held.steps {
                steps.0.clear();
            }
        }
        if let Some(sounds) = &mut held.sounds {
            sounds.alone(is_on.then_some(Group::Films));
        }
        self.world.rest(is_on, held.game.as_deref_mut());
    }
}

/// Lets the film that is on go on by a frame, with the clock of its sound.
pub fn go_on(
    mut films: ResMut<'_, Films>,
    time: Res<'_, Time<Real>>,
    sounds: Option<ResMut<'_, Sounds>>,
) {
    let Some(on) = &mut films.on else {
        return;
    };
    let passed = time.delta();
    on.asks = on.asks.saturating_sub(passed);
    let heard = match (&sounds, on.voice) {
        (Some(sounds), Some(voice)) if sounds.is_on(voice) => {
            sounds.position(voice).map_or(Heard::Soon, Heard::At)
        }
        (Some(_), None) => Heard::Soon,
        _ => Heard::Nothing,
    };
    on.player.go_on(passed, heard);
    let Some(mut sounds) = sounds else {
        return;
    };
    match on.voice {
        None => {
            if let Some(sound) = on.player.sound() {
                let request = SoundRequest::new(&*on.request.path, Group::Films);
                on.voice = Some(sounds.play_live(request, sound));
            }
        }
        Some(voice) if on.player.is_deaf() && sounds.is_on(voice) => sounds.stop(voice),
        Some(_) => {}
    }
}

/// Has the films, without anything that draws them.
#[derive(Debug, Clone, Copy, Default)]
pub struct FilmsPlugin;

impl Plugin for FilmsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Films>()
            .add_message::<FilmOver>()
            .add_systems(
                Update,
                (
                    direct.after(Stage::Input).before(Stage::Step),
                    go_on.after(SoundSystems).in_set(Stage::Present),
                ),
            );
        declare_actions(app, [end_action()]);
    }
}

#[cfg(test)]
mod tests;
