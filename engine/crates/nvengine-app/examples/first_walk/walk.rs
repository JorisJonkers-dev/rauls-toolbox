// SPDX-License-Identifier: GPL-3.0-only

//! The way through the made-up village from the first screen to the end of its quest, for the tests and for the pictures.
//! Each part begins where the one before it ends.

use bevy::input::keyboard::KeyCode;
use bevy::math::Vec3;
use nvengine_app::InFront;
use nvengine_loop::RunningGame;
use nvengine_testkit::places::village::{CLAPPER, Item, Villager, talk};
use nvengine_ui::screens::{conversation, load, pause, start};
use nvsim_testkit::id;

use crate::hands::Hands;

/// How high the chest of somebody is.
const CHEST: f32 = 1.35;

/// Begins with this entry of the first screen, and is in the world. In a page that comes up he takes the first thing: the name
/// that a new character has, or the newest save of the first character.
#[track_caller]
pub fn begins(hands: &mut Hands, entry: &str) {
    let first = start::id().to_string();
    hands.waits_until("the first screen is there", |app| Hands::is_in(app, &first));
    hands.chooses(entry);
    goes_through_the_pages(hands);
    hands.waits_until("the game runs", |app| {
        app.world().contains_resource::<RunningGame>()
    });
    // The loading screen stays until the place is there.
    hands.waits_for_files();
    hands.waits_until("the menus are gone", |app| Hands::is_in(app, ""));
    // The player comes in with the first tick, and the camera is at the eyes in the picture after it.
    hands.waits(5);
}

/// Takes the first of everything on the pages that come before a game: the character and its newest save, or the name that is
/// there for a new one.
pub fn goes_through_the_pages(hands: &mut Hands) {
    let pages = [
        (load::id(), "character"),
        (load::id_of_saves(), "save"),
        (load::id_of_save(), "load"),
        (load::id_of_new(), "begin"),
    ];
    for (page, entry) in pages {
        if Hands::is_in(&hands.app, &page.to_string()) {
            // The answers of a question count a moment after it is seen.
            hands.waits(30);
            hands.chooses(entry);
        }
    }
}

/// Looks at this one from where the player stands, and speaks to them.
#[track_caller]
pub fn speaks_to(hands: &mut Hands, villager: Villager) {
    hands.looks_at(villager.feet + Vec3::Y * CHEST);
    let who = villager.id();
    hands.waits_until(villager.name, |app| {
        let front = &app.world().resource::<InFront>().0;
        front.as_ref().is_some_and(|front| front.thing == who)
    });
    hands.presses(KeyCode::KeyE);
    let talk = conversation::id().to_string();
    hands.waits_until("somebody talks", |app| Hands::is_in(app, &talk));
}

/// Listens to the end of what is said.
#[track_caller]
pub fn listens(hands: &mut Hands) {
    let talk = conversation::id().to_string();
    for _ in 0..40 {
        let is_over = !Hands::is_in(&hands.app, &talk) || has_answers(hands);
        if is_over {
            // An answer counts only a moment after it is seen.
            return hands.waits(30);
        }
        hands.presses(KeyCode::Enter);
        hands.waits(10);
    }
    panic!("they talk and talk");
}

fn has_answers(hands: &Hands) -> bool {
    let menus = &hands.app.world().resource::<nvengine_ui_bevy::Menus>().0;
    let focus = menus.focus().map(ToString::to_string);
    focus.is_some_and(|focus| focus.starts_with("answer"))
}

/// Says this, and listens to the answer.
#[track_caller]
pub fn says(hands: &mut Hands, topic: u32) {
    hands.chooses(&format!("answer {}", id(0, topic)));
    hands.waits(5);
    listens(hands);
}

/// Says goodbye, and the conversation is over.
#[track_caller]
pub fn leaves(hands: &mut Hands) {
    says(hands, talk::FAREWELL);
    hands.waits_until("the conversation is over", |app| Hands::is_in(app, ""));
}

/// Looks at a thing and takes it.
#[track_caller]
pub fn takes(hands: &mut Hands, item: Item) {
    looks_at_item(hands, item);
    hands.presses(KeyCode::KeyE);
    let thing = item.id();
    hands.waits_until("it is taken", |app| {
        let front = &app.world().resource::<InFront>().0;
        front.as_ref().is_none_or(|front| front.thing != thing)
    });
}

/// Looks at a thing until its name is on the screen.
#[track_caller]
pub fn looks_at_item(hands: &mut Hands, item: Item) {
    hands.looks_at(item.middle);
    let thing = item.id();
    hands.waits_until(item.name, |app| {
        let front = &app.world().resource::<InFront>().0;
        front.as_ref().is_some_and(|front| front.thing == thing)
    });
}

/// From the way in of the open house to the table on which the clapper lies.
#[track_caller]
pub fn goes_into_the_house(hands: &mut Hands) {
    hands.walks_to(Vec3::new(9.9, 0.0, -2.8));
    hands.walks_to(Vec3::new(9.9, 0.0, -6.6));
    hands.walks_to(CLAPPER.middle.with_y(0.0) + Vec3::new(-1.0, 0.0, -1.2));
}

/// From the table of the open house to the way in.
#[track_caller]
pub fn leaves_the_house(hands: &mut Hands) {
    hands.walks_to(Vec3::new(9.9, 0.0, -6.6));
    hands.walks_to(Vec3::new(9.9, 0.0, -2.8));
}

/// Opens the pause and chooses this.
#[track_caller]
pub fn pauses_and(hands: &mut Hands, entry: &str) {
    hands.presses(KeyCode::Escape);
    let menu = pause::id().to_string();
    hands.waits_until("the pause is there", |app| Hands::is_in(app, &menu));
    hands.chooses(entry);
}
