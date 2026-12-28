// SPDX-License-Identifier: GPL-3.0-only

//! How people move, in an app without a window. The rows are made up.

use std::f32::consts::PI;
use std::sync::Arc;

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::ResMut;
use bevy::math::{Quat, Vec3};
use bevy::transform::components::Transform;
use nvdata_nif::motion::Sequence;
use nvdata_resolve::FormId;
use nvdata_testkit::TempDir;
use nvengine_assets::{Animation, Loads, Pose, Skeleton};
use nvengine_loop::{Deltas, Stage};
use nvengine_render::{CameraState, Figures, RunningPictures};
use nvsim_actors::{FIRST, Look, Velocity};
use nvsim_core::{EventSeq, PeerId, ProjectionDelta, Tick};
use nvsim_game::{Act, Seat, SeatRow};
use nvsim_world::Position;

use super::Does::{self, InAir, Jumps, Lands, Runs, Stands, Walks};
use super::Way::{Ahead, Back};
use super::{FilesOfPeople, Moving, PersonFiles, Posed, made};
use crate::tests::{
    ANNA, BEN, Delta, METRE, Rows, app, come, entity, frame, frame_with_more, go_on, leave, load,
    person, played,
};
use crate::{Me, Person};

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

#[test]
fn who_comes_with_later_rows_of_a_game_stops_nobody_who_is_there() {
    let mut app = app();
    frame(&mut app, vec![come(goes(BEN, 0.0, 5.0, 0.0))], 0.0);
    // No tick comes with them, so nobody has anything new but the one who comes.
    frame_with_more(&mut app, come(goes(ANNA, 3.0, 2.0, 0.0)));
    assert_eq!(does(&mut app, BEN), Some(Runs(Ahead)));
    assert_eq!(does(&mut app, ANNA), Some(Walks(Ahead)));
}

/// Files that move people, in an app that shows them. Everybody has these.
fn app_with(dir: &TempDir, animations: &[(Does, Sequence)]) -> App {
    let (game, moves) = made::files(dir, animations);
    let mut app = app();
    let files = PersonFiles {
        moves: Arc::new(moves),
        ..PersonFiles::default()
    };
    app.insert_resource(game).insert_resource(FilesOfPeople {
        others: Some(Arc::new(files)),
        ..FilesOfPeople::default()
    });
    app
}

/// Shows frames in which nothing happens until the files of everybody are there.
fn wait(app: &mut App) {
    let loads = |app: &App| {
        let skeletons = app.world().resource::<Loads<Skeleton>>().pending();
        skeletons + app.world().resource::<Loads<Animation>>().pending()
    };
    frame(app, Vec::new(), 0.0);
    while loads(app) > 0 {
        std::thread::yield_now();
        frame(app, Vec::new(), 0.0);
    }
}

#[test]
fn a_jump_and_a_landing_come_with_the_files_that_show_them() {
    let jump = |landings: u16, height: f32| {
        let mut rows = goes(BEN, 0.0, 0.0, height);
        rows[0].1.happened.jumps = 1;
        rows[0].1.happened.landings = landings;
        rows[0].1.velocity = Velocity::new([0.0, 0.0, 1.0]).unwrap();
        go_on(rows)
    };
    let jumps = |app: &mut App| {
        frame(app, vec![come(goes(BEN, 0.0, 0.0, 0.0))], 0.0);
        let rows = [(0, 0.1), (0, 0.2), (0, 0.3), (1, 0.0), (1, 0.0), (1, 0.0)];
        let rows = rows.map(|(landings, height)| {
            frame(app, vec![jump(landings, height)], 0.0);
            does(app, BEN).unwrap()
        });
        frame(app, vec![leave(&[BEN])], 0.0);
        rows
    };
    // Without an animation nobody waits for the end of a jump.
    let in_air_and_back = [InAir, InAir, InAir, Stands, Stands, Stands];
    assert_eq!(jumps(&mut app()), in_air_and_back);
    let dir = TempDir::new("pose-jump");
    let files = [Stands, Jumps, Lands].map(|does| (does, made::still(0.045)));
    let mut app = app_with(&dir, &files);
    frame(&mut app, vec![come(goes(ANNA, 0.0, 0.0, 0.0))], 0.0);
    wait(&mut app);
    // A twentieth of a second is less than three ticks.
    assert_eq!(jumps(&mut app), [Jumps, Jumps, InAir, Lands, Lands, Stands]);
}

