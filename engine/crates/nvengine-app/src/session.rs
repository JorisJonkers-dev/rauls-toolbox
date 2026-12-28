// SPDX-License-Identifier: GPL-3.0-only

//! A game begins, is saved, is loaded and ends, as the player wants it in the menus.
//!
//! There is one save, the [`newest`], until there is a menu with a list of them.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod making;
mod pace;

use std::time::Duration;

use bevy::app::{App, Last, Plugin, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Res, ResMut};
use bevy::ecs::world::World;
use bevy::math::Vec3;
use nvengine_input::{grant_here, send};
use nvengine_loop::{Frame, RunningGame, SaveReader, Saves};
use nvengine_render::Sky;
use nvengine_ui::screens::pause::{self, Here, Leaving, May, Saved};
use nvengine_ui::screens::start;
use nvengine_ui::{Moon, When};
use nvengine_ui_bevy::{Answered, MenuSystems, Menus, Playing};
use nvengine_world::Portion;
use nvsim_actors::commands::join;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_actors::{ActorCommand, ActorValue, CharacterId, FIRST, People};
use nvsim_core::{Grants, Stores};
use nvsim_game::plays;
use nvsim_save::SaveName;
use nvsim_time::stores::clock::clock_in;
use nvsim_world::Space;
use nvsim_world::stores::spaces::{SPACES, space_of};

use self::making::{Begins, Made, Making};
use crate::arrive::Answers;
use crate::beside::Notes;
use crate::menu::close;
use crate::play::Enters;
use crate::rest::is_paused;
use crate::{Names, Play, talk};

/// The character that the player of this machine plays. A save can have more of them, one for each player of a session.
const MINE: CharacterId = CharacterId(1);

/// Begins, saves, loads and ends games as the menus want it, and tells the menus what can be done now.
#[derive(Debug, Clone, Copy, Default)]
pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Session>().add_systems(Last, pace::keep);
        app.add_systems(
            Update,
            (follow, take_up, hear_of_the_save, tell)
                .chain()
                .in_set(MenuSystems::Follow),
        );
    }
}

/// The name of the one save.
///
/// # Panics
///
/// Never: the name is one.
#[must_use]
pub fn newest() -> SaveName {
    "newest".parse().expect("it has only small letters")
}

/// What the menus have to know about the saves.
#[derive(Resource, Debug, Default)]
// state: presentation
pub(crate) struct Session {
    /// Whether there is a save. Nothing until somebody looked.
    has_save: Option<bool>,
    /// How much of the game that runs was played since it was saved or loaded. Nothing when it never was.
    since_save: Option<Duration>,
    /// A save is being written, and the player hears how it ends.
    is_saving: bool,
    /// The game that the player waits for, a new one or a saved one.
    making: Making,
}

impl Session {
    /// Whether a game is made, which takes seconds. Until it is there nothing of its place is on the way.
    pub(crate) const fn is_making(&self) -> bool {
        self.making.is_busy()
    }
}

/// What whoever plays alone may do: everything that a player does, to come into the world, and to let it rest.
fn alone() -> Grants {
    grant_here(Grants::new(), |grants, player| {
        let grants = plays(grants, player).with(player.clone(), nvsim_actors::RUN);
        grants.with(player.clone(), nvsim_time::RUN)
    })
}

/// A game before its first tick: a new one, or the one of the save.
fn begin(play: &Play, saves: Option<&SaveReader>) -> Result<RunningGame, String> {
    let simulation =
        (play.starts)(alone()).map_err(|why| format!("The game cannot begin: {why}"))?;
    let mut game = RunningGame::new(simulation);
    if let Some(saves) = saves {
        let loaded = saves.load(&mut game, &newest(), &[]);
        loaded.map_err(|why| not_loaded(&why))?;
    }
    enter(&mut game, &play.enters);
    Ok(game)
}

fn not_loaded(why: &impl ToString) -> String {
    format!("The save cannot be loaded: {}", why.to_string())
}

/// Brings the player into the world, when he is not in it already as he is in a save. A character that the save has stands
/// where it was, and a new one where a new game begins.
fn enter(game: &mut RunningGame, enters: &Enters) {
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
        character: MINE,
        base,
        space,
        at,
        around,
    };
    send(game, game.next_tick(), ActorCommand::from(command).into());
}

