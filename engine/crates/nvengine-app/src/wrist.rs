// SPDX-License-Identifier: GPL-3.0-only

//! What the wrist computer shows of the game that runs, what the player does with his things there, and its light.
//!
//! It is drawn by `nvengine-ui-bevy`, and it opens and closes there too. Here it gets what the simulation knows, only for as long
//! as it is open: nothing here looks at anything while it is closed.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, Plugin, Update};
use bevy::ecs::message::MessageReader;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvengine_input::send;
use nvengine_loop::{Described, GameWorld, RunningGame, Stage};
use nvengine_places::light::carried;
use nvengine_render::place::{LampState, SourceId};
use nvengine_render::{CameraState, Place};
use nvengine_ui::Texts;
use nvengine_ui::screens::wrist::{Figure, Known, List, Map, Objective, Quest, Thing};
use nvengine_ui_bevy::{Does, MenuSystems, Menus, Playing, WithQuest, WithThing, Wrist};
use nvengine_world::CameraSystems;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_actors::{ActorValue, CharacterId, FIRST, People};
use nvsim_core::{Stores, Tick};
use nvsim_items::commands::{drop, look};
use nvsim_items::stores::held::HELD;
use nvsim_items::{Contents, ItemCommand};
use nvsim_quests::commands::follow;
use nvsim_quests::forms::quest::Quest as QuestForm;
use nvsim_quests::stores::followed::FOLLOWED;
use nvsim_quests::stores::progress::QUESTS;
use nvsim_quests::{Mark, QuestCommand, Text};
use nvsim_world::Space;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, space_of};

use crate::Names;
use crate::names::{Said, learn};
use crate::session::Session;

/// The money: the first plugin of both games has a record with this number that its editor calls `Caps001`, `[observed]` in the
/// plugins. That no list shows it, because its number stands at the upper end, is a `[hypothesis]` (C23 of
/// `specs/menus/wrist-computer.md`).
const CAPS: u32 = 0x0F;

/// What the editor calls the attributes and the skills, in the order of their numbers: `[observed]` in the plugins. The second name
/// is the one that the record of the same skill has with Tale of Two Wastelands.
const ATTRIBUTES: [[&str; 2]; 7] = [
    ["AVStrength", ""],
    ["AVPerception", ""],
    ["AVEndurance", ""],
    ["AVCharisma", ""],
    ["AVIntelligence", ""],
    ["AVAgility", ""],
    ["AVLuck", ""],
];
/// See [`ATTRIBUTES`].
const SKILLS: [[&str; 2]; 14] = [
    ["AVBarter", ""],
    ["AVBigGuns", ""],
    ["AVEnergyWeapons", ""],
    ["AVExplosives", ""],
    ["AVLockpick", ""],
    ["AVMedicine", ""],
    ["AVMeleeWeapons", ""],
    ["AVRepair", ""],
    ["AVScience", ""],
    ["AVSmallGuns", ""],
    ["AVSneak", ""],
    ["AVSpeech", ""],
    ["AVThrowing", "AVSurvival"],
    ["AVUnarmed", ""],
];

/// What the editor calls the lamp whose numbers the light of the device has: `[observed]` in the main files of both
/// games. That the game uses it for this is a `[hypothesis]` by its name (claim C45 of
/// `specs/menus/wrist-computer.md`).
const LIGHT: &str = "PipboyLight640";

/// Fills the wrist computer and hangs up its light.
#[derive(Debug, Clone, Copy, Default)]
pub struct WristPlugin;

impl Plugin for WristPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                // The menus of the engine show what this has found, and this has the names from `learn`.
                fill.after(MenuSystems::Hear)
                    .after(learn)
                    .before(MenuSystems::Engine),
                does.after(MenuSystems::Follow).before(MenuSystems::Settle),
                shine
                    .after(Stage::Mirror)
                    .after(CameraSystems)
                    .before(Stage::Present),
            ),
        );
    }
}

