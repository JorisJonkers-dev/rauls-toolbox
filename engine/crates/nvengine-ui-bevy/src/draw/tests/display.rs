// SPDX-License-Identifier: GPL-3.0-only

//! The display while playing, as boxes.

use bevy::app::Last;
use bevy::ecs::query::{Changed, Or};
use bevy::ui::UiTransform;
use nvengine_ui::screens::display::{Display, Line};

use super::*;
use crate::display::{Heading, OnDisplay, Turning};
use crate::settings::SOLID;

pub(super) fn plays() -> Display {
    Display {
        health: Some([120, 200]),
        action_points: Some([65, 80]),
        has_compass: true,
        has_crosshair: true,
        line: Some(Line {
            key: "E".to_owned(),
            does: "Open".to_owned(),
            name: "Cellar door".to_owned(),
            is_owned: false,
        }),
        messages: vec!["Taken: Old bell".to_owned()],
    }
}

impl Laid {
    fn shows(&mut self, display: Option<Display>) {
        self.app.insert_resource(OnDisplay(display));
        self.settle();
    }

    /// The words that are seen, from the upper left to the lower right.
    fn words(&mut self) -> Vec<String> {
        let texts = self.texts();
        texts.into_iter().map(|written| written.text).collect()
    }

    /// Looks there, and says how many boxes were laid out anew for it and how many bands moved.
    fn turns(&mut self, share: f32) -> [usize; 2] {
        self.app.insert_resource(Heading(share));
        self.app.update();
        self.app.world().resource::<Counted>().0
    }
}

/// How many boxes the last frame laid out, and how many bands it moved.
#[derive(Resource, Default)]
struct Counted([usize; 2]);

type LaidOut = Or<(Changed<Node>, Changed<ComputedNode>)>;

fn count(
    boxes: Query<'_, '_, (), LaidOut>,
    bands: Query<'_, '_, (), (With<Turning>, Changed<UiTransform>)>,
    mut counted: ResMut<'_, Counted>,
) {
    counted.0 = [boxes.iter().count(), bands.iter().count()];
}

#[test]
fn it_is_there_while_no_menu_is_open_and_shows_what_there_is() {
    let mut laid = Laid::empty([1920, 1080]);
    laid.settle();
    assert_eq!(laid.words(), Vec::<String>::new());
    laid.shows(Some(plays()));
    let seen = laid.words();
    for text in [
        "HP",
        "120",
        "AP",
        "65",
        "E) Open",
        "Cellar door",
        "Taken: Old bell",
    ] {
        assert!(seen.iter().any(|seen| seen == text), "{text}: {seen:?}");
    }
    let cut: Vec<_> = laid
        .texts()
        .into_iter()
        .filter(|text| !text.is_whole)
        .collect();
    // Only the band of the compass goes beyond its window.
    let of_the_compass = |text: &str| text.chars().all(|letter| "NESW".contains(letter));
    assert!(cut.iter().all(|text| of_the_compass(&text.text)), "{cut:?}");
    // The boxes stay for the next time, and are not seen.
    laid.shows(None);
    assert_eq!((laid.words(), laid.boxes().1), (Vec::new(), 0));
    laid.shows(Some(Display {
        line: None,
        ..plays()
    }));
    assert!(!laid.words().iter().any(|text| text == "Cellar door"));
    // It is as solid as the player wants it, and at nothing there is none.
    laid.set(SOLID.name(), SettingValue::Integer(0));
    laid.settle();
    assert_eq!(laid.boxes().1, 0);
}

#[test]
fn nothing_is_laid_out_while_the_player_only_turns() {
    let mut laid = Laid::empty([1920, 1080]);
    laid.app.init_resource::<Counted>().add_systems(Last, count);
    laid.shows(Some(plays()));
    let before = laid.boxes().0;
    for step in 1..40_u8 {
        let [laid_out, moved] = laid.turns(f32::from(step) / 40.0);
        assert_eq!((laid_out, moved), (0, 1), "step {step}");
    }
    assert_eq!(laid.turns(39.0 / 40.0), [0, 0]);
    assert_eq!(laid.boxes().0, before);
}

#[test]
fn the_direction_of_the_look_stands_below_the_mark() {
    let mut laid = Laid::empty([1600, 900]);
    laid.shows(Some(plays()));
    // The lines for health and the compass begin at the same place, and are as wide: 300 of the 1080 parts of the drawings.
    let health = laid.texts().into_iter().find(|text| text.text == "HP");
    let middle = health.expect("it has health").place.left + 125.0;
    for (number, name) in ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]
        .iter()
        .enumerate()
    {
        let share = f32::from(u8::try_from(number).unwrap()) / 8.0;
        laid.app.insert_resource(Heading(share));
        laid.settle();
        let here = laid.texts().into_iter().filter(|text| text.text == *name);
        let far = here.map(|text| text.place.left + text.place.width / 2.0 - middle);
        let far = far.map(f32::abs).fold(f32::MAX, f32::min);
        assert!(far < 3.0, "{name}: {far}");
    }
}

#[test]
fn a_band_that_stays_and_is_dressed_again_with_another_turning_moves_at_once() {
    let mut laid = Laid::empty([1920, 1080]);
    laid.shows(Some(plays()));
    // The heading stands still: only the band is dressed again, as it is when the size of everything changes and the
    // band keeps its boxes.
    let heading = laid.app.world().resource::<Heading>().0;
    let (band, turning) = {
        let world = laid.app.world_mut();
        let mut bands = world.query::<(Entity, &Turning)>();
        bands
            .iter(world)
            .next()
            .map(|(band, turning)| (band, *turning))
            .expect("the compass has a band")
    };
    let other = Turning {
        ahead: turning.ahead - 1.0,
        ..turning
    };
    let place = other.ahead - heading.rem_euclid(1.0) * other.whole;
    let place = if place > 0.0 {
        place - other.whole
    } else {
        place
    };
    laid.app.world_mut().entity_mut(band).insert(other);
    laid.settle();
    let moved = match laid
        .app
        .world()
        .get::<UiTransform>(band)
        .expect("the band is there")
        .translation
        .x
    {
        bevy::ui::Val::Px(moved) => moved,
        _ => f32::NAN,
    };
    assert!(
        (moved - place).abs() < 0.01,
        "the band stands at {moved} and not at {place}"
    );
}
