// SPDX-License-Identifier: GPL-3.0-only

//! A game begins, is saved, is loaded and ends, as the player wants it in the menus and with his keys.
//!
//! The pages with the saves are in `nvengine-ui-bevy`. Here is what follows from them: a new character gets its number, and each
//! save goes to the character that is played.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod card;
mod keys;
mod making;
mod pace;
mod shelf;

use std::hash::{BuildHasher, RandomState};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bevy::app::{App, Last, Plugin, Startup, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Local, Res, ResMut};
use bevy::ecs::world::World;
use bevy::math::Vec3;
use nvengine_input::{Acts, declare_actions, grant_here, send};
use nvengine_loop::{Frame, RunningGame, Saves, Stage};
use nvengine_render::{SceneSystems, Sky};
use nvengine_render_wgpu::Shots;
use nvengine_settings::{Settings, declare};
use nvengine_ui::screens::pause::{self, Here, Leaving, May, Saved};
use nvengine_ui::screens::{load, start};
use nvengine_ui::{Moon, UiAnswer, When};
use nvengine_ui_bevy::{MenuSystems, Menus, Pictures, Playing, close_load};
use nvengine_world::Portion;
use nvsim_actors::commands::{join, renumber};
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_actors::{ActorCommand, ActorValue, CharacterId, FIRST, People};
use nvsim_core::{Grants, Stores};
use nvsim_game::plays;
use nvsim_save::{SaveKind, SaveName};
use nvsim_time::stores::clock::clock_in;
use nvsim_world::Space;
use nvsim_world::stores::spaces::{SPACES, space_of};

use crate::arrive::Answers;
use crate::beside::Notes;
use crate::menu::close;
use crate::names::{Said, learn};
use crate::play::Enters;
use crate::rest::is_paused;
use crate::{Names, Play, talk};

use card::Played;
use making::{Begins, Made, Making, SavedGame};
use shelf::Shelf;

/// The number of every character in a save from before each of them had its own.
const OLD: CharacterId = CharacterId(1);

/// A save goes on without its picture when that is not there after so many frames.
const MOST_FRAMES: u32 = 30;

/// So long somebody is in another place before the game saves by itself. Then what stands there is seen, for the picture.
const SETTLED: Duration = Duration::from_secs(1);

/// Begins, saves, loads and ends games as the player wants it, and tells the menus what can be done now.
#[derive(Debug, Clone, Copy, Default)]
pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        declare(app, keys::defs());
        declare_actions(app, keys::actions());
        app.init_resource::<Session>()
            .init_resource::<Acts>()
            .init_resource::<Names>()
            .init_resource::<Said>()
            .add_systems(Update, learn.before(Stage::Step))
            .add_systems(Startup, |mut saves: ResMut<'_, Saves>| saves.look())
            .add_systems(Last, pace::keep)
            .add_systems(
                Update,
                (
                    keys::load,
                    follow,
                    take_up,
                    by_itself,
                    hear_of_the_save,
                    save,
                    tell,
                )
                    .chain()
                    .in_set(MenuSystems::Follow)
                    .before(SceneSystems),
            );
    }
}

/// What is known about the game that runs, besides its state.
#[derive(Resource, Debug, Default)]
// state: presentation
pub(crate) struct Session {
    /// Who plays it. Nothing when no game runs.
    played: Option<Played>,
    /// How much of it was played since it was saved or loaded. Nothing when it never was.
    since_save: Option<Duration>,
    /// The last save of it.
    last: Option<SaveName>,
    /// The save that is wanted, and begins as soon as none is being written.
    wanted: Option<SaveKind>,
    /// The save that is being written, and for how many frames it has waited for its picture. The player hears how it ends.
    writing: Option<(SaveKind, u32)>,
    way: Way,
    /// The game that the player waits for, a new one or a saved one.
    making: Making,
}

