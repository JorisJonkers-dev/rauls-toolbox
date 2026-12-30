// SPDX-License-Identifier: GPL-3.0-only

use bevy::math::Vec3;

use super::*;

/// A box of half a metre to each side at a place, for a camera in the middle of the world.
fn cone(place: Vec3) -> Option<Cone> {
    let rows = [
        Vec4::new(1.0, 0.0, 0.0, place.x),
        Vec4::new(0.0, 1.0, 0.0, place.y),
        Vec4::new(0.0, 0.0, 1.0, place.z),
    ];
    Cone::around(Vec3A::ZERO, rows, Vec4::ZERO, Vec4::splat(0.5))
}

fn thing(kind: u32, place: Vec3) -> Thing<u32> {
    Thing {
        kind: Some(kind),
        cone: cone(place),
    }
}

/// So many things in a row from the left to the right, with room between them.
fn row(kinds: &[u32]) -> Vec<Thing<u32>> {
    let places = (0_u16..).map(|number| Vec3::new(f32::from(number) * 4.0 - 20.0, 0.0, -20.0));
    let things = kinds.iter().zip(places);
    things.map(|(kind, place)| thing(*kind, place)).collect()
}

#[test]
fn things_beside_each_other_are_put_together() {
    assert_eq!(order(&row(&[1, 2, 1, 3, 2, 1])), [0, 2, 5, 1, 4, 3]);
}

#[test]
fn nothing_passes_what_it_covers() {
    let behind = Vec3::new(0.0, 0.0, -30.0);
    // The second one stands between the two others, as the camera sees it.
    let things = [
        thing(1, behind),
        thing(2, behind * 0.7),
        thing(1, behind * 0.4),
    ];
    assert_eq!(order(&things), [0, 1, 2]);
    // One of another kind to the side stops nobody.
    let things = [
        thing(1, behind),
        thing(2, Vec3::new(20.0, 0.0, -20.0)),
        thing(1, behind * 0.4),
    ];
    assert_eq!(order(&things), [0, 2, 1]);
}

#[test]
fn nothing_passes_what_can_be_anywhere() {
    let unknown = Thing {
        kind: None,
        cone: None,
    };
    let mut things = row(&[1, 2, 1, 2]);
    things.insert(2, unknown);
    assert_eq!(order(&things), [0, 1, 2, 3, 4]);
    // Two that are no meshes share no call.
    assert_eq!(order(&[unknown; 3]), [0, 1, 2]);
}

/// Also when a thousand things of many kinds stand everywhere, two that meet are in their order, and there are fewer calls.
#[test]
fn a_full_place_keeps_its_order_and_has_fewer_calls() {
    let mut number = 7_u32;
    let mut next = |most: u16| {
        number = number.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f32::from(u16::try_from(number >> 16).unwrap() % most)
    };
    let mut things: Vec<_> = (0..1000)
        .map(|number| {
            let place = Vec3::new(next(400) - 200.0, next(40) - 20.0, next(400) - 200.0);
            (place, thing(number * 7 % 20, place))
        })
        .collect();
    things.sort_by(|(one, _), (other, _)| other.length().total_cmp(&one.length()));
    let things: Vec<_> = things.into_iter().map(|(_, thing)| thing).collect();
    let calls = |order: &[usize]| {
        let kinds = order
            .windows(2)
            .map(|two| [things[two[0]].kind, things[two[1]].kind]);
        1 + kinds.filter(|[one, other]| one != other).count()
    };

    let order = order(&things);
    let mut all = order.clone();
    all.sort_unstable();
    assert!(
        all.iter().copied().eq(0..things.len()),
        "each is there once"
    );
    for (at, after) in order.iter().enumerate() {
        for before in &order[..at] {
            let (one, other) = (&things[*before], &things[*after]);
            let meet = match (&one.cone, &other.cone) {
                (Some(one), Some(other)) => one.meets(other),
                _ => true,
            };
            assert!(before < after || !meet, "{before} and {after}");
        }
    }
    let was: Vec<_> = (0..things.len()).collect();
    let (was, is) = (calls(&was), calls(&order));
    assert!(is * 2 < was, "{is} calls instead of {was}");
}

#[test]
fn a_cone_holds_all_of_its_box() {
    // Turned by 30 degrees and stretched.
    let rows = [
        Vec4::new(1.7, -1.0, 0.0, 9.0),
        Vec4::new(1.0, 1.7, 0.0, 2.0),
        Vec4::new(0.0, 0.0, 0.5, -14.0),
    ];
    let half = Vec4::new(1.0, 2.0, 3.0, 0.0);
    let middle = Vec4::new(0.3, 0.0, -1.0, 0.0);
    let eye = Vec3A::new(1.0, 2.0, 3.0);
    let cone = Cone::around(eye, rows, middle, half).unwrap();
    for corner in 0..8_u8 {
        let side = |bit: u8| if corner & (1 << bit) == 0 { -1.0 } else { 1.0 };
        let corner = middle + half * Vec4::new(side(0), side(1), side(2), 0.0);
        let place = Vec3A::from(rows.map(|row| row.dot(corner.truncate().extend(1.0))));
        assert!((place - eye).normalize().dot(cone.way) >= cone.side[1]);
    }
    assert!(Cone::around(Vec3A::new(9.0, 2.0, -14.0), rows, middle, half).is_none());
    let endless = Vec4::new(f32::INFINITY, f32::INFINITY, f32::INFINITY, 0.0);
    assert!(Cone::around(eye, rows, middle, endless).is_none());
    assert!(
        Cone::around(eye, rows, middle, Vec4::ZERO).is_none(),
        "it has no size"
    );
}