/// Everything that Ben does in four seconds, a row for each tick. He comes into view in a walk, runs, jumps while he runs,
/// walks over an edge, lands, stands, and goes through a door, behind which he walks backwards.
fn a_life() -> Vec<Delta> {
    let mut place = [0.0_f32; 3];
    let mut happened = [0_u16; 2];
    let mut ticks = Vec::new();
    // For so many ticks: how fast ahead and up, whether he is on the ground, how often he jumped and landed when it begins,
    // and where he is to the side.
    for (many, [ahead, up], on_ground, happens, aside) in [
        (30, [2.0, 0.0], true, [0, 0], 0.0),
        (40, [5.0, 0.0], true, [0, 0], 0.0),
        (12, [5.0, 2.0], false, [1, 0], 0.0),
        (12, [5.0, -2.0], false, [0, 0], 0.0),
        (25, [5.0, 0.0], true, [0, 1], 0.0),
        (20, [2.0, 0.0], true, [0, 0], 0.0),
        (15, [2.0, -3.0], false, [0, 0], 0.0),
        (40, [0.0, 0.0], true, [0, 1], 0.0),
        (46, [-2.0, 0.0], true, [0, 0], 500.0),
    ] {
        happened = [happened[0] + happens[0], happened[1] + happens[1]];
        for _ in 0..many {
            let velocity = [0.0, ahead * METRE, up * METRE];
            for (place, along) in place.iter_mut().zip(velocity) {
                *place += along / 60.0;
            }
            place[0] = aside * METRE;
            let (id, mut row) = person(BEN, place, 0);
            row.velocity = Velocity::new(velocity).unwrap();
            [row.happened.jumps, row.happened.landings] = happened;
            row.on_ground = on_ground;
            ticks.push(vec![(id, row)]);
        }
    }
    let mut ticks = ticks.into_iter();
    let first = come(ticks.next().unwrap());
    std::iter::once(first).chain(ticks.map(go_on)).collect()
}

/// The pose of somebody and where they stand.
fn posed(app: &mut App, local: u32) -> Option<(Pose, Transform)> {
    let entity = entity(app, local).unwrap();
    let pose = app.world().get::<Posed>(entity)?.pose.clone();
    Some((pose, *app.world().get::<Transform>(entity).unwrap()))
}

/// An animation for everything that Ben does in his life. Each has its head somewhere else.
fn lively() -> Vec<(Does, Sequence)> {
    let mut files = vec![
        (Walks(Ahead), made::walk(1.4, 1.0)),
        (Runs(Ahead), made::walk(2.8, 0.7)),
    ];
    let marks = [(Stands, 1.0), (Jumps, 2.0), (InAir, 3.0), (Lands, 4.0)];
    files.extend(marks.map(|(does, aside)| (does, made::marked(0.15, aside))));
    files
}

/// An app in which the files are there and nobody is in the world.
fn ready(dir: &TempDir, animations: &[(Does, Sequence)]) -> App {
    let mut app = app_with(dir, animations);
    frame(&mut app, vec![come(goes(ANNA, 0.0, 0.0, 0.0))], 0.0);
    wait(&mut app);
    frame(&mut app, vec![leave(&[ANNA])], 0.0);
    app
}