/// Where the player is, and for how long when he went there himself.
#[derive(Debug, Default)]
struct Way(Option<(Space, Option<Duration>)>);

impl Way {
    /// He is here, and so much time went by. It says once for each door that he has gone through it and is settled.
    fn goes(&mut self, here: Space, time: Duration) -> bool {
        match &mut self.0 {
            Some((before, since)) if *before == here => {
                let so_long = since.map(|since| since + time);
                let is_settled = so_long.is_some_and(|so_long| so_long >= SETTLED);
                *since = so_long.filter(|_| !is_settled);
                is_settled
            }
            Some(before) => {
                *before = (here, Some(Duration::ZERO));
                false
            }
            // Here a game began or goes on.
            none => {
                *none = Some((here, None));
                false
            }
        }
    }
}

impl Session {
    /// The name of whoever plays, while a game runs.
    pub(crate) fn name(&self) -> Option<&str> {
        self.played.as_ref().map(|played| played.name.as_str())
    }

    /// The number of whoever plays, while a game runs. It says which session it is: another save has another one.
    pub(crate) fn number(&self) -> Option<CharacterId> {
        self.played.as_ref().map(|played| played.id)
    }

    /// Whether a game is made, which takes seconds. Until it is there nothing of its place is on the way.
    pub(crate) const fn is_making(&self) -> bool {
        self.making.is_busy()
    }

    /// Another game runs from now on.
    fn begins(&mut self, played: Played, from: Option<SaveName>) {
        *self = Self {
            played: Some(played),
            since_save: from.is_some().then_some(Duration::ZERO),
            last: from,
            ..Self::default()
        };
    }

    /// Asks for a save. One that the player wants himself comes before one that the game makes.
    fn wants(&mut self, kind: SaveKind) {
        if self.wanted.is_none_or(|wanted| wanted == SaveKind::Auto) {
            self.wanted = Some(kind);
        }
    }
}

/// What whoever plays alone may do: everything that a player does, to come into the world, and to let it rest.
fn alone() -> Grants {
    grant_here(Grants::new(), |grants, player| {
        let grants = plays(grants, player).with(player.clone(), nvsim_actors::RUN);
        // He looks into his own pockets and drops what is in them.
        let grants = grants.with(player.clone(), nvsim_items::WRITE);
        grants.with(player.clone(), nvsim_time::RUN)
    })
}

/// The number of a new character.
///
/// This is the one place where one is made. It is random, so that nobody has to know the other characters: not those of another
/// machine either, with whom this one may play one day. It enters the game in the command [`join::Command`], and from then on it is
/// in the state, so the game goes on in the same way everywhere.
fn new_number() -> CharacterId {
    loop {
        // The keys of this hash come from the random numbers of the system.
        let number = RandomState::new().hash_one(SystemTime::now());
        // These two have a meaning.
        if number > OLD.0 {
            return CharacterId(number);
        }
    }
}

/// The seconds since the start of 1970.
fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.unwrap_or_default().as_secs()
}

/// A game before its first tick.
fn new_game(play: &Play) -> Result<RunningGame, String> {
    let simulation = (play.starts)(alone());
    let simulation = simulation.map_err(|why| format!("The game cannot begin: {why}"))?;
    Ok(RunningGame::new(simulation))
}

fn not_loaded(why: &impl ToString) -> String {
    format!("The save cannot be loaded: {}", why.to_string())
}

/// Whoever this save belongs to, as far as the list of the saves says.
fn owner(saves: &Saves, name: &SaveName) -> Option<Played> {
    let list = saves.list().map_or(&[][..], |list| &list[..]);
    let entry = list.iter().find(|save| save.name == *name)?;
    Played::of(entry.card()?)
}

