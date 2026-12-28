// SPDX-License-Identifier: GPL-3.0-only

//! The conversation on the screen, for as long as the simulation has one.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::BTreeMap;

use bevy::app::{App, Plugin, Update};
use bevy::ecs::message::MessageReader;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::time::{Real, Time};
use nvdata_resolve::FormId;
use nvengine_input::send;
use nvengine_loop::RunningGame;
use nvengine_render::SceneSystems;
use nvengine_ui::UiModel;
use nvengine_ui::screens::conversation::{self, Seen, Talk, What, Wish};
use nvengine_ui_bevy::{Answered, MenuSystems, Menus, Playing, open_pause};
use nvsim_actors::FIRST;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_core::Projection;
use nvsim_dialogue::commands::{choose, enough, over, stop};
use nvsim_dialogue::rows::talk::TalkRow;
use nvsim_dialogue::stores::talks::TALKS;
use nvsim_dialogue::{DialogueCommand, Votes};

use crate::menu::{self, has, show};
use crate::{Names, session};

/// Shows the conversation of the simulation, and tells it what the player wants there.
#[derive(Debug, Clone, Copy, Default)]
pub struct TalkPlugin;

impl Plugin for TalkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OnScreen>().add_systems(
            Update,
            (follow, draw)
                .chain()
                .after(session::tell)
                .before(SceneSystems)
                .in_set(MenuSystems::Follow),
        );
    }
}

/// The conversation as it is on the screen.
#[derive(Resource, Debug, Default)]
// state: presentation
struct OnScreen {
    seen: Seen,
    votes: Votes,
    menu: Option<UiModel>,
}

/// Takes the conversation from the screen, because the game ended.
pub fn close(menus: &mut Menus) {
    menu::close(menus, conversation::id());
}

/// Hands on what the player wants.
fn follow(
    mut answers: MessageReader<'_, '_, Answered>,
    mut menus: ResMut<'_, Menus>,
    playing: Res<'_, Playing>,
    mut game: Option<ResMut<'_, RunningGame>>,
) {
    let wishes: Vec<_> = answers
        .read()
        .filter_map(|answer| Wish::of(&answer.0))
        .collect();
    let Some(game) = &mut game else {
        return;
    };
    for Wish {
        speaker,
        turn,
        what,
    } in wishes
    {
        let player = None;
        let command: DialogueCommand = match what {
            What::Choose(topic) => choose::Command {
                speaker,
                player,
                turn,
                topic,
            }
            .into(),
            What::Skip => over::Command {
                speaker,
                player,
                turn,
            }
            .into(),
            What::Stop => stop::Command { speaker, player }.into(),
            What::Enough => enough::Command {
                speaker,
                player,
                turn,
            }
            .into(),
            What::Pause => {
                open_pause(&mut menus, &playing);
                continue;
            }
            // Nobody else is in the conversation of a player who is alone.
            What::Vote(_) => continue,
        };
        let next = game.next_tick();
        send(game, next, command.into());
    }
}

/// Shows the conversation as it is now, or takes it away.
fn draw(
    game: Option<Res<'_, RunningGame>>,
    names: Res<'_, Names>,
    time: Res<'_, Time<Real>>,
    mut menus: ResMut<'_, Menus>,
    mut screen: ResMut<'_, OnScreen>,
) {
    let is_open = has(&menus, &conversation::id());
    let talk = game.as_ref().and_then(|game| on_now(game));
    let (Some(game), Some((speaker, me, row))) = (game, talk) else {
        *screen = OnScreen::default();
        return menu::close(&mut menus, conversation::id());
    };
    let OnScreen {
        seen,
        votes,
        menu: shown,
    } = &mut *screen;
    let world = game.world();
    let players = world.stores().get(PLAYERS).iter();
    let players = players.filter(|(_, character)| character.player().is_some());
    let name = |body| names.of_reference(world, body).to_owned();
    let players: BTreeMap<FormId, String> = players.map(|(body, _)| (body, name(body))).collect();
    votes.follow(speaker, &row);
    let talk = Talk {
        speaker,
        name: names.of_reference(world, speaker),
        row: &row,
        votes,
        me,
        players: &players,
        forms: world.stores().forms(),
    };
    let now = time.elapsed();
    seen.follow(&talk, now);
    let new = conversation::menu(menus.0.texts(), &talk, seen, now);
    if !is_open || shown.as_ref() != Some(&new) {
        *shown = Some(new.clone());
        show(&mut menus, new);
    }
}

/// The conversation that goes on: who speaks, the character of the player at this machine, and the row.
fn on_now(game: &RunningGame) -> Option<(FormId, FormId, TalkRow)> {
    let stores = game.world().stores();
    let me = body_of(stores.get(PLAYERS), FIRST)?;
    let talks = stores.get(TALKS).iter();
    let mut rows =
        talks.map(|(speaker, talk)| (speaker, TalkRow::row(speaker, talk, stores.forms())));
    let (speaker, row) = rows.find(|(_, row)| !row.is_waiting)?;
    Some((speaker, me, row))
}