/// Finds out what there is to show, while it is open.
fn fill(
    mut wrist: ResMut<'_, Wrist>,
    game: Option<ResMut<'_, RunningGame>>,
    (names, said): (Res<'_, Names>, Res<'_, Said>),
    session: Option<Res<'_, Session>>,
    playing: Res<'_, Playing>,
    mut last_map: Local<'_, Option<(Option<CharacterId>, Map)>>,
    mut last: Local<'_, Option<Tick>>,
) {
    if !wrist.is_open() {
        *last = None;
        return;
    }
    let Some(mut game) = game else { return };
    let stores = game.world().stores();
    let Some(body) = body_of(stores.get(PLAYERS), FIRST) else {
        return;
    };
    let held = stores.get(HELD).get(body);
    if held.is_none() {
        // Nobody has looked into his pockets yet, so nobody knows what is in them. This can go on for some frames, and the
        // second look is as the first.
        let next = game.next_tick();
        let look = look::Command { holder: body };
        send(&mut game, next, ItemCommand::from(look).into());
        return;
    }
    // Nothing is other than in the frame before unless the simulation went on, and there are many frames to one of its steps.
    if last.replace(game.next_tick()) == Some(game.next_tick()) {
        return;
    }
    let of = Of {
        world: game.world(),
        body,
        names: &names,
        said: &said,
    };
    let mut known = of.known(
        &playing,
        session.as_deref().and_then(Session::number),
        &mut last_map,
    );
    // No plugin knows how the player called himself.
    let name = session.as_ref().and_then(|session| session.name());
    known.name = name.map(str::to_owned).or(known.name);
    if wrist.known != known {
        wrist.known = known;
    }
}

/// Does what the player wants with a thing, as far as the simulation can.
fn does(
    mut wants: MessageReader<'_, '_, WithThing>,
    mut follows: MessageReader<'_, '_, WithQuest>,
    mut wrist: ResMut<'_, Wrist>,
    menus: Res<'_, Menus>,
    mut game: Option<ResMut<'_, RunningGame>>,
) {
    for WithThing { key, does } in wants.read() {
        let texts: &Texts = menus.0.texts();
        let Some(game) = &mut game else { continue };
        let stores = game.world().stores();
        let body = body_of(stores.get(PLAYERS), FIRST);
        let held = body.and_then(|body| stores.get(HELD).get(body));
        let thing = held.and_then(|held| keyed(stacks_of(held)).find(|(theirs, ..)| theirs == key));
        let (Some((_, thing, _)), Some(body)) = (thing, body) else {
            continue;
        };
        match does {
            Does::Use => wrist.said = Some(texts.wrist.cannot_use.to_owned()),
            Does::Drop => {
                let Some(at) = stores.get(POSITIONS).get(body).map(|place| place.xyz()) else {
                    continue;
                };
                let next = game.next_tick();
                let drop = drop::Command {
                    holder: body,
                    thing,
                    count: 1,
                    at,
                };
                send(game, next, ItemCommand::from(drop).into());
            }
        }
    }
    for WithQuest { key } in follows.read() {
        let Some(game) = &mut game else { continue };
        let stores = game.world().stores();
        let Some(body) = body_of(stores.get(PLAYERS), FIRST) else {
            continue;
        };
        // The quest with this key, when it is on the list now.
        let quest = stores
            .get(QUESTS)
            .iter()
            .find(|(id, progress)| {
                progress.marks.has(Mark::Listed) && id.to_string() == key.as_str()
            })
            .map(|(id, _)| id);
        let Some(quest) = quest else { continue };
        let next = game.next_tick();
        let command = follow::Command {
            character: body,
            quest: Some(quest),
        };
        send(game, next, QuestCommand::from(command).into());
    }
}

/// Hangs the light of the device up where the player looks from, while it is on. Only he sees it: what the simulation does not
/// know, nobody else is told.
fn shine(
    wrist: Res<'_, Wrist>,
    said: Res<'_, Said>,
    camera: Res<'_, CameraState>,
    game: Option<Res<'_, RunningGame>>,
    mut place: ResMut<'_, Place>,
    mut hangs: Local<'_, bool>,
) {
    if !wrist.is_lit() && !*hangs {
        return;
    }
    let source = SourceId {
        form: FormId::MAX,
        number: u16::MAX,
    };
    *hangs = wrist.is_lit();
    if !*hangs {
        place.lamps.remove(&source);
        return;
    }
    let forms = game.as_ref().map(|game| game.world().stores().forms());
    let lamp = said.called(LIGHT).zip(forms);
    let lamp = lamp.and_then(|((id, _), forms)| carried(forms, id, camera.place));
    // A world without this lamp has one of our own: white, and ten metres far.
    let ours = LampState {
        place: camera.place,
        colour: Vec3::ONE,
        radius: 10.0,
        exponent: 1.0,
        shadow: false,
        spot: None,
        walls: None,
    };
    let lamp = lamp.unwrap_or(ours);
    // Whoever stands still changes nothing.
    if place.lamps.get(&source) != Some(&lamp) {
        place.lamps.insert(source, lamp);
    }
}

/// What somebody holds, each with a name of its own that stays while others come and go: the object, and which of them it is.
fn keyed(
    stacks: impl Iterator<Item = (nvsim_items::Thing, u32)>,
) -> impl Iterator<Item = (String, nvsim_items::Thing, u32)> {
    stacks.map(move |(thing, many)| (key_of(&thing), thing, many))
}