/// Brings the player into a game that goes on from a save, and says who he is: its `owner`, or a new one with this name.
fn goes_on(
    game: &mut RunningGame,
    enters: &Enters,
    owner: Option<Played>,
    new_name: String,
) -> Played {
    let time = game.ticks_per_second().get();
    let time = Duration::from_secs(game.world().tick().0 / u64::from(time));
    let played = owner.unwrap_or_else(|| Played::new(new_number(), new_name, time));

    // The one of this machine has a body, unless the save is from a time when somebody else had this place.
    let players = game.world().stores().get(PLAYERS);
    let all: Vec<_> = players.iter().map(|(_, character)| *character).collect();
    let here = all.iter().find(|one| one.player() == Some(FIRST));
    let there = here.or_else(|| all.iter().find(|one| one.id == OLD));
    let there = there.map_or(played.id, |character| character.id);
    enter(game, enters, there);
    if there != played.id {
        let (from, to) = (there, played.id);
        let named = renumber::Command { from, to };
        send(game, game.next_tick(), ActorCommand::from(named).into());
    }
    played
}

/// Brings the player into the world, when he is not in it already as he is in a save. A character that the save has stands
/// where it was, and a new one where a new game begins.
fn enter(game: &mut RunningGame, enters: &Enters, character: CharacterId) {
    if body_of(game.world().stores().get(PLAYERS), FIRST).is_some() {
        return;
    }
    let Enters {
        base,
        space,
        at,
        around,
    } = *enters;
    let command = join::Command {
        player: FIRST,
        character,
        base,
        space,
        at,
        around,
    };
    send(game, game.next_tick(), ActorCommand::from(command).into());
}

/// What the player wants with his games.
enum Wish {
    /// A new character with this name.
    Begin(String),
    GoOn(SaveName),
    Save(SaveKind),
    Leave,
    Name(SaveName, String),
    Delete(Vec<SaveName>),
}

impl Wish {
    fn of(answer: &UiAnswer, saves: &Saves) -> Option<Self> {
        if start::Wish::of(answer) == Some(start::Wish::GoOn) {
            return Some(Self::GoOn(shelf::newest(saves, None)?));
        }
        if let Some(wish) = pause::Wish::of(answer) {
            return match wish {
                pause::Wish::Save => Some(Self::Save(SaveKind::ByHand)),
                pause::Wish::Leave(Leaving::ToFirstScreen) => Some(Self::Leave),
                _ => None,
            };
        }
        let name = |key: &str| key.parse::<SaveName>().ok();
        match load::Wish::of(answer)? {
            load::Wish::Begin(name) => Some(Self::Begin(name)),
            load::Wish::Load(key) => Some(Self::GoOn(name(&key)?)),
            load::Wish::Name(key, title) => Some(Self::Name(name(&key)?, title)),
            load::Wish::Delete(key) => Some(Self::Delete(vec![name(&key)?])),
            load::Wish::DeleteCharacter(key) => Some(Self::Delete(shelf::all_of(saves, &key))),
            _ => None,
        }
    }
}

