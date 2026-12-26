// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::testing::Screen;
use crate::texts::ENGLISH;

fn road(share: f32) -> Loading {
    Loading {
        place: "The dry road".to_owned(),
        tip: "Ask before you take a bucket.".to_owned(),
        when: Some(When {
            year: 2281,
            month: 10,
            day: 19,
            weekday: None,
            hour: 9,
            minute: 30,
        }),
        moon: Some(Moon {
            lit: 20,
            grows: true,
        }),
        picture: None,
        share,
    }
}

#[test]
fn it_says_which_place_comes_and_how_far_it_is() {
    let mut screen = Screen::with_lists_of(99);
    let seen = screen.show(menu(&ENGLISH, &road(0.64)));
    assert_eq!(
        seen,
        "# The dry road\nAsk before you take a bucket.\n09:30\n19 October 2281\nMoon: 20% lit\nLoading: 64 %"
    );
    // More than all of it is all of it, and a place without a name only loads.
    let nothing = Loading {
        share: 7.0,
        ..Loading::default()
    };
    assert_eq!(
        screen.show(menu(&ENGLISH, &nothing)),
        "# Loading\nLoading: 100 %"
    );
}

#[test]
fn a_step_back_does_not_leave_it() {
    let mut screen = Screen::with_lists_of(99);
    screen.show(menu(&ENGLISH, &road(0.5)));
    let told = screen.back();
    assert_eq!(told.len(), 1);
    assert_ne!(told[0].did, crate::Did::Closed);
}