/// The stacks of what somebody holds, each with how many there are of it.
fn stacks_of(held: &Contents) -> impl Iterator<Item = (nvsim_items::Thing, u32)> {
    held.stacks().map(|(thing, many)| (*thing, many))
}

/// The key of a stack: its base form, and what sets it apart from the others of the same kind. It is the same however many
/// stacks of the kind there are and in whatever order they stand, so what the player asks for while the world goes on is
/// still this stack when his wish is granted.
fn key_of(thing: &nvsim_items::Thing) -> String {
    format!("{} {:?}", thing.base, thing.details)
}

fn caps() -> Option<FormId> {
    FormId::from_parts(0, CAPS).ok()
}

/// The map of the last moment the world of whoever plays had one: in a room there is none, and the wrist keeps the last one.
/// It is kept under whoever plays — which is none in a game begun without the session flow — so it is nothing as soon as
/// another session runs, and no save is shown as the map of another.
fn keeps(
    last_map: &mut Option<(Option<CharacterId>, Map)>,
    whose: Option<CharacterId>,
    map: Option<Map>,
) -> Option<Map> {
    if let Some(map) = map {
        *last_map = Some((whose, map));
    }
    if !matches!(last_map.as_ref(), Some((of, _)) if *of == whose) {
        *last_map = None;
    }
    last_map.as_ref().map(|(_, map)| map.clone())
}

/// Whoever is asked about.
#[derive(Clone, Copy)]
struct Of<'a> {
    world: &'a GameWorld,
    body: FormId,
    names: &'a Names,
    said: &'a Said,
}