#[test]
fn the_same_rows_give_the_same_poses_at_every_frame_rate() {
    let dir = TempDir::new("pose-frames");
    let life = a_life();
    // One picture for each tick, a third of the way to the next one.
    let mut app = ready(&dir, &lively());
    let one_by_one: Vec<_> = life
        .iter()
        .map(|tick| {
            frame(&mut app, vec![tick.clone()], 1.0 / 3.0);
            (
                does(&mut app, BEN).unwrap(),
                posed(&mut app, BEN).unwrap().0,
            )
        })
        .collect();
    let mut order: Vec<_> = one_by_one.iter().map(|(does, _)| *does).collect();
    order.dedup();
    let (walks, runs) = (Walks(Ahead), Runs(Ahead));
    let expected = [
        walks,
        runs,
        Jumps,
        InAir,
        runs,
        walks,
        InAir,
        Lands,
        Stands,
        Walks(Back),
    ];
    assert_eq!(order, expected);

    for (together, pictures) in [(&[1][..], 3), (&[2], 1), (&[3, 1, 4], 2)] {
        let dir = TempDir::new("pose-frames-again");
        let mut app = ready(&dir, &lively());
        let (mut at, mut sizes) = (0, together.iter().cycle());
        while at < life.len() {
            let until = (at + sizes.next().unwrap()).min(life.len());
            let mut ticks = life[at..until].to_vec();
            // Some pictures more in which no tick is made, the last of them where the other app has one.
            for picture in (0..pictures).rev() {
                let fraction = 1.0 / 3.0 - f32::from(u8::try_from(picture).unwrap()) / 10.0;
                frame(&mut app, std::mem::take(&mut ticks), fraction);
            }
            at = until;
            let (is, _) = posed(&mut app, BEN).unwrap();
            let expected = &one_by_one[at - 1].1;
            assert_eq!(
                is, *expected,
                "tick {at} with {together:?} ticks in a frame"
            );
        }
    }
}

#[test]
fn a_foot_stays_on_its_spot_of_the_ground_at_every_speed_and_frame_rate() {
    let dir = TempDir::new("pose-feet");
    let files = [
        (Walks(Ahead), made::walk(1.4, 1.0)),
        (Runs(Ahead), made::walk(2.8, 0.7)),
    ];
    let mut app = ready(&dir, &files);
    for (speed, run) in [
        (0.5, 1.4),
        (2.0, 1.4),
        (3.0, 1.4),
        (4.4, 2.8),
        (7.0, 2.8),
        (-1.3, 1.4),
    ] {
        frame(&mut app, vec![come(goes(BEN, 0.0, speed, 0.0))], 0.0);
        let (mut spots, mut north) = (Vec::new(), 0.0_f32);
        // Three whole runs of the animation, in pictures with none, one or two ticks.
        for picture in 0..1000_u16 {
            if north.abs() > 3.0 * run {
                break;
            }
            let mut ticks = Vec::new();
            for _ in 0..picture % 3 {
                north += speed / 60.0;
                ticks.push(go_on(goes(BEN, north, speed, 0.0)));
            }
            frame(&mut app, ticks, f32::from(picture % 7) / 7.0);
            let (pose, feet) = posed(&mut app, BEN).unwrap();
            // Both feet over the ground: that of them which stands is ahead of where it was by whole steps.
            let hip = pose.places[1];
            for foot in [2, 3] {
                let place = feet.transform_point(hip.after(&pose.places[foot]).translation);
                spots.push((foot, -place.z));
            }
        }
        // Half of the time a foot stands. So of all the places where it is seen, one in two is on a spot of its own, and
        // the spots are a whole run apart.
        for foot in [2, 3] {
            let places = spots.iter().filter(|(number, _)| *number == foot);
            let places: Vec<f32> = places.map(|(_, place)| *place).collect();
            let stands = places
                .windows(2)
                .filter(|pair| (pair[0] - pair[1]).abs() < 1e-3);
            let stands: Vec<f32> = stands.map(|pair| pair[0]).collect();
            assert!(stands.len() > 20, "{speed}: {places:?}");
            for place in &stands {
                let runs = (place - stands[0]) / run;
                // Within half a centimetre.
                let off = (runs - runs.round()) * run;
                assert!(off.abs() < 5e-3, "{speed}: {off} {stands:?}");
            }
        }
        frame(&mut app, vec![leave(&[BEN])], 0.0);
    }
}