/// Does what the player wants in the menus, and with his keys while he plays.
#[expect(
    clippy::too_many_arguments,
    reason = "a game is made of what many crates have"
)]
pub(crate) fn follow(
    mut commands: Commands<'_, '_>,
    mut answers: Answers<'_, '_>,
    acts: Res<'_, Acts>,
    mut menus: ResMut<'_, Menus>,
    mut saves: ResMut<'_, Saves>,
    mut session: ResMut<'_, Session>,
    mut notes: ResMut<'_, Notes>,
    game: Option<Res<'_, RunningGame>>,
) {
    let answers = answers.read();
    let wishes = answers.iter().filter_map(|one| Wish::of(&one.0, &saves));
    let mut wishes: Vec<_> = wishes.collect();
    if session.played.is_some() && keys::saves(&acts) {
        wishes.push(Wish::Save(SaveKind::Quick));
    }
    for wish in wishes {
        let done = match wish {
            Wish::Begin(name) => {
                let name = if name.is_empty() {
                    next_name(&menus, &saves)
                } else {
                    name
                };
                session.making.wants(Begins::New(name));
                Ok(())
            }
            Wish::GoOn(name) => {
                let next = next_name(&menus, &saves);
                let from = SavedGame::new(name, next);
                // One that runs has its files already, so it only gets the other state.
                let begins = match &game {
                    Some(game) => Begins::Again(game.loader(), from),
                    None => Begins::Saved(from),
                };
                session.making.wants(begins);
                Ok(())
            }
            Wish::Save(kind) => {
                session.wants(kind);
                Ok(())
            }
            Wish::Leave => {
                commands.queue(|world: &mut World| {
                    if let Some(game) = world.remove_resource::<RunningGame>() {
                        game.ends();
                    }
                });
                notes.forget();
                *session = Session::default();
                talk::close(&mut menus);
                Ok(())
            }
            Wish::Name(name, title) => {
                let named = saves.give_title(&name, &title);
                named.map_err(|why| format!("The save has no other name: {why}"))
            }
            Wish::Delete(names) => {
                if session
                    .last
                    .as_ref()
                    .is_some_and(|last| names.contains(last))
                {
                    // What is played now is in no save any more, or in an older one.
                    session.last = None;
                    session.since_save = None;
                }
                let deleted = saves.delete(&names, now());
                deleted.map_err(|why| format!("The save was not deleted: {why}"))
            }
        };
        if let Err(why) = done {
            notes.tell(why);
        }
    }
}

/// Puts the game that the player waits for into the world, when it is made.
#[expect(
    clippy::too_many_arguments,
    reason = "a game is made of what many crates have"
)]
fn take_up(
    mut commands: Commands<'_, '_>,
    mut menus: ResMut<'_, Menus>,
    mut saves: ResMut<'_, Saves>,
    mut session: ResMut<'_, Session>,
    mut notes: ResMut<'_, Notes>,
    mut game: Option<ResMut<'_, RunningGame>>,
    portion: Option<Res<'_, Portion>>,
    play: Res<'_, Play>,
) {
    if !session.is_making() {
        return;
    }
    // A test and a picture count on it that every run has the same frames.
    let waits = portion.is_none_or(|portion| !portion.is_limited());
    let (played, from) = match session.making.goes_on(&play, &mut saves, waits) {
        Some(Ok(Made::Game {
            game,
            cells,
            played,
            from,
        })) => {
            commands.insert_resource(cells);
            commands.insert_resource(game);
            (played, from)
        }
        Some(Ok(Made::State(loaded, from))) => {
            let Some(game) = &mut game else { return };
            game.take_up(loaded);
            let SavedGame {
                save,
                owner,
                new_name,
            } = from;
            let played = goes_on(game, &play.enters, owner, new_name);
            (played, Some(save))
        }
        Some(Err(why)) => {
            notes.tell(why);
            return;
        }
        None => return,
    };
    session.begins(played, from);
    plays_on(&mut menus, &mut notes);
}

/// The name of the next character until the player gives it one.
fn next_name(menus: &Menus, saves: &Saves) -> String {
    load::next_name(menus.0.texts(), shelf::how_many(saves))
}

/// A game is there, so no menu is, and nothing that was said about another one.
fn plays_on(menus: &mut Menus, notes: &mut Notes) {
    notes.forget();
    close_load(menus);
    close(menus, start::id());
    close(menus, pause::id());
}

/// Asks for a save when the player has gone through a door.
fn by_itself(
    game: Option<Res<'_, RunningGame>>,
    frame: Res<'_, Frame>,
    settings: Res<'_, Settings>,
    mut session: ResMut<'_, Session>,
) {
    let Some(game) = game else { return };
    let stores = game.world().stores();
    let body = body_of(stores.get(PLAYERS), FIRST);
    let space = body.and_then(|body| space_of(stores.forms(), stores.get(SPACES), body));
    let Some(space) = space else { return };
    if session.way.goes(space, time_of(&frame, &game)) && keys::autosaves(&settings) > 0 {
        session.wants(SaveKind::Auto);
    }
}

