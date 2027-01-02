// SPDX-License-Identifier: GPL-3.0-only

//! The two looks in the program that plays: the original one is the picture of before they were there, to the last
//! bit, and the key that compares the looks changes the picture and no setting.

use bevy::ecs::entity::Entity;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput, NativeKey};
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::TempDir;
use nvengine_app::{LetFallPlugin, play, play_without_the_looks};
use nvengine_looks::{LOOK, Look, Looks, LooksPlugin};
use nvengine_render::CameraState;
use nvengine_render_wgpu::{Picture, Target};
use nvengine_settings::Settings;
use nvengine_testkit::places::{Size, Village};
use nvengine_ui_bevy::LoadingScreen;
use nvengine_wgpu_screen::ScreenPlugin;

use crate::SIZE;
use crate::hands::{FRAME, Hands, shows_the_menus};
use crate::saltwell::{Saltwell, saltwell};
use crate::walk;

/// A small village, so that a driver that draws on the processor does not need long for a picture.
const SMALL: Size = Size {
    cells_around: 1,
    pixels: 64,
};

/// So many pixels of two pictures may differ where a driver draws two surfaces that are equally far away now one way
/// and now the other, although nothing was added to the picture. In the village that is the row where the wall of a
/// house meets the ground; an effect that is on changes thousands of the 129,600.
const BY_THE_DRIVER: usize = 64;

/// The village as the player starts it: through the first screen, with a new game and everything loaded. With or
/// without the two looks, which the engine adds wherever a picture is drawn.
fn started(village: &Saltwell, looks: bool) -> Hands {
    let target = Target::Memory {
        width: SIZE[0],
        height: SIZE[1],
    };
    let made = if looks { play } else { play_without_the_looks };
    let mut app = made(village.play.clone(), Some(target));
    app.add_plugins(LetFallPlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    app.finish();
    app.cleanup();
    let mut hands = Hands { app };
    hands.waits(2);
    hands.waits_for_the_saves();
    shows_the_menus(&mut hands.app);
    walk::begins(&mut hands, "new-game");
    hands
}

/// How far two pictures are apart on average, over every number of every pixel.
fn how_far(one: &Picture, other: &Picture) -> f32 {
    let mut sum = 0.0;
    let mut count = 0.0;
    for ((_, one), (_, two)) in one.pixels().zip(other.pixels()) {
        for (one, two) in one.into_iter().zip(two) {
            sum += (f32::from(one) - f32::from(two)).abs();
            count += 1.0;
        }
    }
    sum / count
}

/// How many pixels of two pictures are not the same.
fn differ(one: &Picture, other: &Picture) -> usize {
    one.pixels()
        .zip(other.pixels())
        .filter(|(one, other)| one != other)
        .count()
}

/// The original look, with every effect off, is the same picture to the last bit as before the looks were in the
/// program: whoever starts the engine and begins a game sees what they saw before.
pub fn the_original_look_is_the_picture_without_the_looks() {
    let one = TempDir::new("looks-with");
    let without = TempDir::new("looks-without");
    let mut with = started(&saltwell(SMALL, Village::MORNING, one.path()), true);
    let mut without = started(&saltwell(SMALL, Village::MORNING, without.path()), false);
    // Where a picture is drawn the program has the looks; the other one is as it was before they were there.
    assert!(with.app.is_plugin_added::<LooksPlugin>());
    assert!(with.app.is_plugin_added::<ScreenPlugin>());
    assert!(!without.app.is_plugin_added::<LooksPlugin>());
    assert!(!without.app.is_plugin_added::<ScreenPlugin>());
    let look = with.app.world().resource::<Settings>();
    assert_eq!(look.get(LOOK), Look::Original.name());
    let one = Picture::of(&mut with.app);
    let two = Picture::of(&mut without.app);
    let differ = differ(&one, &two);
    // To the last bit, but for what a driver draws by itself where two surfaces are equally far away, such as where
    // a wall of the village meets the ground: it takes now one and now the other, also without the looks.
    assert!(
        differ <= BY_THE_DRIVER,
        "{differ} of {} pixels differ",
        one.pixels().count()
    );
}

/// Holds a key and lets it go.
fn holds(hands: &mut Hands, key: KeyCode) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        hands.app.world_mut().write_message(KeyboardInput {
            key_code: key,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        hands.waits(1);
    }
}

/// The key that compares the looks changes the picture of the running game and no setting. The next key
/// shows the look of the settings again.
pub fn the_key_shows_the_other_look_and_changes_no_setting() {
    let home = TempDir::new("looks-key");
    let mut hands = started(&saltwell(SMALL, Village::MORNING, home.path()), true);
    let mine = Picture::of(&mut hands.app);
    let where_i_am = *hands.app.world().resource::<CameraState>();

    holds(&mut hands, KeyCode::F8);
    assert_eq!(
        hands.app.world().resource::<Looks>().shown().0,
        Look::Beautiful
    );
    let other = Picture::of(&mut hands.app);
    let changed = differ(&other, &mine);
    assert!(
        changed > 0,
        "the other look changes no pixel of the village"
    );
    // It is a comparison only: no setting is written. Whoever stands there moves a little, as ever.
    hands.waits_for_files();
    assert!(!hands.app.world().resource::<LoadingScreen>().is_there());
    let settings = hands.app.world().resource::<Settings>();
    assert_eq!(settings.get(LOOK), Look::Original.name());
    let now = hands.app.world().resource::<CameraState>();
    assert!(
        now.place.distance(where_i_am.place) < 0.01,
        "the camera moved from {} to {}",
        where_i_am.place,
        now.place
    );
    assert_eq!(now.rotation, where_i_am.rotation);

    holds(&mut hands, KeyCode::F8);
    assert_eq!(
        hands.app.world().resource::<Looks>().shown().0,
        Look::Original
    );
    // The world goes on while the key shows the other look, so the next picture is not the first one again,
    // but it is drawn in the look of the settings again. How far it is from the first picture is what
    // the world alone moves it, as without any key, and no more than twice that.
    let back = Picture::of(&mut hands.app);
    assert!(
        differ(&back, &other) > 0,
        "the key changed no pixel after it was pressed again"
    );
    let returned = how_far(&back, &mine);
    let settings = hands.app.world().resource::<Settings>();
    assert_eq!(settings.get(LOOK), Look::Original.name());
    assert!(!hands.app.world().resource::<LoadingScreen>().is_there());

    // The world alone moves the picture while the keys are pressed: it goes on in every frame, also without
    // a key, and after some frames it comes to rest. A second game, begun just the same but without any
    // key, says how far the world moves it over the same number of frames at the same age of the world:
    // what the keys leave over and above that is what they changed.
    let without = TempDir::new("looks-key-without-any");
    let mut still = started(&saltwell(SMALL, Village::MORNING, without.path()), true);
    let first = Picture::of(&mut still.app);
    still.waits(2);
    let _ = Picture::of(&mut still.app);
    still.waits_for_files();
    still.waits(2);
    let last = Picture::of(&mut still.app);
    let moved = how_far(&first, &last);
    assert!(
        returned <= moved * 2.0,
        "the picture after the second key is {returned} numbers from the first one, but the world moves it only {moved}"
    );
}