#[test]
fn nothing_glides_from_where_somebody_was_before() {
    let dir = TempDir::new("pose-elsewhere");
    let mut app = ready(&dir, &lively());
    // Ben comes into view in the middle of a run, and his first pose is that of a run.
    frame(&mut app, vec![come(goes(BEN, 0.0, 5.0, 0.0))], 0.6);
    let runs = posed(&mut app, BEN).unwrap().0;
    assert!(runs.places[4].translation.x.abs() < 1e-6);
    // Then he is put elsewhere, where he stands, and stands at once.
    frame(&mut app, vec![go_on(goes(BEN, 500.0, 0.0, 0.0))], 0.1);
    let stands = posed(&mut app, BEN).unwrap().0;
    assert!((stands.places[4].translation.x - 1.0).abs() < 1e-6);
    // After a load he is in the air, and that is all that is seen of him.
    frame(&mut app, vec![load(goes(BEN, 500.0, 5.0, 3.0))], 0.1);
    let flies = posed(&mut app, BEN).unwrap().0;
    assert!((flies.places[4].translation.x - 3.0).abs() < 1e-6);
}

#[test]
fn everybody_who_stands_there_breathes_at_another_moment() {
    let dir = TempDir::new("pose-breath");
    let mut app = ready(&dir, &[(Stands, made::still(2.0))]);
    let both = [goes(ANNA, 0.0, 0.0, 0.0), goes(BEN, 1.0, 0.0, 0.0)].concat();
    frame(&mut app, vec![come(both)], 0.0);
    let heads = [ANNA, BEN].map(|local| posed(&mut app, local).unwrap().0.places[4].translation.y);
    assert!((heads[0] - heads[1]).abs() > 1e-3, "{heads:?}");
}

#[test]
fn a_skin_comes_when_there_is_a_pose_and_the_player_who_looks_has_no_figure() {
    let dir = TempDir::new("pose-figure");
    let mut app = app_with(&dir, &lively());
    let models = |app: &mut App, models: &[&str]| {
        let mut files = app.world_mut().resource_mut::<FilesOfPeople>();
        let others = Arc::unwrap_or_clone(files.others.take().unwrap());
        let models = models.iter().map(|model| (*model).into()).collect();
        files.others = Some(Arc::new(PersonFiles { models, ..others }));
    };
    let has = |app: &mut App| {
        let ben = entity(app, BEN).unwrap();
        let is_posed = app.world().entity(ben).contains::<Posed>();
        let figures = &app.world().resource::<Figures>().0;
        let figure = figures.values().next();
        let skin = figure.map(|figure| figure.skin.is_some());
        (skin, is_posed)
    };
    models(&mut app, &["meshes/made/body.nif"]);
    frame(&mut app, vec![come(goes(BEN, 0.0, 0.0, 0.0))], 0.0);
    assert_eq!(has(&mut app), (Some(false), false));
    wait(&mut app);
    assert_eq!(has(&mut app), (Some(true), true));
    let skin = |app: &App| {
        let figures = &app.world().resource::<Figures>().0;
        figures.values().next().unwrap().skin.clone().unwrap()
    };
    let first = skin(&app);
    assert_eq!(&*first.models[0].path, "meshes/made/body.nif");
    assert_eq!(
        first.bones.len(),
        posed(&mut app, BEN).unwrap().0.places.len()
    );
    // The next frame has the bones of its own pose, and the same list of files.
    frame(&mut app, vec![go_on(Vec::new())], 0.5);
    let next = skin(&app);
    assert!(Arc::ptr_eq(&next.models, &first.models) && !Arc::ptr_eq(&next.bones, &first.bones));
    // Somebody who is half as large has everything at half the height.
    let mut files = app.world_mut().resource_mut::<FilesOfPeople>();
    let others = Arc::unwrap_or_clone(files.others.take().unwrap());
    files.others = Some(Arc::new(PersonFiles {
        size: 0.5,
        ..others
    }));
    frame(&mut app, Vec::new(), 0.5);
    let small = skin(&app);
    for (small, large) in small.bones.iter().zip(&*next.bones) {
        assert!(small.translation.distance(large.translation * 0.5) < 1e-4);
    }
    // Without a model there is nothing that the bones could move.
    models(&mut app, &[]);
    frame(&mut app, Vec::new(), 0.0);
    assert_eq!(has(&mut app), (Some(false), true));
    // Nobody has files any more, and then the player looks through the eyes of Ben.
    let files = app
        .world_mut()
        .resource_mut::<FilesOfPeople>()
        .others
        .take();
    frame(&mut app, Vec::new(), 0.0);
    assert_eq!(has(&mut app), (Some(false), false));
    app.world_mut().resource_mut::<FilesOfPeople>().others = files;
    frame(&mut app, Vec::new(), 0.0);
    assert_eq!(has(&mut app), (Some(false), true));
    let (_, row) = person(BEN, [0.0; 3], 0);
    let mine = played(FIRST, (person(BEN, [0.0; 3], 0).0, row));
    frame(&mut app, vec![go_on(vec![mine])], 0.0);
    assert_eq!(has(&mut app), (None, false));
}