/// How much of the game was played in this frame.
fn time_of(frame: &Frame, game: &RunningGame) -> Duration {
    if is_paused(game) {
        Duration::ZERO
    } else {
        Duration::from_secs(1) * frame.ticks / game.ticks_per_second().get()
    }
}

/// Begins the save that is wanted, and gives the one that is being written its picture.
#[expect(
    clippy::too_many_arguments,
    reason = "a save is made of what many crates have"
)]
fn save(
    mut saves: ResMut<'_, Saves>,
    mut session: ResMut<'_, Session>,
    mut shots: Option<ResMut<'_, Shots>>,
    mut notes: ResMut<'_, Notes>,
    game: Option<Res<'_, RunningGame>>,
    settings: Res<'_, Settings>,
    names: Res<'_, Names>,
    play: Res<'_, Play>,
) {
    if saves.awaits_a_picture() {
        let shot = shots.as_ref().and_then(|shots| shots.take());
        let waited = session.writing.as_mut().map(|(_, frames)| {
            *frames += 1;
            *frames
        });
        if let Some(shot) = shot {
            saves.give_picture(Some(Box::new(move || shot.jpeg())));
        } else if waited.is_none_or(|frames| frames > MOST_FRAMES) {
            saves.give_picture(None);
        }
    }
    let Some(game) = game else { return };
    if saves.is_writing() {
        return;
    }
    let (Some(kind), Some(played)) = (session.wanted.take(), &session.played) else {
        return;
    };
    let card = card::of(&game, &names, play.game, played, (kind, now()));
    let keep = keys::kept(&settings, kind);
    match saves.save_next(&game, card, keep, shots.is_some()) {
        Ok(()) => {
            session.writing = Some((kind, 0));
            if let Some(shots) = &mut shots {
                shots.ask();
            }
        }
        Err(why) => notes.tell(not_saved(&why)),
    }
}

fn not_saved(why: &impl ToString) -> String {
    format!("The game was not saved: {}", why.to_string())
}

/// Tells the player how a save ended.
fn hear_of_the_save(
    saves: Res<'_, Saves>,
    mut session: ResMut<'_, Session>,
    mut notes: ResMut<'_, Notes>,
) {
    if session.writing.is_none() || saves.is_writing() {
        return;
    }
    session.writing = None;
    let Some(last) = saves.last() else { return };
    if let Err(why) = &last.done {
        notes.tell(not_saved(why));
        return;
    }
    session.last.clone_from(&last.name);
    session.since_save = Some(Duration::ZERO);
    notes.tell("Game saved.");
}

/// Where the player is, when, and in what state: as much of it as the simulation has. It has no level yet, and nothing in it
/// says which quest the player follows.
fn here(game: &RunningGame, names: &Names, sky: &Sky) -> Here {
    let stores = game.world().stores();
    let body = body_of(stores.get(PLAYERS), FIRST);
    let stands = |value| {
        let people = People::of(stores);
        let [now, whole] = [
            people.now(body?, value).ok()?,
            people.whole(body?, value).ok()?,
        ];
        in_whole_numbers(now, whole)
    };
    Here {
        place: place(stores, names).map(str::to_owned),
        when: Some(when(stores)),
        moon: moon(sky),
        health: stands(ActorValue::HEALTH),
        action_points: stands(ActorValue::ACTION_POINTS),
        ..Here::default()
    }
}

/// The name of the place where the player is, when it has one.
fn place<'a>(stores: &Stores, names: &'a Names) -> Option<&'a str> {
    let body = body_of(stores.get(PLAYERS), FIRST)?;
    let (Space::World(form) | Space::Inside(form)) =
        space_of(stores.forms(), stores.get(SPACES), body)?;
    Some(names.of(form)).filter(|name| !name.is_empty())
}