/// Does what the player wants in the first screen and in the pause.
pub(crate) fn follow(
    mut commands: Commands<'_, '_>,
    mut answers: Answers<'_, '_>,
    mut menus: ResMut<'_, Menus>,
    mut saves: ResMut<'_, Saves>,
    mut session: ResMut<'_, Session>,
    mut notes: ResMut<'_, Notes>,
    game: Option<Res<'_, RunningGame>>,
) {
    for Answered(answer) in &answers.read() {
        if let Some(wish) = start::Wish::of(answer) {
            match wish {
                start::Wish::NewGame => session.making.wants(Begins::New),
                start::Wish::GoOn | start::Wish::Load => session.making.wants(Begins::Saved),
                _ => {}
            }
        } else if let Some(wish) = pause::Wish::of(answer)
            && let Some(game) = &game
        {
            match wish {
                pause::Wish::Save => match saves.save(game, newest()) {
                    Ok(()) => session.is_saving = true,
                    Err(why) => notes.tell(not_saved(&why)),
                },
                pause::Wish::Load => session.making.wants(Begins::Again(game.loader())),
                pause::Wish::Leave(Leaving::ToFirstScreen) => {
                    commands.queue(|world: &mut World| {
                        if let Some(game) = world.remove_resource::<RunningGame>() {
                            game.ends();
                        }
                    });
                    notes.forget();
                    session.since_save = None;
                    talk::close(&mut menus);
                }
                _ => {}
            }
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
    let Some(made) = session.making.goes_on(&play, &mut saves, waits) else {
        return;
    };
    let made = match made {
        Ok(made) => made,
        Err(why) => {
            notes.tell(why);
            return;
        }
    };
    session.since_save = (!matches!(made, Made::New(..))).then_some(Duration::ZERO);
    notes.forget();
    match made {
        Made::New(new, cells) | Made::Saved(new, cells) => {
            commands.insert_resource(cells);
            commands.insert_resource(new);
            close(&mut menus, start::id());
        }
        Made::Again(loaded) => {
            if let Some(game) = &mut game {
                game.take_up(loaded);
                enter(game, &play.enters);
                close(&mut menus, pause::id());
            }
        }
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
    if !session.is_saving || saves.writing().is_some() {
        return;
    }
    session.is_saving = false;
    if let Some(Err(why)) = saves.last().map(|saved| &saved.done) {
        notes.tell(not_saved(why));
        return;
    }
    session.has_save = Some(true);
    session.since_save = Some(Duration::ZERO);
    notes.tell("Game saved.");
}

/// Where the player is, when, and in what state: as much of it as the simulation has. It has no level yet, and nothing in it
/// says which quest the player follows.
fn here(game: &RunningGame, names: &Names, sky: &Sky) -> Here {
    let stores = game.world().stores();
    let body = body_of(stores.get(PLAYERS), FIRST);
    let space = body.and_then(|body| space_of(stores.forms(), stores.get(SPACES), body));
    let place = space.map(|space| match space {
        Space::World(form) | Space::Inside(form) => names.of(form),
    });
    let place = place.filter(|name| !name.is_empty());
    let stands = |value| {
        let people = People::of(stores);
        let [now, whole] = [
            people.now(body?, value).ok()?,
            people.whole(body?, value).ok()?,
        ];
        in_whole_numbers(now, whole)
    };
    Here {
        place: place.map(str::to_owned),
        when: Some(when(stores)),
        moon: moon(sky),
        health: stands(ActorValue::HEALTH),
        action_points: stands(ActorValue::ACTION_POINTS),
        ..Here::default()
    }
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

/// Keeps what the menus say about the game as it is.
fn tell(
    saves: Res<'_, Saves>,
    frame: Res<'_, Frame>,
    game: Option<Res<'_, RunningGame>>,
    names: Res<'_, Names>,
    sky: Option<Res<'_, Sky>>,
    mut session: ResMut<'_, Session>,
    mut playing: ResMut<'_, Playing>,
) {
    if let (Some(game), Some(since)) = (&game, &mut session.since_save)
        && !is_paused(game)
    {
        *since += Duration::from_secs(1) * frame.ticks / game.ticks_per_second().get();
    }
    let has_save = *session.has_save.get_or_insert_with(|| saves.has(&newest()));
    let load = if has_save { May::Yes } else { May::NotNow };
    let save = if session.is_saving {
        May::NotNow
    } else {
        May::Yes
    };
    let mut now = playing.clone();
    now.at_the_start.go_on = load;
    now.at_the_start.load = load;
    now.at_the_start.new_game = May::Yes;
    now.in_the_pause.load = load;
    now.in_the_pause.save = save;
    now.saved = match session.since_save {
        None => Saved::Never,
        // The menus say it in minutes, so a second is exact enough, and they change no more often.
        Some(since) if since.as_secs() == 0 => Saved::All,
        Some(since) => Saved::Until(Duration::from_secs(since.as_secs())),
    };
    // There is one save, or none.
    now.saves = Some(u32::from(has_save));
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
