// SPDX-License-Identifier: GPL-3.0-only

//! A game begins, is saved, is loaded and ends, as the player wants it in the menus.
//!
//! There is one save, the [`newest`], until there is a menu with a list of them.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::time::Duration;

use bevy::app::{App, Plugin, Update};
use bevy::ecs::message::MessageReader;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Res, ResMut};
use nvengine_input::{grant_here, send};
use nvengine_loop::{Frame, RunningGame, Saves};
use nvengine_ui::screens::pause::{self, Leaving, May, Saved};
use nvengine_ui::screens::start;
use nvengine_ui_bevy::{Answered, MenuSystems, Menus, Playing};
use nvsim_actors::commands::join;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_actors::{ActorCommand, CharacterId, FIRST};
use nvsim_core::Grants;
use nvsim_game::plays;
use nvsim_save::SaveName;

use crate::beside::Notes;
use crate::menu::close;
use crate::play::Enters;
use crate::rest::is_paused;
use crate::{Play, talk};

/// The character that the player of this machine plays. A save can have more of them, one for each player of a session.
const MINE: CharacterId = CharacterId(1);

/// Begins, saves, loads and ends games as the menus want it, and tells the menus what can be done now.
#[derive(Debug, Clone, Copy, Default)]
pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Session>().add_systems(
            Update,
            (follow, hear_of_the_save, tell)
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
}

/// What whoever plays alone may do: everything that a player does, to come into the world, and to let it rest.
fn alone() -> Grants {
    grant_here(Grants::new(), |grants, player| {
        let grants = plays(grants, player).with(player.clone(), nvsim_actors::RUN);
        grants.with(player.clone(), nvsim_time::RUN)
    })
}

/// A game before its first tick: a new one, or the one of the save.
fn begin(play: &Play, saves: Option<&mut Saves>) -> Result<RunningGame, String> {
    let simulation =
        (play.starts)(alone()).map_err(|why| format!("The game cannot begin: {why}"))?;
    let mut game = RunningGame::new(simulation);
    if let Some(saves) = saves {
        load(saves, &mut game)?;
    }
    enter(&mut game, &play.enters);
    Ok(game)
}

fn load(saves: &mut Saves, game: &mut RunningGame) -> Result<(), String> {
    let loaded = saves.load(game, &newest(), &[]);
    loaded.map_err(|why| format!("The save cannot be loaded: {why}"))?;
    Ok(())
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
#[expect(
    clippy::too_many_arguments,
    reason = "a game is made of what many crates have"
)]
pub(crate) fn follow(
    mut commands: Commands<'_, '_>,
    mut answers: MessageReader<'_, '_, Answered>,
    mut menus: ResMut<'_, Menus>,
    mut saves: ResMut<'_, Saves>,
    mut session: ResMut<'_, Session>,
    mut notes: ResMut<'_, Notes>,
    mut game: Option<ResMut<'_, RunningGame>>,
    play: Res<'_, Play>,
) {
    for Answered(answer) in answers.read() {
        if let Some(wish) = start::Wish::of(answer) {
            let begun = match wish {
                start::Wish::NewGame => begin(&play, None),
                start::Wish::GoOn | start::Wish::Load => begin(&play, Some(&mut saves)),
                _ => continue,
            };
            match begun {
                Ok(new) => {
                    session.since_save = (wish != start::Wish::NewGame).then_some(Duration::ZERO);
                    commands.insert_resource(new);
                    notes.forget();
                    close(&mut menus, start::id());
                }
                Err(why) => notes.tell(why),
            }
        } else if let Some(wish) = pause::Wish::of(answer)
            && let Some(game) = &mut game
        {
            match wish {
                pause::Wish::Save => match saves.save(game, newest()) {
                    Ok(()) => session.is_saving = true,
                    Err(why) => notes.tell(not_saved(&why)),
                },
                pause::Wish::Load => match load(&mut saves, game) {
                    Ok(()) => {
                        enter(game, &play.enters);
                        notes.forget();
                        session.since_save = Some(Duration::ZERO);
                        close(&mut menus, pause::id());
                    }
                    Err(why) => notes.tell(why),
                },
                pause::Wish::Leave(Leaving::ToFirstScreen) => {
                    commands.remove_resource::<RunningGame>();
                    notes.forget();
                    session.since_save = None;
                    talk::close(&mut menus);
                }
                _ => {}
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
    notes.tell("The game is saved.");
}

/// Keeps what the menus say about the game as it is.
fn tell(
    saves: Res<'_, Saves>,
    frame: Res<'_, Frame>,
    game: Option<Res<'_, RunningGame>>,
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
    if *playing != now {
        *playing = now;
    }
}