/// How much somebody has of something, and the most that he can have. Only whoever has all of it sees all of it, and whoever has
/// a little left does not see nothing.
#[expect(
    clippy::cast_possible_truncation,
    reason = "what a player has of something is small, and the menus show whole numbers"
)]
fn in_whole_numbers(now: f32, whole: f32) -> Option<[i64; 2]> {
    let most = whole.round() as i64;
    let now = if now >= whole {
        most
    } else {
        let least = i64::from(now > 0.0);
        (now.floor() as i64).min(most - 1).max(least)
    };
    (most > 0).then_some([now, most])
}

/// The day and the minute that the clock of the game shows.
fn when(stores: &Stores) -> When {
    let clock = clock_in(stores);
    let (date, now) = (clock.date(), clock.now());
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "an hour is from 0 to less than 24, and what is cut off are the seconds"
    )]
    let [hour, minute] = [now.hour(), now.hour().fract() * 60.0].map(|part| part as u8);
    let days = now.whole_days().cast_signed();
    When {
        year: date.year,
        // The one of the game begins at 0.
        month: date.month + 1,
        day: date.day,
        weekday: Some(clock.first_day().weekday_after(days)),
        hour,
        minute,
    }
}

/// The moon as it is in the sky. There is none when the sky is not the real one.
fn moon(sky: &Sky) -> Option<Moon> {
    let sky = sky.0.as_ref()?;
    let (moon, sun) = (sky.moon.direction, sky.sun.direction);
    let lit = 0.5 * (1.0 - sky.moon.to_sun.dot(moon));
    // It grows while it is to the east of the sun, seen from above the north pole of the sky.
    let north = sky.from_stars * Vec3::Z;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 0 to 100"
    )]
    let lit = (100.0 * lit.clamp(0.0, 1.0)).round() as u8;
    Some(Moon {
        lit,
        grows: sun.cross(moon).dot(north) > 0.0,
    })
}