impl<'a> Of<'a> {
    fn stores(self) -> &'a Stores {
        self.world.stores()
    }

    fn says(self, object: FormId) -> Option<&'a Described> {
        self.said.records.as_ref()?.get(&object)
    }

    /// At what a value stands, as a rule has it.
    fn stands(self, value: ActorValue) -> Option<i64> {
        let number = People::of(self.stores()).for_rules(self.body, value).ok()?;
        Some(whole(number))
    }

    fn known(
        self,
        playing: &Playing,
        whose: Option<CharacterId>,
        last_map: &mut Option<(Option<CharacterId>, Map)>,
    ) -> Known {
        let here = &playing.here;
        let held = self.stores().get(HELD).get(self.body);
        let things: Vec<_> = held
            .into_iter()
            .flat_map(|held| self.things(held))
            .collect();
        let all: f32 = things
            .iter()
            .map(|thing| thing.weight.unwrap_or_default() * many(thing.many))
            .sum();
        let most = self.stands(ActorValue::CARRY_WEIGHT);
        let limbs = [
            ActorValue::PERCEPTION_CONDITION,
            ActorValue::ENDURANCE_CONDITION,
            ActorValue::LEFT_ATTACK_CONDITION,
            ActorValue::RIGHT_ATTACK_CONDITION,
            ActorValue::LEFT_MOBILITY_CONDITION,
            ActorValue::RIGHT_MOBILITY_CONDITION,
        ];
        let limbs: Option<Vec<_>> = limbs.into_iter().map(|limb| self.part_of(limb)).collect();
        let map = self.map();
        Known {
            name: Some(self.names.of_reference(self.world, self.body))
                .filter(|name| !name.is_empty())
                .map(str::to_owned),
            place: here.place.clone(),
            when: here.when,
            health: here.health,
            action_points: here.action_points,
            // A weight is shown as a whole number there, and what is over it counts.
            weight: most.map(|most| [whole(all.ceil()), most]),
            caps: held.zip(caps()).map(|(held, caps)| held.count_of(&caps)),
            resistance: self.stands(ActorValue::DAMAGE_RESISTANCE),
            threshold: self.stands(ActorValue::DAMAGE_THRESHOLD),
            limbs: limbs.and_then(|limbs| limbs.try_into().ok()),
            radiation: self.stands(ActorValue::RAD_LEVEL),
            radiation_resistance: self.stands(ActorValue::RAD_RESISTANCE),
            attributes: self.figures(ActorValue::STRENGTH, &ATTRIBUTES),
            skills: self.figures(ActorValue::BARTER, &SKILLS),
            things,
            quests: self.quests(),
            map: keeps(last_map, whose, map),
        }
    }

    /// How much is left of a part of the body, in percent.
    fn part_of(self, value: ActorValue) -> Option<u8> {
        let people = People::of(self.stores());
        let [now, all] = [people.now(self.body, value), people.whole(self.body, value)];
        let share = now.ok()? / all.ok().filter(|all| *all > 0.0)?;
        in_percent(share)
    }

    /// The attributes or the skills, with what the plugins say about them. The first of them is this one.
    fn figures(self, first: ActorValue, called: &[[&str; 2]]) -> Vec<Figure> {
        let names = People::of(self.stores()).names();
        let has_guns = names.name(ActorValue::GUNS) == ActorValue::GUNS.to_string();
        let all = called
            .iter()
            .zip(first.code()..)
            .filter_map(|(called, code)| {
                let value = names.value(code).ok()?;
                if value == ActorValue::BIG_GUNS && has_guns {
                    // No skill of New Vegas: `[documented]`, claim C2 of `specs/actors/actor-values.md`.
                    return None;
                }
                let says = called.iter().find_map(|called| self.said.called(called));
                let says = says.map(|(_, says)| says);
                let name = says.map_or("", |says| &says.name);
                Some(Figure {
                    key: code.to_string(),
                    name: Some(name)
                        .filter(|name| !name.is_empty())
                        .unwrap_or(names.name(value))
                        .to_owned(),
                    value: self.stands(value)?,
                    about: says
                        .and_then(|says| says.about.as_deref())
                        .unwrap_or_default()
                        .to_owned(),
                    picture: says
                        .and_then(|says| says.picture.as_deref())
                        .map(str::to_owned),
                })
            });
        all.collect()
    }

    /// The things as the lists have them.
    fn things(self, held: &Contents) -> impl Iterator<Item = Thing> + use<'a> {
        let all: Vec<_> = keyed(stacks_of(held)).collect();
        all.into_iter().filter_map(move |(key, thing, many)| {
            let says = self.says(thing.base);
            if Some(thing.base) == caps() || says.is_some_and(|says| says.is_hidden) {
                return None;
            }
            let kind = self.stores().forms().record_kind(thing.base)?.signature();
            let name = self.names.of(thing.base);
            let has_state = matches!(&kind, b"WEAP" | b"ARMO");
            let condition = thing
                .details
                .condition
                .map_or(1.0, nvsim_items::Condition::get);
            // One without a name cannot be asked for, and the games show none either: a `[hypothesis]`.
            (!name.is_empty()).then(|| Thing {
                key,
                list: list_of(kind),
                name: name.to_owned(),
                many,
                weight: says.and_then(|says| says.weight),
                value: says.and_then(|says| says.value),
                condition: in_percent(condition).filter(|_| has_state),
                picture: says
                    .and_then(|says| says.picture.as_deref())
                    .map(str::to_owned),
            })
        })
    }

    /// The quests on the list of the player, each with the objectives that are shown. Only a quest that is on the list
    /// is shown: claim C24 of `specs/quests/stages-and-objectives.md` `[hypothesis]`, with the request
    /// `quest-objective-states`. Of the objectives only the shown ones are listed, on the marks of claim C22 of the
    /// same spec: `[hypothesis]`, with the same request. A quest without a name and an objective without a text are
    /// left out, as a thing without a name is: a `[hypothesis]`.
    fn quests(self) -> Vec<Quest> {
        let stores = self.stores();
        let forms = stores.forms();
        let followed = stores.get(FOLLOWED).get(self.body).copied();
        let said = |text: Option<&Text>| {
            text.map(|text| text.as_str().trim().to_owned())
                .filter(|text| !text.is_empty())
        };
        let all = stores.get(QUESTS).iter().filter_map(|(id, progress)| {
            if !progress.marks.has(Mark::Listed) {
                return None;
            }
            let form = forms.get::<QuestForm>(id)?;
            let name = said(form.name.as_ref())?;
            let objectives = progress
                .objectives
                .iter()
                .filter_map(|(number, objective)| {
                    if !objective.is_shown {
                        return None;
                    }
                    let goal = form.objectives.get(number)?;
                    let text = said(goal.text.as_ref())?;
                    Some(Objective {
                        text,
                        is_done: objective.is_completed,
                    })
                });
            Some(Quest {
                key: id.to_string(),
                name,
                // Bright in the list: it runs and is not over, so one that is done or has failed is dark (claim C28 of
                // `specs/menus/wrist-computer.md`). One that is stopped and neither is dark too: `[hypothesis]`.
                is_bright: progress.is_running() && !progress.is_over(),
                is_followed: followed == Some(id),
                objectives: objectives.collect(),
            })
        });
        all.collect()
    }

    /// Where the player is on the map of his worldspace, or on that of the one that has the map for it. In a room there is none.
    fn map(self) -> Option<Map> {
        let forms = self.stores().forms();
        let space = space_of(forms, self.stores().get(SPACES), self.body)?;
        let Space::World(mut world) = space else {
            return None;
        };
        // So many, and no more, stand inside each other.
        let says = (0..4).find_map(|_| {
            let says = self.says(world)?;
            match says.map_of {
                Some(outer) => {
                    world = outer;
                    None
                }
                None => Some(says),
            }
        })?;
        let [x, y, _] = self.stores().get(POSITIONS).get(self.body)?.xyz();
        Some(Map {
            picture: says.picture.as_deref()?.to_owned(),
            at: says.map?.share([x, y]),
        })
    }
}

