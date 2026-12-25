// SPDX-License-Identifier: GPL-3.0-only

//! How people move, in an app without a window. The rows are made up.

use bevy::app::App;
use nvsim_actors::{FIRST, Velocity};
use nvsim_core::PeerId;

use super::Does::{self, InAir, Runs, Stands, Walks};
use super::Moving;
use super::Way::Ahead;
use crate::Me;
use crate::tests::{
    ANNA, BEN, METRE, Rows, app, come, entity, frame, go_on, leave, person, played,
};

/// Somebody who goes north from here with so many metres per second, and so high above the ground.
fn goes(local: u32, north: f32, speed: f32, height: f32) -> Rows {
    let (id, mut row) = person(local, [0.0, north * METRE, height * METRE], 0);
    row.velocity = Velocity::new([0.0, speed * METRE, 0.0]).unwrap();
    row.on_ground = height <= 0.0;
    vec![(id, row)]
}

fn does(app: &mut App, local: u32) -> Option<Does> {
    let entity = entity(app, local).unwrap();
    app.world().get::<Moving>(entity).map(Moving::does)
}

#[test]
fn everybody_moves_as_their_rows_say_but_the_player_who_looks() {
    let mut app = app();
    // Somebody comes into view in the middle of a run, and somebody else stands there.
    let mine = played(FIRST, person(ANNA, [0.0; 3], 0));
    let rows = [goes(BEN, 0.0, 5.0, 0.0), vec![mine]].concat();
    frame(&mut app, vec![come(rows)], 0.5);
    assert_eq!(does(&mut app, ANNA), None);
    assert_eq!(does(&mut app, BEN), Some(Runs(Ahead)));

    // Three ticks for one picture, and the last of them counts.
    let step = |place: f32, speed| go_on(goes(BEN, place, speed, 0.0));
    let ticks = vec![step(0.1, 5.0), step(0.15, 2.0), step(0.18, 2.0)];
    frame(&mut app, ticks, 0.0);
    assert_eq!(does(&mut app, BEN), Some(Walks(Ahead)));
    // A picture without a tick changes nothing, and a tick that says nothing of them means that they stand.
    frame(&mut app, Vec::new(), 0.9);
    assert_eq!(does(&mut app, BEN), Some(Walks(Ahead)));
    frame(&mut app, vec![go_on(Vec::new())], 0.0);
    assert_eq!(does(&mut app, BEN), Some(Stands));

    // The other one is me now.
    app.insert_resource(Me(PeerId(2)));
    frame(
        &mut app,
        vec![go_on(vec![played(PeerId(2), person(BEN, [0.0; 3], 0))])],
        0.0,
    );
    assert_eq!(
        (does(&mut app, ANNA), does(&mut app, BEN)),
        (Some(Stands), None)
    );
}

#[test]
fn who_is_put_elsewhere_or_comes_into_view_is_in_the_middle_of_their_movement() {
    let mut app = app();
    frame(&mut app, vec![come(goes(BEN, 0.0, 0.0, 0.0))], 0.0);
    assert_eq!(does(&mut app, BEN), Some(Stands));
    // An edge is no fall at first, but whoever is put into the air falls at once.
    let near = go_on(goes(BEN, 0.1, 0.0, 0.1));
    frame(&mut app, vec![near], 0.0);
    assert_eq!(does(&mut app, BEN), Some(Stands));
    let far = go_on(goes(BEN, 900.0, 0.0, 10.0));
    frame(&mut app, vec![far], 0.0);
    assert_eq!(does(&mut app, BEN), Some(InAir));

    // Away and back within one frame, and there are more ticks after that.
    let ticks = vec![
        leave(&[BEN]),
        come(goes(BEN, 0.0, 5.0, 0.0)),
        go_on(goes(BEN, 0.1, 5.0, 0.0)),
    ];
    frame(&mut app, ticks, 0.0);
    assert_eq!(does(&mut app, BEN), Some(Runs(Ahead)));
}