#[test]
fn whoever_is_behind_the_camera_keeps_a_pose_and_is_right_when_they_are_seen() {
    let dir = TempDir::new("pose-behind");
    let mut app = ready(&dir, &[(Stands, made::still(1.0))]);
    // The camera is where nobody has moved it, and looks north. Ben is behind it, and Anna beside him but nearer.
    let both = [goes(ANNA, -5.0, 0.0, 0.0), goes(BEN, -50.0, 0.0, 0.0)].concat();
    frame(&mut app, vec![come(both)], 0.0);
    let first = [ANNA, BEN].map(|local| posed(&mut app, local).unwrap());
    let ticks = |many: usize| vec![go_on(Vec::new()); many];
    frame(&mut app, ticks(10), 0.0);
    assert_ne!(posed(&mut app, ANNA).unwrap(), first[0]);
    assert_eq!(posed(&mut app, BEN).unwrap(), first[1]);
    // It turns round.
    app.world_mut().resource_mut::<CameraState>().rotation = Quat::from_rotation_y(PI);
    frame(&mut app, ticks(5), 0.0);
    let seen = posed(&mut app, BEN).unwrap();
    // Fifteen ticks are a quarter of a breath, whether anybody saw them or not.
    let mut other = ready(&TempDir::new("pose-seen"), &[(Stands, made::still(1.0))]);
    frame(&mut other, vec![come(goes(BEN, 50.0, 0.0, 0.0))], 0.0);
    frame(&mut other, ticks(15), 0.0);
    assert_eq!(seen.0, posed(&mut other, BEN).unwrap().0);
}

/// The poses of these people in a check and in a window of 1920 by 1080, in so many frames, eight for each tick. Each is a list with
/// one of them for each frame.
fn in_a_check_and_in_a_window(people: &[Rows], frames: u16) -> [Vec<Vec<Pose>>; 2] {
    [None, Some([1920, 1080])].map(|picture| {
        let dir = TempDir::new("pose-window");
        let mut app = ready(&dir, &[(Stands, made::still(1.0))]);
        app.insert_resource(RunningPictures(picture));
        frame(&mut app, vec![come(people.concat())], 0.0);
        let frames = (0..frames).map(|number| {
            let tick = (number % 8 == 0).then(|| go_on(Vec::new()));
            let fraction = f32::from(number % 8) / 8.0;
            frame(&mut app, tick.into_iter().collect(), fraction);
            let mut all = app.world_mut().query::<(&Person, &Posed)>();
            let mut all: Vec<_> = all.iter(app.world()).collect();
            all.sort_by_key(|(person, _)| person.0);
            all.into_iter()
                .map(|(_, posed)| posed.pose.clone())
                .collect()
        });
        frames.collect()
    })
}