/// The list for a record of this type: `[documented]` as far as claim C18 of `specs/menus/wrist-computer.md` has the five lists. That
/// books are among other things, and which list has a mod for a weapon, is a `[hypothesis]`.
const fn list_of(kind: [u8; 4]) -> List {
    match &kind {
        b"WEAP" => List::Weapons,
        b"ARMO" => List::Apparel,
        b"ALCH" => List::Aid,
        b"AMMO" => List::Ammo,
        _ => List::Misc,
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "what a player has is small, and the menus show whole numbers"
)]
fn whole(number: f32) -> i64 {
    number.round() as i64
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a weight is shown as a whole number"
)]
const fn many(many: u32) -> f32 {
    many as f32
}

/// A part of 1 in percent. Whatever is not quite nothing is not shown as nothing.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is from 0 to 100"
)]
fn in_percent(share: f32) -> Option<u8> {
    let least = if share > 0.0 { 1.0 } else { 0.0 };
    share
        .is_finite()
        .then(|| (share * 100.0).round().clamp(least, 100.0) as u8)
}

#[cfg(test)]
mod tests {
    use nvsim_items::{Condition, Details};
    use nvsim_testkit::id;

    use super::*;

    #[test]
    fn the_map_of_one_session_is_not_shown_in_another() {
        let map = Map {
            picture: "made up\\sky.dds".to_owned(),
            at: [0.5, 0.5],
        };
        let mut last_map = Some((Some(CharacterId(1)), map.clone()));
        // In a room there is no map, so the one from before stays while the same game runs.
        assert_eq!(
            keeps(&mut last_map, Some(CharacterId(1)), None),
            Some(map.clone())
        );
        // Another save begins, or none runs: nothing of it is shown as the map of this one.
        assert_eq!(keeps(&mut last_map, Some(CharacterId(2)), None), None);
        last_map = Some((Some(CharacterId(1)), map));
        assert_eq!(keeps(&mut last_map, None, None), None);
    }

    #[test]
    fn a_game_without_a_session_still_shows_its_map() {
        let map = Map {
            picture: "made up\\sky.dds".to_owned(),
            at: [0.5, 0.5],
        };
        let mut last_map = None;
        // A game begun without the session flow has no number of whoever plays, and its map is still shown.
        assert_eq!(
            keeps(&mut last_map, None, Some(map.clone())),
            Some(map.clone())
        );
        // In a room it stays, and a session that begins shows nothing of it.
        assert_eq!(keeps(&mut last_map, None, None), Some(map.clone()));
        assert_eq!(keeps(&mut last_map, Some(CharacterId(1)), None), None);
    }

    #[test]
    fn a_stack_keeps_its_key_while_another_of_its_kind_comes_before_it() {
        let base = id(0, 7);
        let worn = |part: f32| nvsim_items::Thing {
            base,
            details: Details {
                condition: Condition::new(part),
                owner: None,
            },
        };
        // The player holds two stacks of one kind, and while the wrist is open the world gives him a third that the
        // list has before one of them.
        let before = vec![(nvsim_items::Thing::plain(base), 1), (worn(0.5), 1)];
        let after = vec![
            (nvsim_items::Thing::plain(base), 1),
            (worn(0.9), 1),
            (worn(0.5), 1),
        ];
        let before: Vec<_> = keyed(before.into_iter()).collect();
        let after: Vec<_> = keyed(after.into_iter()).collect();
        // Every key that the menu holds still names the same stack.
        for (key, thing, _) in before {
            let found = after
                .iter()
                .find(|(theirs, other, _)| theirs == &key && other == &thing)
                .map(|(_, other, many)| (other, *many));
            assert_eq!(found, Some((&thing, 1)), "under {key}");
        }
        // The three stacks are apart, so no key names two of them.
        let keys: std::collections::BTreeSet<_> = after.iter().map(|(key, ..)| key).collect();
        assert_eq!(keys.len(), 3);
    }
}
