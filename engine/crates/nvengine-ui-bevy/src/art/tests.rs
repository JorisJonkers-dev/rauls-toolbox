// SPDX-License-Identifier: GPL-3.0-only

use bevy::ecs::system::RunSystemOnce;
use bevy::ecs::world::World;

use super::*;

fn shows(cut: Cut) -> Shows {
    Shows {
        what: What::File(Source::Free("one".to_owned())),
        tones: None,
        cut,
        tint: None,
        solid: 1.0,
        size: [100.0, 50.0],
        unit: 2.0,
        turn: None,
        shaded: false,
    }
}

fn fit(cut: Cut, image: [f32; 2]) -> Fits {
    fits(cut, [100.0, 50.0], 2.0, image)
}

#[test]
fn a_picture_that_covers_its_place_loses_what_does_not_fit() {
    // It is as high as wide, so half of its height is cut off, and the point that stays says where.
    let cases = [(0.0, 0.0), (0.5, 100.0), (1.0, 200.0), (7.0, 200.0)];
    for (stays, top) in cases {
        let fits = fit(Cut::Cover([0.5, stays]), [400.0, 400.0]);
        assert_eq!(fits.part, Some([0.0, top, 400.0, 200.0]), "{stays}");
        assert_eq!(fits.size, [100.0, 50.0]);
    }
    // One that is wider than its place loses its sides.
    let wide = fit(Cut::Cover([0.5, 0.5]), [400.0, 100.0]);
    assert_eq!(wide.part, Some([100.0, 0.0, 200.0, 100.0]));
}

#[test]
fn a_part_of_a_picture_ends_where_the_picture_ends() {
    // A pixel is two units large here, and half of that at 50 percent.
    let all = fit(Cut::Part([10.0, 20.0], 50.0), [300.0, 300.0]);
    assert_eq!(all.part, Some([10.0, 20.0, 100.0, 50.0]));
    assert_eq!(all.size, [100.0, 50.0]);
    let end = fit(Cut::Part([10.0, 20.0], 50.0), [40.0, 30.0]);
    assert_eq!(end.part, Some([10.0, 20.0, 30.0, 10.0]));
    assert_eq!(end.size, [30.0, 10.0]);
    // Nothing of it is nothing, and not all of it.
    let none = fit(Cut::Part([0.0, 0.0], 0.0), [40.0, 30.0]);
    assert_eq!(none.size, [0.0, 0.0]);
}

#[test]
fn a_picture_among_others_shows_nothing_of_those() {
    let own = [0.25, 0.5, 0.5, 0.25];
    let all = fit(Cut::Share(own, Within::Whole), [400.0, 200.0]);
    assert_eq!(all.part, Some([100.0, 100.0, 200.0, 50.0]));
    assert_eq!(all.size, [100.0, 50.0]);
    // A part of it begins where it begins and ends where it ends.
    let part = Within::Part([190.0, 20.0], 50.0);
    let part = fit(Cut::Share(own, part), [400.0, 200.0]);
    assert_eq!(part.part, Some([290.0, 120.0, 10.0, 30.0]));
    assert_eq!(part.size, [10.0, 30.0]);
}

#[test]
fn pictures_take_turns_and_go_over_into_each_other() {
    let turn = Turn {
        place: 0,
        number: 0,
        each: Duration::from_secs(12),
        over: Duration::from_secs(2),
    };
    let now =
        |time: f64| [0, 1, 2].map(|place| seen(&turn, place, 3, Duration::from_secs_f64(time)));
    assert_eq!(now(0.0), [1.0, 0.0, 0.0]);
    assert_eq!(now(9.9), [1.0, 0.0, 0.0]);
    assert_eq!(now(11.0), [1.0, 0.5, 0.0]);
    assert_eq!(now(12.0), [0.0, 1.0, 0.0]);
    assert_eq!(now(23.0), [0.0, 1.0, 0.5]);
    // The last one lies over the first one, so it goes and the first one is there already.
    assert_eq!(now(35.0), [1.0, 0.0, 0.5]);
    assert_eq!(now(36.0), [1.0, 0.0, 0.0]);
    // Without a time for each the first one stays.
    let still = Turn {
        each: Duration::ZERO,
        ..turn
    };
    let at = Duration::from_secs(13);
    assert_eq!([0, 1].map(|place| seen(&still, place, 3, at)), [1.0, 0.0]);
    // One alone never goes.
    assert_eq!(
        seen(&turn, 0, 1, Duration::from_secs(11)).to_bits(),
        1.0_f32.to_bits()
    );
}

#[test]
fn the_pictures_of_two_places_have_turns_of_their_own() {
    let mut world = World::new();
    let mut time = Time::<Real>::default();
    // The first one only starts the clock.
    time.update_with_duration(Duration::ZERO);
    time.update_with_duration(Duration::from_secs(13));
    world.insert_resource(time);
    let mut picture = |place, number| {
        let turn = Some(Turn {
            place,
            number,
            each: Duration::from_secs(12),
            over: Duration::from_secs(2),
        });
        let shows = Shows {
            turn,
            ..shows(Cut::Whole)
        };
        world.spawn((shows, ImageNode::default(), Fitted)).id()
    };
    let one = [picture(1, 0), picture(1, 1), picture(1, 2)];
    let other = [picture(5, 0), picture(5, 1)];
    world.run_system_once(take_turns).unwrap();
    let seen = |entity| world.get::<ImageNode>(entity).unwrap().color.alpha();
    // At each place it is the turn of the second one. Of two the first one stays below it.
    assert_eq!(one.map(seen), [0.0, 1.0, 0.0]);
    assert_eq!(other.map(seen), [1.0, 1.0]);
}

#[test]
fn an_open_menu_follows_a_role_that_gets_another_picture() {
    let mut world = World::new();
    world.init_resource::<Assets<Image>>();
    world.init_resource::<Pictures>();
    let [first, second] = [0, 1].map(|_| {
        let mut images = world.resource_mut::<Assets<Image>>();
        images.add(Image::default())
    });
    let of_the_role = world.spawn(shows(Cut::Whole)).id();
    let mut frame = |put: Option<&Handle<Image>>| {
        let mut pictures = world.resource_mut::<Pictures>();
        match put {
            Some(image) => pictures.put("one", image.clone(), [0.5; 2]),
            None => pictures.take_away("one"),
        }
        world.run_system_once(follow_roles).unwrap();
        world.run_system_once(find_free).unwrap();
        let shown = world.get::<ImageNode>(of_the_role);
        shown.map(|node| node.image.clone())
    };
    assert_eq!(frame(Some(&first)), Some(first.clone()));
    assert_eq!(frame(Some(&second)), Some(second));
    assert_eq!(frame(None), None);
    assert_eq!(frame(Some(&first)), Some(first));
}