#[test]
fn whoever_is_large_has_every_pose_and_whoever_is_small_has_some_of_them() {
    // 100 pixels high, and 8.
    let people = [goes(ANNA, 21.0, 0.0, 0.0), goes(BEN, 250.0, 0.0, 0.0)];
    let [check, window] = in_a_check_and_in_a_window(&people, 64);
    let mut new = Vec::new();
    for number in 1..64 {
        let [anna, ben] = [0, 1].map(|who| (&check[number][who], &window[number][who]));
        assert_eq!(anna.0, anna.1);
        if *ben.1 != window[number - 1][1] {
            // Nothing is left out of what he does: he is where he would have been.
            assert_eq!(ben.0, ben.1);
            new.push(number);
        }
    }
    assert!(
        new.len() >= 7 && new.windows(2).all(|two| two[1] - two[0] == 8),
        "{new:?}"
    );
}

#[test]
fn a_crowd_has_few_new_poses_in_a_frame_and_no_frame_has_many() {
    // Evenly spread over the cells that are near with the best pictures, up to 370 metres away.
    let people = (0..114_u16).map(|number| {
        let (sine, cosine) = (f32::from(number) * 2.4).sin_cos();
        let metres = 370.0 * (f32::from(number) / 114.0).sqrt();
        let mut row = goes(0x200 + u32::from(number), metres * cosine, 0.0, 0.0);
        row[0].1.position =
            Position::new([metres * sine, metres * cosine, 0.0].map(|way| way * METRE)).unwrap();
        row
    });
    let people: Vec<_> = people.collect();
    let new = |frames: &[Vec<Pose>]| -> Vec<usize> {
        let both = frames.windows(2);
        let new = both.map(|two| {
            two[0]
                .iter()
                .zip(&two[1])
                .filter(|(one, other)| one != other)
                .count()
        });
        new.collect()
    };
    let [check, window] = in_a_check_and_in_a_window(&people, 33).map(|frames| new(&frames));
    // Whoever is not in the picture has none in either.
    assert_eq!(check, [37; 32]);
    let [least, most] = [window.iter().min(), window.iter().max()].map(|new| *new.unwrap());
    assert!(least >= 4 && most <= 8, "{window:?}");
}

#[test]
fn the_head_turns_to_the_look_and_only_when_there_is_such_a_bone() {
    let dir = TempDir::new("pose-head");
    let animations = [(Stands, made::still(1.0))];
    let mut app = ready(&dir, &animations);
    let looks = |up: i16| {
        let mut rows = goes(BEN, 0.0, 0.0, 0.0);
        rows[0].1.look = Look::new(0, up).unwrap();
        rows
    };
    // How far up the nose points, with the head being the last bone, and the turns of all the others.
    let nose = |app: &mut App| {
        let mut places = posed(app, BEN).unwrap().0.places;
        let head = places.pop().unwrap().rotation;
        assert!(places.iter().all(|place| place.rotation == Quat::IDENTITY));
        (head * Vec3::NEG_Z).y.asin().to_degrees()
    };
    // An eighth of a turn is more than a neck can do, and whoever comes into view has looked there for a while.
    frame(&mut app, vec![come(looks(8192))], 0.0);
    assert!((nose(&mut app) - 40.1).abs() < 0.1);
    // Then he looks straight ahead. The head does not jump, and a second later it is there.
    frame(&mut app, vec![go_on(looks(0))], 0.0);
    assert!((nose(&mut app) - 40.1).abs() < 0.1);
    frame(&mut app, Vec::new(), 0.9);
    assert!((30.0..36.0).contains(&nose(&mut app)));
    frame(&mut app, vec![go_on(Vec::new()); 60], 0.0);
    assert!(nose(&mut app).abs() < 0.1);

    // The same with files that name another bone.
    frame(&mut app, vec![go_on(looks(8192))], 0.0);
    let mut files = app.world_mut().resource_mut::<FilesOfPeople>();
    let others = files.others.as_deref().unwrap();
    let mut moves = (*others.moves).clone();
    "Made Tail".clone_into(&mut moves.head);
    let others = PersonFiles {
        moves: Arc::new(moves),
        ..others.clone()
    };
    files.others = Some(Arc::new(others));
    wait(&mut app);
    frame(&mut app, vec![go_on(looks(8192)); 60], 0.0);
    assert!(nose(&mut app).abs() < 1e-3);
}