/// Keeps what the menus say about the game as it is, and about the saves.
#[expect(
    clippy::too_many_arguments,
    reason = "the menus say something about everything"
)]
pub(crate) fn tell(
    saves: Res<'_, Saves>,
    frame: Res<'_, Frame>,
    game: Option<Res<'_, RunningGame>>,
    names: Res<'_, Names>,
    sky: Option<Res<'_, Sky>>,
    play: Res<'_, Play>,
    mut pictures: Option<ResMut<'_, Pictures>>,
    mut session: ResMut<'_, Session>,
    mut shelf: Local<'_, Shelf>,
    mut playing: ResMut<'_, Playing>,
) {
    if let Some(game) = &game {
        let time = time_of(&frame, game);
        let session = &mut *session;
        let since = session.since_save.iter_mut();
        let played = session.played.iter_mut().map(|played| &mut played.time);
        since.chain(played).for_each(|all| *all += time);
    }
    let is_new = shelf.follow(&saves, session.played.as_ref().map(|one| one.id), now());
    if let (true, Some(pictures)) = (is_new, &mut pictures) {
        pictures.put_saves(shelf.pictures(&play.saves));
    }
    let may = |can: bool| if can { May::Yes } else { May::NotNow };
    let mut now = playing.clone();
    now.at_the_start.go_on = may(shelf.newest.is_some());
    now.at_the_start.load = may(shelf.saves > 0);
    now.at_the_start.new_game = May::Yes;
    now.in_the_pause.load = may(shelf.saves > 0);
    let is_saving = session.writing.is_some() || session.wanted.is_some();
    now.in_the_pause.save = may(!is_saving);
    now.saved = match session.since_save {
        None => Saved::Never,
        // The menus say it in minutes, so a second is exact enough, and they change no more often.
        Some(since) if since.as_secs() == 0 => Saved::All,
        Some(since) => Saved::Until(Duration::from_secs(since.as_secs())),
    };
    now.saves = Some(shelf.saves);
    now.characters.clone_from(&shelf.characters);
    now.last_save.clone_from(&shelf.newest);
    now.here = game.as_ref().map_or_else(Here::default, |game| {
        here(game, &names, sky.as_deref().unwrap_or(&Sky(None)))
    });
    if *playing != now {
        *playing = now;
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::App;
    use nvengine_loop::LoopPlugins;
    use nvengine_render::CameraState;
    use nvengine_settings::SettingsPlugins;
    use nvengine_sky::{Civil, SkyPlugins, SkyTime};

    use super::*;

    #[test]
    fn the_game_saves_by_itself_once_for_each_door_and_not_where_it_begins() {
        let [outside, house] = [1, 2].map(|number| Space::Inside(nvsim_testkit::id(0, number)));
        let half = SETTLED / 2;
        let mut way = Way::default();
        let mut goes = |here, times| (0..times).filter(|_| way.goes(here, half)).count();
        // A game begins or was loaded here.
        assert_eq!(goes(outside, 9), 0);
        assert_eq!(goes(house, 2), 0);
        assert_eq!(goes(house, 9), 1);
        // Whoever only looks in saves nothing there.
        assert_eq!(goes(outside, 2), 0);
        assert_eq!(goes(house, 2), 0);
        assert_eq!(goes(outside, 9), 1);
    }

    #[test]
    fn a_new_character_has_a_number_that_no_old_save_has() {
        let numbers: std::collections::BTreeSet<_> = (0..100).map(|_| new_number()).collect();
        assert_eq!(numbers.len(), 100);
        assert!(!numbers.contains(&OLD));
    }

    #[test]
    fn what_the_player_wants_himself_comes_before_what_the_game_does() {
        let mut session = Session::default();
        for kind in [
            SaveKind::Auto,
            SaveKind::Quick,
            SaveKind::Auto,
            SaveKind::ByHand,
        ] {
            session.wants(kind);
        }
        assert_eq!(session.wanted, Some(SaveKind::Quick));
    }

    #[test]
    fn whoever_lacks_a_little_is_not_shown_as_whole_and_whoever_has_a_little_not_as_dead() {
        let cases = [
            ([100.0, 100.0], Some([100, 100])),
            ([99.1, 100.0], Some([99, 100])),
            ([99.2, 99.4], Some([98, 99])),
            ([100.6, 100.6], Some([101, 101])),
            ([120.0, 100.0], Some([100, 100])),
            ([0.3, 100.0], Some([1, 100])),
            ([0.0, 100.0], Some([0, 100])),
            ([-4.0, 100.0], Some([0, 100])),
            ([0.0, 0.0], None),
        ];
        for ([now, whole], expected) in cases {
            assert_eq!(in_whole_numbers(now, whole), expected, "{now} of {whole}");
        }
    }

    #[test]
    fn the_moon_of_the_menus_is_the_one_in_the_sky() {
        let mut app = App::new();
        app.add_plugins((SettingsPlugins, LoopPlugins, SkyPlugins))
            .init_resource::<CameraState>();
        app.update();
        assert_eq!(moon(app.world().resource::<Sky>()), None);
        let mut on = |year, month, day| {
            let noon = Civil::new(year, month, day, 43_200.0).unwrap();
            app.insert_resource(SkyTime(Some(noon)));
            app.update();
            moon(app.world().resource::<Sky>()).unwrap()
        };
        // An eclipse of the sun, and what every calendar has for the four weeks after it.
        let new = on(2024, 4, 8);
        let half = on(2024, 4, 15);
        let full = on(2024, 4, 23);
        let other_half = on(2024, 5, 1);
        assert!(new.lit <= 1, "{new:?}");
        assert!((42..=58).contains(&half.lit) && half.grows, "{half:?}");
        assert!(full.lit >= 98, "{full:?}");
        let shrinks = !other_half.grows;
        assert!(
            (42..=58).contains(&other_half.lit) && shrinks,
            "{other_half:?}"
        );
    }
}