/// What the next frame hears of who sits.
#[derive(Resource, Default)]
// state: presentation
struct NextSeats(Option<ProjectionDelta<SeatRow>>);

/// Who sits, and where.
type Sits = (FormId, SeatRow);

/// What a tick says of those who sit: who sat down, who sits otherwise, and who got up.
fn seats(added: Vec<Sits>, changed: Vec<Sits>, removed: Vec<FormId>) -> ProjectionDelta<SeatRow> {
    ProjectionDelta {
        tick: Tick(0),
        events: EventSeq(0),
        full: false,
        added,
        changed,
        removed,
    }
}

fn hand_in_seats(mut next: ResMut<'_, NextSeats>, mut seats: ResMut<'_, Deltas<SeatRow>>) {
    seats.ticks.extend(next.0.take());
}

#[test]
fn whoever_sits_rests_in_the_animation_of_his_seat_until_he_gets_up() {
    let dir = TempDir::new("pose-seat");
    let files = [(Stands, 1.0), (Jumps, 2.0)];
    let files = files.map(|(does, aside)| (does, made::marked(0.15, aside)));
    let mut app = ready(&dir, &files);
    app.init_resource::<NextSeats>().add_systems(
        Update,
        hand_in_seats.after(Stage::Step).before(Stage::Mirror),
    );
    let head = |app: &mut App, local| {
        let (pose, _) = posed(app, local).unwrap();
        let entity = entity(app, local).unwrap();
        let rig = &app.world().get::<Posed>(entity).unwrap().rig;
        let bone = rig.skeleton().find(made::HEAD).unwrap().bone;
        pose.places[usize::from(bone)].translation.x
    };
    let people = [ANNA, BEN].map(|local| goes(local, 0.0, 0.0, 0.0));
    frame(&mut app, vec![come(people.concat())], 0.0);
    wait(&mut app);
    let row = |local, file: Option<&str>| {
        let (id, _) = person(local, [0.0; 3], 0);
        let seat = Seat {
            furniture: id,
            mark: 0,
            kind: 14,
            lies: false,
            act: Act::Stays,
            pose: None,
        };
        let file = file.map(Into::into);
        (id, SeatRow { seat, file })
    };
    let tell = |app: &mut App, said| {
        app.insert_resource(NextSeats(Some(said)));
        wait(app);
    };
    let near = |is: f32, wanted: f32| (is - wanted).abs() < 1e-5;
    // The file is the second one of the folder, and no movement of the one who sits is asked for it.
    let sits = |file| seats(vec![row(BEN, Some(file))], Vec::new(), Vec::new());
    tell(&mut app, sits("meshes/made/1.kf"));
    assert!(near(head(&mut app, ANNA), 1.0) && near(head(&mut app, BEN), 2.0));
    // The mover does not hold him, so nothing says that he stands on something.
    let mut falls = goes(BEN, 0.0, 0.0, 0.0);
    falls[0].1.on_ground = false;
    frame(&mut app, vec![go_on(falls)], 0.0);
    assert!(near(head(&mut app, BEN), 2.0));
    let ben = row(BEN, None).0;
    tell(&mut app, seats(Vec::new(), Vec::new(), vec![ben]));
    assert!(near(head(&mut app, BEN), 1.0));
    // One whose file is not there stands, and so does one who has no pose at his place.
    tell(&mut app, sits("meshes/made/gone.kf"));
    assert!(near(head(&mut app, BEN), 1.0));
    tell(
        &mut app,
        seats(Vec::new(), vec![row(BEN, None)], Vec::new()),
    );
    assert!(near(head(&mut app, BEN), 1.0));
}
